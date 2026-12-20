# Test selection and assumptions

Detailed procedures for choosing a test, checking its assumptions, computing effect sizes and diagnosing regression models. Code targets current SciPy and statsmodels; argument names and return types occasionally change, so run against the installed versions.

Freshness: verify against current SciPy and statsmodels documentation; last reviewed 2026-12.

## 1. Pre-analysis questions

Answer these before picking any test:

1. What is the estimand? (difference in means, difference in medians, ratio, probability of superiority, odds ratio, hazard ratio)
2. What is the independent unit? If one user contributes many rows, the user is the unit.
3. Are observations paired or matched?
4. What is the outcome type? (continuous, binary, count, ordinal, time-to-event, compositional)
5. How large is n per group and how skewed or heavy-tailed is the outcome?
6. Is the comparison confirmatory (pre-specified) or exploratory?

## 2. Assumption checks by method

| Method | Assumptions that matter | How to check | If violated |
|---|---|---|---|
| Welch t-test | Independence; approximately normal sampling distribution of the mean | Design review; skew and n (heavy skew with n in the tens is a warning); bootstrap the mean and compare | Bootstrap CI, transform, or change estimand to median/trimmed mean |
| Student t-test (pooled) | As Welch plus equal variances | Do not pre-test variances and switch; just use Welch | Use Welch |
| Paired t-test | Independence of pairs; differences approximately normal | Plot differences | Wilcoxon signed-rank or bootstrap of differences |
| Mann-Whitney U | Independence; tests whether one distribution tends to give larger values | Compare distribution shapes; it is a test of a shift only when shapes are equal | Report probability of superiority rather than claiming a median difference |
| Chi-square independence | Independence; expected counts large enough (commonly all expected at least 5) | Inspect `expected` returned by the function | Fisher exact or Monte Carlo permutation |
| One-way ANOVA | Independence, normal residuals, equal variances | Residual plots | Welch ANOVA, Kruskal-Wallis, or regression with robust errors |
| OLS regression | Linearity, independent errors, constant variance, no extreme influence, low collinearity; normal errors only for small-sample exact inference | Residual vs fitted, scale-location, Q-Q, Cook's distance, VIF | Transform, add terms, robust (HC3) or cluster errors, investigate influential points |
| Logistic regression | Independence, linearity in the log-odds for continuous predictors, enough events per parameter, no perfect separation | Binned residuals, splines comparison, convergence warnings | Penalised regression, merge sparse categories, exact methods |

Normality tests (Shapiro-Wilk and similar) are poor gatekeepers: with small n they lack power and with large n they reject trivial departures. Judge by plots, skew and the robustness of the chosen method.

## 3. Worked examples

```python
import numpy as np
from scipy import stats

# Two independent continuous samples
res = stats.ttest_ind(treatment, control, equal_var=False)          # Welch
mw = stats.mannwhitneyu(treatment, control, alternative="two-sided")

# Paired
paired = stats.ttest_rel(after, before)
wil = stats.wilcoxon(after, before)

# 2x2 table [[conv_A, nonconv_A], [conv_B, nonconv_B]]
table = np.array([[120, 880], [150, 850]])
chi2, p, dof, expected = stats.chi2_contingency(table)    # Yates correction applied for 2x2 by default
odds_ratio, p_fisher = stats.fisher_exact(table)

# Two proportions with statsmodels
from statsmodels.stats.proportion import proportions_ztest, proportion_confint
z, p_z = proportions_ztest(count=[150, 120], nobs=[1000, 1000])
lo, hi = proportion_confint(count=150, nobs=1000, alpha=0.05, method="wilson")
```

Note on the 2x2 chi-square: SciPy applies a continuity correction to 2x2 tables by default (`correction=True`), which makes it more conservative than the uncorrected two-proportion z-test. Decide which you are reporting and state it.

## 4. Effect sizes

| Effect size | Formula | Notes |
|---|---|---|
| Mean difference | mean_B - mean_A | Report in outcome units with CI first |
| Relative lift | (mean_B - mean_A) / mean_A | CI needs delta method or bootstrap; undefined when mean_A near 0 |
| Cohen's d | (mean_B - mean_A) / s_pooled, s_pooled = sqrt(((n_A-1)s_A^2 + (n_B-1)s_B^2) / (n_A+n_B-2)) | Conventional small/medium/large labels 0.2/0.5/0.8 are context-free; prefer domain units |
| Hedges' g | d multiplied by J = 1 - 3 / (4(n_A+n_B) - 9) | Small-sample bias correction |
| Probability of superiority | U / (n_A n_B), with U counting pairs where B exceeds A and ties as one half | Directly interpretable; Cliff's delta = 2 PS - 1 |
| Risk difference | p_B - p_A | Absolute impact; preferred for decisions |
| Relative risk | p_B / p_A | Intuitive for rare outcomes |
| Odds ratio | (p_B/(1-p_B)) / (p_A/(1-p_A)) | Approximates relative risk only for rare outcomes; native to logistic regression |

Always pair an effect size with an interval. A large standardised effect with a CI spanning zero is not established.

## 5. Multiple comparisons by hand

Holm (controls FWER at alpha):
1. Sort the m p-values ascending: p(1) <= p(2) <= ... <= p(m).
2. For i = 1..m, reject while p(i) <= alpha / (m - i + 1).
3. Stop at the first non-rejection; all remaining are not rejected.

