# Retrieval evaluation

Offline retrieval evaluation answers one question: for a fixed set of realistic queries with known relevant documents, does system B rank relevant documents higher than system A, by how much, and how sure are we? This reference covers building the judged set, computing metrics and comparing systems.

## 1. Building a judged query set

### 1.1 Sample queries
1. Pull queries from production logs if they exist; otherwise from support tickets, user interviews, search-box analytics or domain experts writing questions they actually ask. Avoid queries written by the people who wrote the documents; they reuse document vocabulary and overstate lexical recall.
2. Stratify by query type: exact identifier, short keyword, natural-language question, conversational follow-up (with its context), multi-hop, out-of-scope (no relevant document exists). Keep the natural proportions for headline metrics and report per-type slices.
3. De-duplicate near-identical queries; keep frequency as a weight if head queries matter more.
4. Size: 50 queries gives a rough signal; 150 to 300 is typical for detecting moderate differences; more is needed per slice if slices drive decisions. Compute confidence intervals (section 4) to see whether the set is large enough.
5. Split into a tuning set and a held-out test set (for example 70/30) before any tuning. Never tune analyzers, fusion weights or prompts against the test split.

### 1.2 Pool candidates
Judging the whole corpus per query is impossible. Use pooling: for each query take the union of the top 20 to 50 results from several diverse systems (BM25, one or two embedding models, hybrid). Unjudged documents are treated as non-relevant, which biases against systems that retrieve documents no pooled system found. Re-pool when evaluating a substantially different system and judge the new documents.

### 1.3 Judging guidelines
Write a one-page guideline with examples. A common graded scale:

| Grade | Meaning | Example (query "reset MFA for locked account") |
| --- | --- | --- |
| 3 | Fully answers the query on its own | Runbook section with exact reset steps |
| 2 | Highly relevant, partial or needs one more source | Page describing MFA reset policy without steps |
| 1 | Related topic, would not satisfy the user | General MFA overview |
| 0 | Not relevant | Password complexity rules |

