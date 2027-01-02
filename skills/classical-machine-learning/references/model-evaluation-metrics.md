# Model evaluation metrics

How to choose, compute and report evaluation metrics for classical supervised models. Metric names refer to scikit-learn functions and scorer strings; verify scorer strings against the installed version.

Freshness: code verified with scikit-learn 1.10; last reviewed 2026-12.

## 1. Two separate questions

1. **Prediction quality**: how good are the scores or probabilities? Use threshold-free, ideally proper, metrics: log loss, Brier score, ROC AUC, average precision, regression losses.
2. **Decision quality**: how good are the actions taken at a chosen threshold or capacity? Use confusion-matrix metrics, cost or net value, precision/recall at k.

Report both. Optimise model selection on prediction quality, then choose the threshold for decision quality.

## 2. Classification metrics

| Metric | scikit-learn | Use when | Caveats |
| --- | --- | --- | --- |
| Log loss | `log_loss`, scorer `neg_log_loss` | Probabilities are consumed; model comparison | Heavily penalises confident errors; sensitive to clipping |
| Brier score | `brier_score_loss`, scorer `neg_brier_score` | Probabilities consumed; more interpretable scale than log loss | Mixes calibration and discrimination; lower is not proof of better calibration |
| ROC AUC | `roc_auc_score`, scorer `roc_auc` | Ranking quality, balanced classes | Can be high when precision is unusable on rare classes |
| Average precision (PR-AUC) | `average_precision_score`, scorer `average_precision` | Rare positive class, screening | Baseline equals positive rate, so compare to prevalence |
| Precision / recall / F1 | `precision_score`, `recall_score`, `f1_score` | Fixed threshold decisions | F1 assumes equal weight of precision and recall; rarely matches real costs |
| Balanced accuracy | `balanced_accuracy_score` | Quick imbalanced summary | Still threshold-dependent |
| Matthews correlation | `matthews_corrcoef` | Single-number summary of a confusion matrix under imbalance | Not cost-aware |
| Precision at k / recall at k | Custom: sort scores, take top k | Fixed review capacity | Choose k from operational capacity |
| Expected cost / net value | Custom scorer via `make_scorer` | Asymmetric costs known | Costs must come from the business owner |

Multiclass: specify `average="macro"` (each class equal), `"weighted"` (by support) or `"micro"` (global counts) deliberately; macro exposes poor minority-class performance.

### Precision at k
```python
import numpy as np

def precision_at_k(y_true, scores, k):
    idx = np.argsort(scores)[::-1][:k]
    return np.asarray(y_true)[idx].mean()
```

### Cost-based threshold sweep (manual alternative to threshold tuners)
```python
import numpy as np
from sklearn.metrics import confusion_matrix

def best_threshold(y_true, proba, cost_fp, cost_fn, grid=np.linspace(0.01, 0.99, 99)):
    costs = []
    for t in grid:
        tn, fp, fn, tp = confusion_matrix(y_true, proba >= t, labels=[False, True]).ravel()
        costs.append(cost_fp * fp + cost_fn * fn)
    i = int(np.argmin(costs))
    return grid[i], costs[i]
```
Run on validation predictions, never on the test set. With calibrated probabilities and per-case costs, the cost-minimising threshold is approximately `cost_fp / (cost_fp + cost_fn)`; use the sweep to confirm.

## 3. Calibration assessment

- Reliability curve: `calibration_curve(y, p, n_bins=10, strategy="quantile")` returns observed fraction of positives and mean predicted probability per bin; plot with `CalibrationDisplay`. Quantile bins avoid empty bins when scores are concentrated.
- Report the number of samples per bin; bins with few samples are noise.
- Expected calibration error (ECE) is a common summary: weighted mean absolute gap between observed frequency and mean prediction across bins; it depends on binning, so report the binning used.
- Calibration methods: `CalibratedClassifierCV(method="sigmoid")` (Platt scaling; few parameters, good for small data and sigmoid-shaped distortion) or `method="isotonic"` (non-parametric; needs more data, can overfit small sets). Calibrate on data not used to fit the base model; the `cv` argument handles this by cross-fitting.
- Logistic regression is often reasonably calibrated out of the box; naive Bayes, SVMs and boosted or bagged trees often are not. Always check rather than assume.

## 4. Regression metrics

| Metric | scikit-learn | Use when |
| --- | --- | --- |
| MAE | `mean_absolute_error`, scorer `neg_mean_absolute_error` | Robust to outliers; target functional is the median |
| RMSE | `root_mean_squared_error` (scikit-learn 1.4 or later), or `np.sqrt(mean_squared_error(...))` | Large errors disproportionately costly; target functional is the mean |
| R^2 | `r2_score` | Explained variance relative to predicting the mean; not comparable across datasets |
| MAPE | `mean_absolute_percentage_error` | Targets far from zero; scale-free reporting |
| Pinball / quantile loss | `mean_pinball_loss(alpha=...)` | Quantile forecasts, prediction intervals |
| Poisson / Tweedie deviance | `mean_poisson_deviance`, `mean_tweedie_deviance` | Counts, claims, non-negative skewed targets |

Report the residual distribution, residuals versus predicted value, and residuals by segment; a single aggregate hides heteroscedasticity and segment bias.

## 5. Baselines

| Task | Baseline |
| --- | --- |
| Classification | `DummyClassifier(strategy="prior")` for probabilities, `"most_frequent"` for labels, `"stratified"` for random-guess comparison |
| Regression | `DummyRegressor(strategy="mean")` or `"median"` |
| Forecasting | Naive last value, seasonal naive |
| Ranking | Popularity or recency ordering |
| Business | The current rule or manual process, measured on the same data |