Benjamini-Hochberg (controls FDR at q under independence or positive dependence):
1. Sort ascending.
2. Find the largest k with p(k) <= (k / m) q.
3. Reject hypotheses 1..k.

Bonferroni simply tests each at alpha / m; Holm dominates it and should be the default for FWER. For arbitrary dependence among tests with FDR, the Benjamini-Yekutieli variant (`method="fdr_by"`) is valid but more conservative.

## 6. Regression diagnostics

```python
import statsmodels.formula.api as smf
from statsmodels.stats.outliers_influence import variance_inflation_factor
from statsmodels.stats.diagnostic import het_breuschpagan

model = smf.ols("y ~ x1 + x2 + C(segment)", data=df).fit()
resid, fitted = model.resid, model.fittedvalues

# Heteroscedasticity
lm_stat, lm_p, f_stat, f_p = het_breuschpagan(resid, model.model.exog)

# Influence
infl = model.get_influence()
cooks_d = infl.cooks_distance[0]
flagged = np.where(cooks_d > 4 / len(df))[0]       # screening heuristic, not a deletion rule

# Collinearity (exog includes the intercept column at index 0)
X = model.model.exog
vif = [variance_inflation_factor(X, i) for i in range(1, X.shape[1])]

# Robust refit when variance is not constant
robust = model.get_robustcov_results(cov_type="HC3")
```

Interpretation guide:
- Curvature in residual vs fitted: missing non-linearity; add splines, polynomial or log terms.
- Funnel shape: heteroscedasticity; use robust errors or model the variance.
- VIF above roughly 5 to 10: coefficients unstable; interpret jointly or drop redundant predictors. Prediction may still be fine.
- High-influence points: verify the data, report results with and without them, never delete silently.

Logistic specifics:
- Coefficients are log-odds; exponentiate for odds ratios and CI bounds.
- Separation (a predictor perfectly predicts the outcome) produces divergent coefficients; use penalisation or combine categories.
- Discrimination (AUC) and calibration (reliability curve, calibration slope) are different properties; check both if probabilities drive decisions.
- A frequently cited heuristic asks for at least ten outcome events per estimated parameter; fewer risks overfitting.

## 7. Bootstrap details

- Resample the independent unit with replacement, the same size as the original.
- Use at least a few thousand resamples for percentile intervals; more for BCa or extreme quantiles.
- Percentile intervals can under-cover with small n or skewed statistics; BCa corrects bias and skew.
- The bootstrap does not fix dependence, a biased sample, or a statistic that is not smooth (for example the maximum).
- For two-group differences, resample each group independently and compute the difference per replicate.
- Seed the generator and record the seed in the report.

## 8. Bayesian equivalents (when chosen deliberately)

- Binary outcome per arm: Beta(a, b) prior with binomial likelihood gives a Beta(a + successes, b + failures) posterior; P(p_B > p_A) can be estimated by Monte Carlo draws from both posteriors.
- State the prior, show sensitivity to a weaker and stronger prior, and define the decision threshold (for example expected loss below a tolerance) before data collection.
- Report credible intervals as probability statements conditional on the model and prior.

## 9. Reporting template

- Estimand and population.
- n per group, exclusions and reasons.
- Descriptives per group.
- Method, assumptions, checks and their outcomes.
- Effect estimate, interval, units; test statistic and p-value where useful.
- Multiplicity handling.
- Robustness and sensitivity results.
- Limitations and threats to validity.

## Percentile bootstrap for any statistic
```python
import numpy as np
rng = np.random.default_rng(20261220)
def bootstrap_ci(x, stat=np.median, n_boot=10_000, level=0.95):
    x = np.asarray(x)
    idx = rng.integers(0, x.size, size=(n_boot, x.size))
    reps = np.apply_along_axis(stat, 1, x[idx])
    lo, hi = np.percentile(reps, [(1 - level) / 2 * 100, (1 + level) / 2 * 100])
    return stat(x), (lo, hi)
```
`scipy.stats.bootstrap(data, statistic, method="BCa", rng=...)` provides BCa (its default), percentile and basic intervals; recent SciPy releases take the generator through `rng`, older releases through `random_state`.

## Multiplicity and power (statsmodels)
```python
from statsmodels.stats.multitest import multipletests
reject, p_adj, _, _ = multipletests(pvals, alpha=0.05, method="holm")      # or "fdr_bh"

from statsmodels.stats.power import NormalIndPower
from statsmodels.stats.proportion import proportion_effectsize
h = proportion_effectsize(0.105, 0.100)      # Cohen's h for 10.0% -> 10.5%
n_per_arm = NormalIndPower().solve_power(effect_size=h, alpha=0.05, power=0.8, ratio=1.0)
```

## Sample size by hand
- Two means: n per group = 2 (z_{1-alpha/2} + z_{1-beta})^2 sigma^2 / delta^2. With alpha 0.05 and power 0.8 this is roughly 16 sigma^2 / delta^2.
- Two proportions: n per group = (z_{1-alpha/2} + z_{1-beta})^2 [p1(1-p1) + p2(1-p2)] / (p1 - p2)^2.
- Halving the detectable effect quadruples the required sample.

## Regression with robust errors
```python
import statsmodels.formula.api as smf
ols = smf.ols("latency_ms ~ treatment + C(region) + pre_latency_ms", data=df).fit(cov_type="HC3")
logit = smf.logit("converted ~ treatment + C(platform)", data=df).fit()
clustered = smf.ols("y ~ treatment", data=df).fit(cov_type="cluster", cov_kwds={"groups": df["user_id"]})
```
