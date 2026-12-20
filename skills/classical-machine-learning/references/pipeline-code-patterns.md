# Pipeline code patterns

Code that extends the leakage-safe pipeline in the skill. It assumes the `candidates`, `cv`, `X_train`, `y_train`, `groups_train`, `X_val` and `y_val` objects defined there. Every block was run end to end on synthetic data with scikit-learn 1.10; minimum versions are stated where an API is newer.

## 1. Nested cross-validation
```python
import sklearn
from scipy.stats import loguniform
from sklearn.model_selection import RandomizedSearchCV, StratifiedKFold, cross_val_score

# LogisticRegression regularisation: alpha from scikit-learn 1.10 (C is deprecated, C = 1/alpha).
major_minor = tuple(int(v) for v in sklearn.__version__.split(".")[:2])
reg_param = "clf__alpha" if major_minor >= (1, 10) else "clf__C"

inner = StratifiedKFold(n_splits=4, shuffle=True, random_state=1)
outer = StratifiedKFold(n_splits=5, shuffle=True, random_state=2)
search = RandomizedSearchCV(
    candidates["logreg"],
    {reg_param: loguniform(1e-3, 1e3)},
    n_iter=30, cv=inner, scoring="average_precision", random_state=0, n_jobs=-1,
)
nested_scores = cross_val_score(search, X_train, y_train, cv=outer, scoring="average_precision")
```
The outer mean estimates the performance of the whole tuning procedure; `search.best_score_` from a single search is optimistically biased because the same folds chose and scored the winner. To pass `groups` through both loops, enable metadata routing (`sklearn.set_config(enable_metadata_routing=True)`) and use group-aware splitters in both loops, or build the outer splits by hand.

## 2. Time-series split with a gap
```python
from sklearn.model_selection import TimeSeriesSplit

df = df.sort_values("event_time")
tscv = TimeSeriesSplit(n_splits=5, gap=7)  # gap rows separate train and validation; size it to the label horizon
```
`gap` counts rows, not time. With irregular event rates, build splits from timestamp cut-offs instead and assert the horizon (see the leakage checklist).

## 3. Successive halving search
```python
from sklearn.experimental import enable_halving_search_cv  # noqa: F401  enables the import below
from sklearn.model_selection import HalvingRandomSearchCV
from scipy.stats import loguniform, randint

halving = HalvingRandomSearchCV(
    candidates["hgb"],
    {"clf__learning_rate": loguniform(0.01, 0.3),
     "clf__max_leaf_nodes": randint(15, 128),
     "clf__l2_regularization": loguniform(1e-4, 10)},
    factor=3, scoring="average_precision", cv=cv, random_state=0,
)
halving.fit(X_train, y_train, groups=groups_train)
```
Halving search is still experimental, so the enabling import is required and its API may change without a deprecation cycle.

## 4. Calibration, reliability and threshold tuning
```python
from sklearn.calibration import CalibratedClassifierCV, calibration_curve
from sklearn.metrics import brier_score_loss, confusion_matrix, make_scorer
from sklearn.model_selection import TunedThresholdClassifierCV

calibrated = CalibratedClassifierCV(halving.best_estimator_, method="isotonic", cv=5)
calibrated.fit(X_train, y_train)
p_val = calibrated.predict_proba(X_val)[:, 1]
prob_true, prob_pred = calibration_curve(y_val, p_val, n_bins=10, strategy="quantile")
print("Brier", brier_score_loss(y_val, p_val))

def net_value(y_true, y_pred, gain_tp=40.0, cost_fp=5.0):
    # Value relative to taking no action: a missed positive earns nothing.
    tn, fp, fn, tp = confusion_matrix(y_true, y_pred, labels=[0, 1]).ravel()
    return gain_tp * tp - cost_fp * fp

tuned = TunedThresholdClassifierCV(calibrated, scoring=make_scorer(net_value), cv=5)
tuned.fit(X_train, y_train)
print("threshold", tuned.best_threshold_)
```
- `TunedThresholdClassifierCV` needs scikit-learn 1.5 or later; on older versions sweep thresholds on validation predictions (see the metrics reference).
- Sanity check: for well-calibrated probabilities the value-maximising threshold is near `cost_fp / (cost_fp + gain_tp)`, here 5 / 45, about 0.11 (the test run tuned to about 0.15 because expected value is flat near the optimum). A tuned threshold several times away from this suggests poor calibration or a scorer bug.
- Prefer sigmoid (or `method="temperature"`, scikit-learn 1.8 or later, mainly for multiclass) when the calibration data is small; isotonic regression is more flexible but overfits small calibration sets. Check the reliability curve and Brier score before and after.
- Do not calibrate or tune on the final test set. Cost values come from the decision owner, not from the modeller.

## 5. Interpretation
```python
from sklearn.inspection import PartialDependenceDisplay, permutation_importance

model = tuned  # any fitted estimator or pipeline that accepts raw columns
r = permutation_importance(model, X_val, y_val, scoring="average_precision",
                           n_repeats=10, random_state=0, n_jobs=-1)
order = r.importances_mean.argsort()[::-1]
for i in order[:15]:
    print(X_val.columns[i], round(r.importances_mean[i], 4), "+/-", round(r.importances_std[i], 4))

PartialDependenceDisplay.from_estimator(model, X_val, ["tenure_days", "monthly_spend"], kind="both")
```
- Permutation importance on a fitted pipeline permutes raw input columns, which keeps one-hot groups together. Compute it on held-out data; training-set importance rewards overfitting.
- Correlated features share and dilute importance; drop-group or cluster-then-permute analyses address this.
- Partial dependence (`kind="both"` overlays individual conditional expectation lines) assumes the plotted feature can vary independently of the others; with strong correlation it shows unrealistic combinations.
- SHAP values explain the model, not the world: they inherit correlation issues, depend on the background data, and must not be presented as causal effects.

## 6. Troubleshooting
- Large train-validation gap (high variance): increase regularisation, reduce depth or leaves, add data, or remove high-cardinality identifiers.
- Both train and validation low (high bias): add informative features, reduce regularisation, check label noise and the label definition.
- Unstable fold scores: too few positives per fold; use repeated stratified CV, fewer folds or group-aware stratification.
- Slow search: reduce the grid, use randomized or halving search, cache preprocessing with `Pipeline(memory=...)`, set `n_jobs`.
- Different results between runs: fix `random_state` in splitters and estimators and record library versions.
- `FutureWarning` about a deprecated parameter: pin the scikit-learn version in the training environment and migrate before the stated removal release; do not silence the warning globally.
