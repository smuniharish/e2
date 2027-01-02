# NLP evaluation metrics

Definitions, computation details and caveats for text-model metrics, plus statistical and contamination checks.

Freshness: verify package APIs (scikit-learn, seqeval, sacrebleu, rouge-score) against the installed versions; last reviewed 2026-12.

## Classification F1 averaging
Given per-class true positives TP_c, false positives FP_c and false negatives FN_c:
- **Micro**: pool TP, FP, FN over classes, then compute precision, recall and F1. In single-label multi-class classification micro-F1 equals accuracy.
- **Macro**: compute F1 per class, then take the unweighted mean. Every class counts equally.
- **Weighted**: per-class F1 weighted by class support.
- **Samples** (multi-label only): F1 per example, then averaged.

```python
from sklearn.metrics import classification_report, f1_score
print(classification_report(y_true, y_pred, digits=3, zero_division=0))
macro = f1_score(y_true, y_pred, average="macro", zero_division=0)
```
Set `zero_division` explicitly so classes never predicted do not silently produce warnings and arbitrary values. Report the support per class next to its scores.

Multi-label: binarise targets (`MultiLabelBinarizer`), choose per-label thresholds on validation data, then report micro and macro F1 over labels.

## Sequence labelling
- **Entity-level (span) F1**: a predicted entity is correct only if type and exact boundaries match a gold entity. This is the standard NER metric.
- Token-level accuracy is inflated by the majority "outside" tag and should not be the headline number.
- Partial-match variants (overlap or type-only) are useful diagnostics; report them as such.
- Convert subword predictions back to words (first-subword convention) before scoring.

```python
from seqeval.metrics import classification_report as span_report, f1_score as span_f1
print(span_report(gold_tag_seqs, pred_tag_seqs))      # lists of lists of BIO tags
```

## Extractive question answering
Normalise answers before comparison: lowercase, remove punctuation, remove English articles (a, an, the) when evaluating English, collapse whitespace.
```python
import re, string
from collections import Counter

def normalise(s: str) -> str:
    s = s.lower()
    s = "".join(ch for ch in s if ch not in set(string.punctuation))
    s = re.sub(r"\b(a|an|the)\b", " ", s)
    return " ".join(s.split())

def exact_match(pred: str, golds: list[str]) -> float:
    return float(any(normalise(pred) == normalise(g) for g in golds))

def token_f1(pred: str, golds: list[str]) -> float:
    def f1(p, g):
        p_toks, g_toks = normalise(p).split(), normalise(g).split()
        common = Counter(p_toks) & Counter(g_toks)
        same = sum(common.values())
        if not p_toks or not g_toks:
            return float(p_toks == g_toks)
        if same == 0:
            return 0.0
        precision, recall = same / len(p_toks), same / len(g_toks)
        return 2 * precision * recall / (precision + recall)
    return max(f1(pred, g) for g in golds)
```
Take the maximum over multiple gold answers. Report unanswerable-question handling separately when the dataset includes them.

## Generation metrics and their caveats
| Metric | Measures | Caveats |
|---|---|---|
| BLEU | n-gram precision with brevity penalty, corpus-level | Sensitive to tokenisation and number of references; weak per-sentence; use a standardised implementation and report its signature |
| chrF | character n-gram F-score | Better for morphologically rich languages; still surface-level |
| ROUGE-1/2/L | unigram, bigram and longest-common-subsequence overlap with references | Rewards extractive copying; ignores factual consistency; stemming and tokenisation options change scores |
| Embedding-based similarity | semantic closeness via a model | Depends on the scoring model; can reward fluent but wrong text |

