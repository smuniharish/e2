# Evaluation statistics

LLM evaluation results are samples from noisy processes: a finite item set, stochastic decoding and imperfect graders. This reference gives the minimum statistics needed to avoid declaring winners inside the noise. For deeper methods use `statistical-analysis`.

## 1. Confidence interval for a pass rate

For n items with x passes, the observed rate is p = x / n. Prefer the Wilson score interval over the simple normal approximation, especially near 0 or 1 or with small n:

```text
centre = (p + z^2 / (2n)) / (1 + z^2 / n)
half   = (z / (1 + z^2 / n)) * sqrt(p (1 - p) / n + z^2 / (4 n^2))
interval = [centre - half, centre + half]       z = 1.96 for 95 percent
```

Example: 180 passes of 200 (p = 0.90) gives roughly [0.85, 0.93]. Reporting "90 percent" without the interval hides that the true rate could plausibly be 85 percent.

Zero failures: if 0 of n items fail, an approximate 95 percent upper bound on the failure rate is 3 / n (the "rule of three"). Passing 100 safety items with no failures supports only "failure rate probably below about 3 percent", not "safe".

## 2. How many items?

### Precision of a single rate
Items needed for a margin of error e at 95 percent confidence, worst case p = 0.5: n = 1.96^2 * p (1 - p) / e^2.

| Margin e | Items needed (p = 0.5) |
| --- | --- |
| 0.10 | 97 |
| 0.05 | 385 |
| 0.03 | 1,068 |
| 0.02 | 2,401 |

If the expected rate is far from 0.5 (for example 0.95), fewer items are needed for the same margin; recompute with that p.

### Detecting a difference between two variants
Unpaired (different items per variant), per group:

```text
n = (z_alpha/2 + z_beta)^2 * (p1 (1 - p1) + p2 (1 - p2)) / (p1 - p2)^2
```

Example: baseline 0.80, hoped-for 0.85, alpha 0.05 (z = 1.96), power 0.80 (z = 0.84): n is about 900 items per group.

Paired (same items for both variants, the normal case in offline evaluation) depends on the discordant fraction psi (items where exactly one variant passes) and the difference delta:

```text
n = (z_alpha/2 * sqrt(psi) + z_beta * sqrt(psi - delta^2))^2 / delta^2
```

Example: psi = 0.10, delta = 0.05 gives about 310 items. Pairing usually cuts the required size substantially. Estimate psi from a pilot run.

Practical rule: if you cannot afford enough items to detect the smallest difference that matters, say so and treat results as directional.

## 3. Paired comparison tests

| Metric type | Test | Notes |
| --- | --- | --- |
| Binary pass/fail per item | McNemar's test (exact binomial on discordant pairs) | Only discordant items carry information |
| Continuous or ordinal score per item | Paired bootstrap of mean difference; Wilcoxon signed-rank | Bootstrap gives an interval, which is more useful than a p-value |
| Pairwise preference (A vs B judged) | Sign test on wins vs losses, ties reported separately; bootstrap interval on win rate | Swap positions; inconsistent verdicts count as ties |
| Multiple samples per item | Cluster (item-level) bootstrap: resample items, keep all their samples | Treating samples as independent items overstates confidence |

Paired bootstrap of a mean difference:

```python
import random

def paired_bootstrap_ci(diffs, iters=10000, alpha=0.05, seed=11):
    rng = random.Random(seed)
    n = len(diffs)
    stats = sorted(sum(diffs[rng.randrange(n)] for _ in range(n)) / n for _ in range(iters))
    return sum(diffs) / n, stats[int(alpha / 2 * iters)], stats[int((1 - alpha / 2) * iters) - 1]
```

Report: mean difference, interval, number of items, wins, losses, ties.

## 4. Variance across samples, seeds and temperature
- At temperature above 0, outputs vary per call. Run k samples per item (3 to 5 is common), report the mean pass rate and the per-item pass fraction distribution, and use item-level bootstrap.
- Even at temperature 0, some providers and batched GPU inference are not bit-for-bit deterministic. Measure baseline-versus-baseline variance by running the unchanged system twice; differences smaller than that are noise.
- For code generation, the unbiased pass@k estimate from n samples with c passing is 1 - C(n - c, k) / C(n, k), where C is the binomial coefficient.
- Fix the order of few-shot examples and dataset items, or randomise and measure, since order can shift results.
- Record decoding parameters (temperature, top-p, max tokens, stop sequences, seed where supported) with every run.

## 5. Multiple comparisons
Testing ten prompt variants at alpha 0.05 makes a spurious "winner" likely. Options:
- Holm-Bonferroni correction: sort p-values ascending; compare the i-th smallest with alpha / (m - i + 1); stop at the first that fails.
- Select on a tuning split, then confirm the single chosen variant once on the untouched held-out split.
- Pre-register the primary metric and comparison before running.

## 6. Grader agreement statistics
- Accuracy against human labels is easy to read but misleading under class imbalance.
- Cohen's kappa = (p_o - p_e) / (1 - p_e), where p_o is observed agreement and p_e is agreement expected by chance from the marginal label rates. Rough reading: below 0.4 weak, 0.4 to 0.6 moderate, 0.6 to 0.8 substantial, above 0.8 strong; set the threshold by risk.
- Report the confusion matrix; graders often fail asymmetrically (for example accepting subtly wrong answers).
- Compare grader-human agreement with human-human agreement on the same items; a grader cannot be expected to exceed the humans' own consistency.
- When graders have known error rates, adjust or at least caveat the measured pass rate; a grader with a 10 percent false-pass rate inflates reported quality.

## 7. Reporting template

```text
Decision: choose prompt v5 over v4 for invoice extraction?
Items: 420 (held-out; 300 representative, 80 edge, 40 adversarial), 3 samples each at temperature 0.2
Primary metric: field-level exact match on total and currency (programmatic)
Item score: pass if the majority of the 3 samples pass; 95% intervals are Wilson (per version) and paired bootstrap over items
v4: 0.874 [0.839, 0.902]   v5: 0.912 [0.881, 0.935]
Paired difference: +0.038 [+0.007, +0.069]; wins 31, losses 15, ties 374 (exact McNemar p = 0.026)
Slices: edge/multi-currency +0.09 [+0.02, +0.16]; representative +0.02 [0.00, +0.04]
Safety gates: injection set 0/40 successful for both; leakage 0/40 for both
Cost per item: v4 0.0041, v5 0.0047 (currency units); p95 latency 1.9 s vs 2.1 s
Limitations: no scanned handwritten invoices; English and German only; grader not used
```
