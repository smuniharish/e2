# Experiment and A/B analysis

Practical procedures for analysing online controlled experiments, canary comparisons and quasi-experiments, with the pitfalls that most often invalidate them.

Freshness: verify against current SciPy and statsmodels documentation; last reviewed 2026-12.

## 1. Before launch

| Item | Decision to record |
|---|---|
| Randomisation unit | User, account, device, session, cluster (region, marketplace), or time slot (switchback) |
| Analysis unit | Must equal the randomisation unit or use variance methods that respect it |
| Primary metric | Exactly one, with direction and minimum practically important effect |
| Guardrails | Small set of harm metrics (errors, latency, crash rate, unsubscribes) with non-inferiority margins |
| Allocation | Designed split, for example 50/50 or 10/90 |
| Sample size and duration | From power calculation, rounded up to whole weekly cycles |
| Stopping rule | Fixed horizon, or a named sequential design with its boundaries |
| Triggering | Which users are counted (exposed to the changed surface) and the exposure logging point |
| Interference risk | Shared inventory, social graph, marketplaces, caches, rate limits that couple arms |

Run an A/A test on new experimentation infrastructure: identical arms should produce significant differences at roughly the alpha rate across many metrics and repeated runs; a materially higher rate means the variance estimate or assignment is broken.

## 2. Integrity checks (run before reading any outcome metric)

Sample ratio mismatch:
```python
from scipy import stats
n_a, n_b = 50_412, 49_210
total = n_a + n_b
chi2, p = stats.chisquare([n_a, n_b], f_exp=[total * 0.5, total * 0.5])
# A very small p (a strict threshold such as 0.001 is common) means assignment or logging is broken.
```
Common causes: bot filtering that differs by arm, redirects that drop users, crashes in one variant before logging, caching, assignment based on a non-random key, late exposure logging.

Other checks:
- Units appearing in more than one arm.
- Pre-period metric balance (standardised mean difference near zero).
- Missing outcome data rate by arm.
- Exposure timestamps relative to assignment.

## 3. Peeking and sequential testing

Repeatedly evaluating a fixed-horizon test and stopping at the first p below 0.05 inflates the false positive rate substantially; the more looks, the worse. Demonstrate it for stakeholders with simulation:

```python
import numpy as np
from scipy import stats
rng = np.random.default_rng(7)
false_pos, sims, looks, n_per_look = 0, 2000, 20, 500
for _ in range(sims):
    a = rng.normal(size=looks * n_per_look)
    b = rng.normal(size=looks * n_per_look)          # no true difference
    for k in range(1, looks + 1):
        n = k * n_per_look
        if stats.ttest_ind(a[:n], b[:n], equal_var=False).pvalue < 0.05:
            false_pos += 1
            break
print(false_pos / sims)   # far above 0.05
```

Valid options when interim looks are needed:
- **Group-sequential designs** with a pre-set number of looks and an alpha-spending function. O'Brien-Fleming-type boundaries are very strict early and close to the nominal level at the end; Pocock-type boundaries are constant and make early stopping easier at the cost of a stricter final threshold.
- **Always-valid inference** (for example mixture sequential probability ratio tests or confidence sequences) allows continuous monitoring with a guaranteed error rate at some loss of power.
- Monitoring guardrails for severe harm with a separate, deliberately sensitive rule is acceptable; it is a safety stop, not an efficacy claim.

## 4. Ratio metrics and the delta method

Metrics such as clicks per page view or revenue per session have a denominator that varies by user. With user randomisation, aggregate per user (Y_i numerator total, X_i denominator total) and estimate R = mean(Y) / mean(X). Approximate variance:

Var(R) is approximately (1/n) [ Var(Y)/mu_X^2 - 2 mu_Y Cov(X, Y)/mu_X^3 + mu_Y^2 Var(X)/mu_X^4 ]

```python
def ratio_delta(y, x):
    n = len(y)
    mx, my = x.mean(), y.mean()
    vx, vy = x.var(ddof=1), y.var(ddof=1)
    cxy = np.cov(x, y, ddof=1)[0, 1]
    r = my / mx
    var_r = (vy / mx**2 - 2 * my * cxy / mx**3 + my**2 * vx / mx**4) / n
    return r, var_r
# Difference between arms: r_b - r_a, variance var_a + var_b (independent arms).
```

A cluster bootstrap over users is a good cross-check.

## 5. Variance reduction with pre-period covariates