- Judge the passage or document at the granularity the system returns.
- Record "no relevant document exists" queries explicitly; they test abstention downstream.
- Double-judge 10 to 20 percent of pairs and compute agreement (Cohen's kappa for two judges). Kappa below about 0.6 usually means the guideline is ambiguous; refine it and re-judge.
- LLM judges can pre-label at scale, but calibrate them against human labels on a sample and report agreement before trusting them (see `llm-evaluation`).

### 1.4 Storage format
Use the TREC-style qrels layout, which most tooling reads:

```
# qrels: query_id  iteration  doc_id  relevance
q001 0 doc_4812 3
q001 0 doc_0177 1
q002 0 doc_9001 2
```

Runs (system output) are stored as `query_id Q0 doc_id rank score run_name`. Keep qrels, runs, guideline version and corpus snapshot id together so results are reproducible.

## 2. Metric definitions

Notation: for a query, rel_i is the graded relevance of the result at rank i (1-based); R is the set of relevant documents (grade at or above a threshold, often 1 or 2); k is the cutoff.

| Metric | Formula | Answers | Notes |
| --- | --- | --- | --- |
| Precision@k | (number of relevant in top k) / k | How clean is the top of the list? | Penalises systems when fewer than k relevant docs exist |
| Recall@k | (number of relevant in top k) / abs(R) | Did we retrieve what exists? | Primary metric for RAG candidate generation; undefined when R is empty, so exclude or report separately |
| Hit rate@k (success@k) | 1 if any relevant in top k, else 0 | Did the consumer get at least one good item? | Simple and intuitive for RAG |
| Reciprocal rank | 1 / rank of first relevant, 0 if none in cutoff | How soon does the first good result appear? | MRR is its mean over queries |
| DCG@k | sum over i = 1..k of (2^rel_i - 1) / log2(i + 1) | Graded gain with position discount | A linear-gain variant uses rel_i as the numerator; state which one you use |
| nDCG@k | DCG@k / IDCG@k | DCG normalised to the best possible ordering | IDCG uses the judged relevant documents sorted by grade; range 0 to 1 |
| MAP | mean over queries of average precision (mean of precision at each relevant rank) | Overall ranking quality | Sensitive to incomplete judgments |

Choose metrics that match consumption: recall@k or hit rate@k at the k you pass to a model for RAG; nDCG@10 and MRR for a result page; precision@k when every shown result costs user attention.

### 2.1 Worked example
Query q has judged relevant docs A (grade 3), B (grade 2), and everything else is 0. System returns [A, X, B, Y, Z].

- Precision@3 = 2/3 = 0.667. Recall@3 = 2/2 = 1.0. Reciprocal rank = 1/1 = 1.0.
- DCG@3 = (2^3 - 1)/log2(2) + 0/log2(3) + (2^2 - 1)/log2(4) = 7/1 + 0 + 3/2 = 8.5.
- Ideal order [A, B, ...]: IDCG@3 = 7/1 + 3/log2(3) = 7 + 1.893 = 8.893.
- nDCG@3 = 8.5 / 8.893 = 0.956.

MRR across three queries whose first relevant results are at ranks 1, 3 and not found: (1 + 1/3 + 0) / 3 = 0.444.

## 3. Computing metrics

Minimal, dependency-free implementation (use an established library such as a TREC evaluation package for production reporting, and check that both agree on a sample):

```python
import math

def dcg(grades):
    return sum((2 ** g - 1) / math.log2(i + 2) for i, g in enumerate(grades))

def metrics_for_query(ranked_ids, qrels, k=10, rel_threshold=1):
    grades = [qrels.get(d, 0) for d in ranked_ids[:k]]
    relevant = {d for d, g in qrels.items() if g >= rel_threshold}
    hits = [d for d in ranked_ids[:k] if d in relevant]
    first = next((i + 1 for i, d in enumerate(ranked_ids[:k]) if d in relevant), None)
    ideal = sorted(qrels.values(), reverse=True)[:k]
    idcg = dcg(ideal)
    return {
        "precision": len(hits) / k,
        "recall": len(hits) / len(relevant) if relevant else None,
        "hit": 1.0 if hits else 0.0,
        "rr": 1.0 / first if first else 0.0,
        "ndcg": dcg(grades) / idcg if idcg > 0 else None,
    }
```

Rules:
- Aggregate with the mean over queries (macro average); report how many queries had undefined recall or nDCG (no relevant documents) and exclude them from those means.
- Compute metrics on de-duplicated rankings; duplicates of the same document inflate precision.
- If documents are split into passages, decide whether relevance is per passage or per parent document and map consistently.

## 4. Comparing systems

Averages hide variance. Use paired comparisons because both systems are run on the same queries.

```python
import random

def paired_bootstrap(a, b, iters=10000, seed=7):
    """a, b: per-query metric lists for systems A and B, same query order."""
    rng = random.Random(seed)
    n = len(a)
    deltas = [b[i] - a[i] for i in range(n)]
    means = []
    for _ in range(iters):
        sample = [deltas[rng.randrange(n)] for _ in range(n)]
        means.append(sum(sample) / n)
    means.sort()
    return sum(deltas) / n, means[int(0.025 * iters)], means[int(0.975 * iters)]
```

- Report the mean delta with its 95 percent interval. If the interval includes zero, the change is not demonstrated on this set.
- A paired permutation test or Wilcoxon signed-rank test is an alternative for a p-value. When testing many variants, correct for multiple comparisons or confirm the winner on the held-out split.
- Report win, tie and loss counts per query, and list the largest per-query regressions for human inspection.
- Re-run with a different random seed or ANN build to check that differences exceed run-to-run noise.

## 5. Evaluation hygiene checklist
- [ ] Query set sampled from real usage, stratified, with natural-proportion headline metrics.
- [ ] Held-out split untouched during tuning.
- [ ] Pooling included every system being compared; newly retrieved documents judged.
- [ ] Judging guideline versioned; inter-annotator agreement reported.
- [ ] Metric definitions (gain function, threshold, k) stated in the report.
- [ ] Paired confidence intervals reported; slice results shown; worst regressions inspected.
- [ ] Corpus snapshot, index parameters and model versions recorded with the results.
- [ ] Raw embedding similarity scores, if reported, are interpreted against an unrelated-pair floor from the same model and corpus, never compared across models directly (see the embedding similarity analysis section of the `natural-language-processing` evaluation metrics reference).