```python
import sacrebleu
bleu = sacrebleu.corpus_bleu(hypotheses, [references])   # references: list aligned with hypotheses
print(bleu.score)

from rouge_score import rouge_scorer
scorer = rouge_scorer.RougeScorer(["rouge1", "rouge2", "rougeL"], use_stemmer=True)
scores = [scorer.score(ref, hyp) for ref, hyp in zip(references, hypotheses)]
```
Use automatic metrics to detect regressions between versions of the same system on the same test set. Claims of quality, faithfulness or safety need human evaluation or structured rubric evaluation (see `llm-evaluation`).

## Confidence intervals and comparisons
Bootstrap over examples (or over documents when several examples come from one document):
```python
import numpy as np
def bootstrap_ci(metric_fn, y_true, y_pred, n=2000, seed=0):
    rng = np.random.default_rng(seed)
    y_true, y_pred = np.asarray(y_true), np.asarray(y_pred)
    stats = []
    for _ in range(n):
        idx = rng.integers(0, len(y_true), len(y_true))
        stats.append(metric_fn(y_true[idx], y_pred[idx]))
    return np.percentile(stats, [2.5, 97.5])
```
For model A versus B, bootstrap the difference on identical resamples; a 95 percent interval excluding zero supports a real improvement. With many comparisons, adjust for multiplicity or hold out a final confirmation set.

## Contamination and leakage checks
1. **Exact duplicates**: hash normalised text (lowercase, collapsed whitespace) across train, validation and test.
2. **Near duplicates**: MinHash or shingled Jaccard similarity above a threshold (for example 0.8) across splits; review matches.
3. **Template leakage**: shared signatures, disclaimers or form text can make examples trivially identifiable; strip or group by template.
4. **Temporal leakage**: training text written after the evaluation period.
5. **Pretraining contamination**: for public benchmarks, check long n-gram overlap (for example 13-gram) between test items and any accessible pretraining or fine-tuning corpora; prefer private, recently created or time-split evaluation sets for decisions.
6. **Label leakage**: features or metadata that encode the label (ticket queue name in the text, annotator notes).

## Embedding similarity analysis
Raw cosine similarities from neural encoders are hard to interpret: many models produce anisotropic embeddings that occupy a narrow cone, so even unrelated texts score well above zero, and the level differs by model, layer and domain.

1. **Unrelated-pair floor.** Alongside every reported similarity, report the distribution of cosine for unrelated pairs drawn from the same corpus, model, layer and preprocessing (random pairs, or pairs known to differ). Interpret a score only relative to that floor, for example as the gap above its mean or as a percentile of it.
2. **Anisotropy measure.** Report the mean cosine between random pairs (the floor mean) as a simple anisotropy measure; optionally add the share of variance explained by the top principal components. A high value means absolute thresholds will not transfer.
3. **Centring.** If you centre vectors (subtract the mean, optionally remove a few dominant principal directions, then renormalise), estimate the mean and directions from a sample of the same domain and split you analyse, not from another corpus, and fit them on training or reference data only so test items do not leak into the transform. Report results with and without centring.
4. **Cross-model comparison.** Cosine values from different models, layers or dimensions are not on a common scale. Compare models by rank-based or task outcomes on the same pairs (Spearman correlation with human judgments, retrieval metrics), or by a representation-similarity index such as centred kernel alignment; align spaces explicitly (for example an orthogonal mapping fitted on held-out anchor pairs) before comparing individual vectors.
5. **Spread and minimum detectable effect.** Report the standard deviation or interquartile range of similarities in each group, the number of pairs, and a bootstrap interval for any difference between groups. Before claiming a difference, compute the smallest difference the sample can detect at the chosen power and significance level; a difference below it is inconclusive, not absent.

## Reporting template
| Item | Value |
|---|---|
| Test set size, class distribution, languages | |
| Baseline (TF-IDF + linear) macro-F1 and 95% CI | |
| Candidate macro-F1, micro-F1 and 95% CI | |
| Per-class precision, recall, support | |
| Slices: language, length bucket, source, time | |
| Robustness probes and results | |
| Contamination checks performed | |
| Known failure patterns with examples (redacted) | |