A model that does not beat the business baseline by a margin larger than its uncertainty should not ship.

## 6. Uncertainty in estimates

- Cross-validation: report mean and standard deviation across folds; folds are not independent, so treat the standard deviation as a rough spread, not a formal confidence interval.
- Holdout bootstrap confidence interval:
```python
import numpy as np
from sklearn.metrics import average_precision_score

def bootstrap_ci(y, p, metric=average_precision_score, n=2000, alpha=0.05, seed=0):
    rng = np.random.default_rng(seed)
    y, p = np.asarray(y), np.asarray(p)
    stats = []
    for _ in range(n):
        idx = rng.integers(0, len(y), len(y))
        if y[idx].min() == y[idx].max():
            continue
        stats.append(metric(y[idx], p[idx]))
    return np.quantile(stats, [alpha / 2, 1 - alpha / 2])
```
For grouped data, resample groups rather than rows. For comparing two models on the same test set, bootstrap the difference in the metric using paired resamples.

## 7. Slice analysis

- Define slices before looking at results: key segments (region, product, tenure band, device), protected or sensitive attributes where lawful to assess, and time periods.
- For each slice report support, prevalence, primary metric and calibration; flag slices with too few samples rather than over-interpreting them.
- Investigate any slice whose metric is materially below the overall metric; common causes are distribution shift, label quality and missing features.

## 8. Reporting template

```
Model: <name/version>   Data: <dataset version, date range>   Code: <commit>
Primary metric: <metric> = <value> (95% CI <lo, hi>) on <test set description>
Baselines: dummy = <v>, business rule = <v>
Secondary: ROC AUC, Brier, log loss, ...
Calibration: reliability curve attached; ECE (10 quantile bins) = <v>
Decision threshold: <t> chosen on validation for <objective>; expected cost per 1k = <v>
Confusion matrix at threshold: TP, FP, FN, TN
Slices: table of support, prevalence, metric
Known limitations: populations out of scope, label delay, leakage checks status
```

## 9. Fairness assessment for decisions about people
Use when predictions feed decisions in credit, employment, housing, insurance, education, health or public services. Legal review decides which attributes may be collected and which tests are required.

1. **Attributes and proxies**: list protected attributes relevant in the jurisdiction and where they are lawfully available for testing. Screen features for proxies (postcode, first name, school, device, commute distance): measure how well each feature, and the feature set, predicts the attribute. Excluding the attribute does not remove its information.
2. **Group metrics**: report per group the selection rate, true-positive rate, false-positive rate, precision and calibration, with confidence intervals. Statistical parity compares selection rates; equalised odds compares error rates; predictive parity and calibration within groups compare the meaning of a score.
3. **Trade-offs**: when base rates differ between groups, a score cannot in general be calibrated within each group and also equalise both false-positive and false-negative rates (proved by Kleinberg, Mullainathan and Raghavan). Choose the criterion with the decision owner and affected-party input, record why, and report the others rather than hiding them.
4. **Counterfactual perturbation tests**: change only the protected attribute, or a known proxy, in otherwise identical records and measure the change in score and decision. Treat this as a screening test; a causal model is needed to claim counterfactual fairness, because other features may be downstream of the attribute.
5. **Explanation and contestability**: for each adverse decision, produce the principal reasons from the factors the model actually used, a route for the person to correct data or request human review, and a log entry. In US credit, adverse-action notices must state specific principal reasons even when the model is complex.
6. **Decision record**: attributes and data sources, metrics and intervals, chosen criterion and rationale, mitigations tried, residual disparities, reviewer sign-off and the monitoring threshold that reopens the review.

## 10. Scorecard feature screening (credit and similar binary risk models)
For a binned feature with bins *i*, let *g_i* and *b_i* be the shares of all goods and all bads in bin *i*.

- Weight of evidence: WoE_i = ln(g_i / b_i). Bins should be monotone in WoE where the business logic expects it, with enough events per bin (commonly at least 5% of records); merge sparse bins.
- Information value: IV = Σ (g_i − b_i) × WoE_i. Common rules of thumb read below 0.02 as unpredictive and above 0.5 as suspiciously strong (check for leakage).
- Population stability index, comparing a reference distribution *r_i* with a current one *c_i* over the same bins: PSI = Σ (c_i − r_i) × ln(c_i / r_i). Common practice treats below 0.1 as stable and above 0.25 as a material shift that needs investigation. Compute per feature and for the score, by segment and by month.

Validation design:
- **Should:** Hold out an out-of-time sample (the most recent periods, never used for binning, selection or tuning) and, where the model will be used across branches, products or partner organisations, an out-of-organisation sample; report discrimination (AUC or Gini) and calibration on each.
- **Should:** Remove features whose permutation importance on the holdout is indistinguishable from a shuffled-noise control feature.
- **Should:** Document the model for independent validation (purpose, data, assumptions, limitations, ongoing monitoring) and run the fairness assessment in section 9 before use; adverse-action reasons must map to the scorecard's actual characteristics.

## 11. Minimum viable experiment entry checks

Before the first model run of a new problem (the full feasibility study and handoff are in `ml-engineering`, [feasibility-study-and-handoff.md](../../ml-engineering/references/feasibility-study-and-handoff.md)):

- The label exists, is defined in writing, and its source and delay are known.
- A baseline from section 5 (majority class, simple rule or current process) is computed on the same split.
- The split mirrors deployment (time-based for forecasting the future), and the leakage checklist has been run.
- The primary metric and the threshold for success are written down before training.
- Slices that matter for the decision are named in advance (section 7).
- Data snapshot, parameters, code commit and environment are recorded for the run.

Report a result that misses the threshold, or beats it only through a changed split or metric, as inconclusive rather than validated.
