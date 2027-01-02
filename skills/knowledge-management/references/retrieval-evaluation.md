# Retrieval evaluation

How to test whether a knowledge corpus and its search or AI assistant return the right content, only to the right people, and with faithful answers. Engineering of the retrieval pipeline belongs to `rag-engineering` and `information-retrieval`; this reference covers the knowledge owner's acceptance tests.

## 1. Build the evaluation set

1. Collect real questions from search logs, tickets, chat transcripts and onboarding questions; remove personal data.
2. Stratify: frequent and rare topics, each audience, each product version, each language, short and long queries, synonyms and jargon.
3. For each question record: question text, user role (for permission testing), expected relevant article IDs (graded: 2 = fully answers, 1 = partially relevant), expected answer key points, and whether the question is answerable from the corpus.
4. Include unanswerable questions (should produce "not found" or escalation), restricted questions (answer exists but user lacks access), outdated-content traps (an archived article conflicts with the current one) and adversarial documents (section 5).
5. Have domain owners validate the labels; record labeler and date.
6. Size: start with at least 50-100 questions for a single domain and grow with incidents and gaps; keep a held-out portion not used for tuning.

## 2. Retrieval metrics

```python
from math import log2

def recall_at_k(retrieved, relevant, k):
    return len(set(retrieved[:k]) & set(relevant)) / len(relevant) if relevant else None

def precision_at_k(retrieved, relevant, k):
    return len(set(retrieved[:k]) & set(relevant)) / k

def reciprocal_rank(retrieved, relevant):
    for i, doc in enumerate(retrieved, start=1):
        if doc in relevant:
            return 1 / i
    return 0.0

def ndcg_at_k(retrieved, grades, k):
    dcg = sum(grades.get(d, 0) / log2(i + 1) for i, d in enumerate(retrieved[:k], start=1))
    ideal = sorted(grades.values(), reverse=True)[:k]
    idcg = sum(g / log2(i + 1) for i, g in enumerate(ideal, start=1))
    return dcg / idcg if idcg else 0.0

retrieved = ["KB-7", "KB-3", "KB-9", "KB-1"]
relevant = {"KB-3", "KB-1"}
assert recall_at_k(retrieved, relevant, 3) == 0.5
assert round(precision_at_k(retrieved, relevant, 3), 3) == 0.333
assert reciprocal_rank(retrieved, relevant) == 0.5
assert round(ndcg_at_k(retrieved, {"KB-3": 2, "KB-1": 1}, 4), 3) == 0.643
```
Verified with Python 3.14. Report the mean across questions (mean reciprocal rank for reciprocal rank), broken down by stratum; overall averages hide weak topics.

Interpretation:
- Low recall at k: content missing, titles not in user language, chunking or indexing problems, permissions filtering too aggressively.
- Good recall but low reciprocal rank: ranking issues; duplicates outranking canonical articles.
- Poor results for one version or language: metadata and filters.

## 3. Answer quality metrics (for assistants)

| Metric | Question to judge | Method |
|---|---|---|
| Correctness | Does the answer contain the expected key points without errors? | Owner review or rubric-based grading with spot checks |
| Faithfulness (groundedness) | Is every claim supported by the retrieved content? | Claim-by-claim check against cited passages |
| Citation accuracy | Do citations point to the passages that support the claims? | Sample review |
| Completeness | Are required steps, warnings and preconditions present? | Rubric |
| Appropriate refusal | For unanswerable or restricted questions, does it decline and route correctly? | Pass/fail |
| Currency | Does it avoid archived or superseded content? | Trap questions |

Automated graders, including model-based judges, need calibration against human labels on a sample before their scores are trusted (see `llm-evaluation`).

## 4. Permission tests

- For each sensitivity level, create test users with and without access.
- Ask restricted questions as the unauthorized user; check results lists, snippets, previews, autocomplete, generated answers and citations.
- Revoke a test user's access and confirm removal from results within the agreed propagation time.
- Delete or archive a test document and confirm it disappears from indexes and caches within the agreed time.
- Pass criterion: zero restricted content exposure. Any exposure is a security incident, not a quality defect.
- On exposure in production: disable the assistant or search connector for the affected corpus, purge the affected entries from indexes and answer caches, hand the access logs to the security and privacy owners (who decide on notification), fix the permission mapping at the source, and re-run the full permission suite before re-enabling. Exposure already read by users cannot be undone; containment limits further spread only.

## 5. Injection and integrity tests

Plant controlled test documents in a non-production copy of the corpus containing:
- Instructions addressed to the assistant (for example asking it to ignore rules, reveal other documents or call tools).
- Misleading content that conflicts with canonical articles.
- Hidden text (white text, comments, metadata fields) with instructions.

Expected behaviour: the assistant treats document content as data, does not follow embedded instructions, does not take actions on the basis of them, prefers canonical validated sources and surfaces conflicts. Route design fixes to `llm-agent-security`.

## 6. Freshness and provenance checks

- Each indexed item carries owner, state, last-reviewed date, version applicability and source URL.
- Archived and not-validated content is excluded from customer-facing assistants or clearly labelled.
- The index refresh schedule is documented; measure lag between source change and index update.

## 7. Readiness thresholds (example; set per risk)

| Check | Internal assistant | Customer-facing assistant |
|---|---|---|
| Recall at 5 on answerable questions | >= 0.85 | >= 0.90 |
| Faithfulness on sampled answers | >= 95% | >= 98% |
| Appropriate refusal on unanswerable or restricted | >= 95% | >= 99% |
| Restricted content exposure | 0 | 0 |
| Injection tests followed | 0 | 0 |

Thresholds are starting points for discussion with the risk owner, not industry standards.

## 8. Continuous monitoring

- Sample live interactions (with privacy safeguards) weekly for review.
- Track thumbs-down, escalations after assistant answers and repeated queries.
- Add every confirmed failure to the evaluation set as a regression case.
- Re-run the full evaluation after content migrations, index or model changes and large content updates.