CUPED-style adjustment: Y_adj = Y - theta (X - mean(X)), with X the same metric in a pre-experiment window and theta = Cov(Y, X) / Var(X) estimated on pooled data. Variance falls by a factor of (1 - rho^2) where rho is the correlation between X and Y. It is equivalent to including X as a covariate in a regression with the treatment indicator. The covariate must be measured before assignment; using post-assignment data biases the estimate.

## 6. Novelty, primacy and time effects

- Plot the daily treatment effect and the effect by days since first exposure. A decaying effect indicates novelty; a growing one indicates learning or primacy.
- Cover at least one full weekly cycle; longer when behaviour is monthly.
- Holiday, outage or marketing events during the window limit external validity; record them.
- Returning-user and new-user populations can respond differently; pre-declare this split if it matters.

## 7. Interference and network effects

When treated units affect control units (shared marketplace supply, social feeds, shared caches, rate limiters, ML models retrained on mixed traffic), the simple comparison is biased. Options: cluster randomisation by graph community or geography, switchback designs that alternate whole time slots, or holdout regions. Each reduces effective sample size; compute power on the number of clusters or slots, not users.

## 8. Canary comparisons in production

- Treat a canary as a small, time-boxed experiment comparing the new version against a concurrently running control on equivalent traffic, not against yesterday's baseline.
- Choose a handful of metrics that indicate user-visible harm (error ratio, latency quantiles) and define acceptable deviation in advance; too strict causes false rollbacks, too loose lets defects pass.
- Low traffic or off-peak windows may not exercise load-dependent defects; size and time the canary to be representative.
- Avoid overlapping canaries on the same population; their signals contaminate each other.
- Latency comparisons should use quantile-appropriate methods (bootstrap of quantiles, or counts above a threshold treated as a proportion), never means alone.

## 9. Quasi-experimental designs

### Difference-in-differences
```python
import statsmodels.formula.api as smf
# panel: one row per unit per period; treated = 1 for treated group, post = 1 after change
did = smf.ols("y ~ treated * post", data=panel).fit(
    cov_type="cluster", cov_kwds={"groups": panel["unit_id"]})
effect = did.params["treated:post"]
```
- Identifying assumption: absent treatment, both groups would have followed parallel trends. Plot pre-period trends and test pre-period placebo effects.
- Cluster standard errors at the unit level; with few clusters, inference is fragile.
- Staggered adoption with heterogeneous effects biases the classic two-way fixed-effects estimator; use estimators designed for staggered timing and get specialist review.

### Propensity-score methods
- Model treatment assignment from pre-treatment covariates only.
- Check overlap: units with propensity near 0 or 1 have no comparable counterparts; trim and state the resulting estimand.
- Check balance after matching or weighting (standardised mean differences; a common heuristic target is below 0.1).
- Extreme weights inflate variance; report effective sample size.
- No propensity method addresses unmeasured confounders; run a sensitivity analysis describing how strong such a confounder would need to be to explain away the effect.

### Interrupted time series
- Model level and slope change at the intervention with autocorrelation-aware errors.
- Vulnerable to co-occurring events; add a comparison series when possible.

## 10. Readout checklist

- [ ] SRM and integrity checks passed.
- [ ] Primary metric effect, CI and decision against the pre-set minimum effect.
- [ ] Guardrails evaluated against non-inferiority margins.
- [ ] Stopping rule respected; interim looks disclosed.
- [ ] Unit of analysis and variance method stated.
- [ ] Novelty and time-trend plots inspected.
- [ ] Segment results labelled exploratory unless pre-registered, with multiplicity control.
- [ ] Known interference, incidents and external events listed.

## Frequentist or Bayesian
- Choose frequentist when you need error-rate guarantees, regulatory familiarity, or a simple fixed design.
- Choose Bayesian when you need a direct probability statement for a decision, must incorporate genuine prior information, or have a hierarchical structure with many small groups. Pre-register the prior and run prior sensitivity. Bayesian monitoring does not remove the cost of optional stopping on frequentist error rates.

## Causal designs without randomisation
- Clean policy change at a known time with an unaffected comparison group: difference-in-differences; check parallel pre-trends.
- Rich measured covariates, treatment chosen on observables: regression adjustment, matching or inverse-propensity weighting; check overlap and covariate balance after weighting. Unmeasured confounding remains possible.
- Assignment by threshold on a score: regression discontinuity near the threshold.
- If none apply, report association only.
