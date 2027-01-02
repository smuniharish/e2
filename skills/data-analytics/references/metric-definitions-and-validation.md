# Metric Definitions, Validation and Inference Traps

## 1. Metric definition template

Write every metric down before computing it. Ambiguous definitions are the most common reason two teams report different numbers for "the same" metric.

```text
Name: Weekly active buyers
Question it answers: Is purchasing engagement growing?
Definition: distinct customers with >= 1 completed (not refunded within 14 days) order
            in the ISO week (Mon-Sun, UTC)
Numerator / denominator: count only (no ratio)
Grain: one value per week, optionally per region and channel
Inclusions: all storefronts; marketplace orders
Exclusions: internal and test accounts, fraud-flagged orders, B2B bulk accounts
Source: orders fact table, customers dimension (snapshot as of query time)
Latency: final 15 days after week end (refund window); provisional before that
Owner: commerce analytics
Known caveats: guest checkout customers deduplicated by email hash; cross-device
               duplicates remain
Related / guardrail metrics: revenue per buyer, refund rate
Version: 3 (changed refund window from 7 to 14 days on 2026-06-01)
```

Rules:
- **Ratios:** define both numerator and denominator populations explicitly; make sure the numerator is a subset of the denominator.
- **Averages:** say what the unit is (per user, per session, per order); "average order value" per order and per customer are different numbers.
- **Time:** state the time zone, the event timestamp used, the window and whether late-arriving data is restated.
- **Changes:** version definitions, and restate history or annotate charts at the change.

## 2. Data validation before analysis

Run these on every new data source and on every refresh of an important analysis:

| Check | How | Typical finding |
|---|---|---|
| Completeness | Row counts per day vs expectation; missing partitions | Pipeline gap shows as a fake drop |
| Uniqueness | Duplicate keys at the stated grain | Double-counted orders after a retry |
| Validity | Ranges, allowed values, formats | Negative quantities, test SKUs |
| Consistency | Totals reconcile with a trusted source within tolerance | Finance revenue differs by refunds or tax |
| Timeliness | Latest event time vs now | Stale data presented as current |
| Referential integrity | Orphans in joins | Orders for unknown customers dropped silently by inner joins |
| Distribution shift | Compare distributions with prior period | Tracking change rather than behaviour change |

Explore before you summarise: plot the raw distribution (histogram, time series at fine grain) and look at extreme values and a random sample of rows. Summary statistics alone hide bimodality, heavy tails, outliers and data errors. Robust statistics (median, trimmed mean, interquartile range) are better defaults for skewed business data.

For sustained pipelines, move these checks into automated data quality tests (see `data-quality-engineering`).

## 3. Simpson's paradox

A trend in every subgroup can reverse when the subgroups are combined, because the groups have different sizes and different baselines. Executed example (Python 3.14) using a widely cited treatment comparison in which stone size is the confounder:

```python
groups = {
    # (successes, patients) for treatment A and B
    "small stones": {"A": (81, 87), "B": (234, 270)},
    "large stones": {"A": (192, 263), "B": (55, 80)},
}
tot = {"A": [0, 0], "B": [0, 0]}
for name, g in groups.items():
    for t, (s, n) in g.items():
        tot[t][0] += s
        tot[t][1] += n
    print(name, {t: round(s / n, 3) for t, (s, n) in g.items()})
print("combined", {t: round(s / n, 3) for t, (s, n) in tot.items()})
```
Observed:
```text
small stones {'A': 0.931, 'B': 0.867}
large stones {'A': 0.73, 'B': 0.688}
combined {'A': 0.78, 'B': 0.826}
```
A is better in both groups, yet B looks better overall because B was mostly given to the easier small-stone cases.

Which answer is right depends on the causal structure, not on arithmetic: if the grouping variable (stone size) influences both treatment choice and outcome, compare within groups (or standardise); if the grouping variable is itself caused by the treatment (a mediator), aggregating may be correct. Draw the causal assumptions, state them, and check whether mix shifted between the compared populations. Business versions are common: conversion rates by channel with a changing channel mix; average order value by region with a shifting region mix; model accuracy by segment.

Mix-shift decomposition: split a change in an overall rate into the part due to rates changing within segments and the part due to segment shares changing. Report both.

## 4. Multiple comparisons and p-hacking

Testing many hypotheses and reporting the significant ones inflates false positives. Executed simulation (Python 3.14, seeded): 20 metrics compared between two groups drawn from the same distribution, repeated 2,000 times.

```python
import math, random
rng = random.Random(42)

def p_two_sided(a, b):
    # z-test for a difference in means; both groups have known unit variance here
    z = (sum(a) / len(a) - sum(b) / len(b)) / math.sqrt(2 / len(a))
    return math.erfc(abs(z) / math.sqrt(2))

trials, metrics, n = 2000, 20, 50
any_hit = any_hit_bonf = 0
for _ in range(trials):
    ps = [p_two_sided([rng.gauss(0, 1) for _ in range(n)],
                      [rng.gauss(0, 1) for _ in range(n)]) for _ in range(metrics)]
    any_hit += min(ps) < 0.05
    any_hit_bonf += min(ps) < 0.05 / metrics
print("at least one 'significant' metric:", any_hit / trials)
print("with Bonferroni correction:", any_hit_bonf / trials)
print("theory:", round(1 - 0.95 ** metrics, 3))
```
Observed: 0.651 of trials produced at least one "significant" difference with no real effect (theory 0.642); with a Bonferroni-corrected threshold, 0.0485.

Practices:
- **Pre-register** the primary metric, hypothesis, sample size and analysis before looking at results.
- **Correct** for multiple comparisons when several are tested (Bonferroni or Holm for family-wise error; false discovery rate control for exploratory screens).
- **Do not peek and stop** at the first significant result; use a fixed horizon or a sequential method designed for repeated looks.
- **Report effect sizes with confidence intervals,** not only p-values. A p-value is not the probability that the hypothesis is true, does not measure the size or importance of an effect, and should not be the sole basis for a decision; conclusions need full reporting of what was tried.
- **Separate exploration from confirmation:** exploratory findings are hypotheses for a new test, not results.
- **Report everything tested,** including null results and excluded data, with reasons.

See `statistical-analysis` for test selection, power and sequential designs.

## 5. Other traps

| Trap | Symptom | Guard |
|---|---|---|
| Survivorship bias | Analysing only users or products that still exist | Start from the full population at the start of the period |
| Regression to the mean | Worst performers "improve" after any intervention | Compare against a control group |
| Selection bias | Opt-in users differ from everyone else | Randomise, or model selection explicitly |
| Base-rate neglect | Large percentage change on a tiny base | Show absolute numbers alongside percentages |
| Ecological fallacy | Group-level correlation assumed for individuals | Analyse at the level of the claim |
| Correlation as causation | Feature usage "drives" retention | Experiment or careful causal design; state as association |
| Seasonality and calendar effects | Week-over-week change from a holiday | Year-over-year or seasonal comparison; annotate events |
| Denominator drift | Rate changes because population definition changed | Versioned definitions; consistency checks |

## 6. Choosing a visual

| Message | Chart | Avoid |
|---|---|---|
| Change over time | Line chart (time on x-axis, consistent intervals) | Pie charts over time; 3D |
| Compare categories | Horizontal bar chart sorted by value, axis starting at zero | Truncated bar axes |
| Distribution | Histogram, box or violin plot, empirical CDF | Bar of means without spread |
| Relationship | Scatter plot, with trend line and uncertainty band if justified | Dual y-axes implying correlation |
| Part to whole | Stacked bar or a few-slice pie (at most about five parts) | Many-slice pies |
| Retention | Cohort heat map or retention curves by cohort | Single blended retention number |
| Uncertainty | Error bars or intervals with their meaning stated | Point estimates alone |

Label units, time zone, data date and definition version on every chart. Use colour palettes that remain distinguishable for colour-vision deficiencies and do not encode meaning in colour alone (see `accessibility-engineering`). Order categories meaningfully. Annotate known events and data issues directly on the chart.

## 7. Analysis feasibility check

Before committing to an analysis that may need modelling or a new data source, check feasibility and record it (for ML-scale questions use the feasibility study in `ml-engineering`, [feasibility-study-and-handoff.md](../../ml-engineering/references/feasibility-study-and-handoff.md)):

1. **Decision:** which decision the analysis informs and what result would change it. If no result would change the decision, stop.
2. **Data:** required fields exist at the needed grain and time range, access is approved, and known quality issues are listed.
3. **Framings:** list the candidate ways to answer the question (descriptive comparison, cohort analysis, experiment, model) before choosing one.
4. **Baseline:** the current figure or simple rule the analysis must improve on.
5. **Pre-registered threshold:** what difference would count as meaningful, set before looking at results.
6. **Verdict:** record the outcome as supported, not supported, mixed, inconclusive or not evaluable, separately from whether the analysis ran as planned.
7. **Reproducibility:** data snapshot, parameters, code commit and environment.
