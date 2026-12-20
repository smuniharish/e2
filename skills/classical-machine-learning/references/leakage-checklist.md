# Leakage checklist for classical ML

Leakage makes offline evaluation optimistic and production performance disappointing. Run every check below before trusting a model comparison. Each check lists the question, a concrete test and the fix.

## 1. Target leakage (features that encode the answer)

| Check | Test | Fix |
| --- | --- | --- |
| Feature created after the prediction moment | For every feature, record the source table and the timestamp at which its value becomes known; compare to the prediction timestamp | Rebuild the feature "as of" the prediction moment (point-in-time join) or drop it |
| Feature is a proxy of the label | Single-feature screen: train a shallow model per feature and flag AUC > 0.9 or R^2 far above the rest | Interview the data owner about how the field is populated |
| Label-derived aggregates | Search feature code for joins to the label table or outcome events | Compute aggregates only from events strictly before the prediction moment |
| Operational side effects | Fields set by the process the model will replace (e.g. "assigned_to_fraud_team") | Exclude fields written by downstream processes |
| Identifier leakage | Row IDs or sequence numbers correlated with label due to batch ingestion | Drop identifiers; check importance of ID-like columns |

Single-feature screen:
```python
from pandas.api.types import is_numeric_dtype
from sklearn.model_selection import cross_val_score
from sklearn.tree import DecisionTreeClassifier

def single_feature_screen(X, y, cv, threshold=0.9):
    flagged = []
    for col in X.columns:
        x = X[[col]].copy()
        # Covers object, category and the default string dtype of pandas 3.
        if not is_numeric_dtype(x[col]):
            x[col] = x[col].astype("category").cat.codes
        x = x.fillna(-999)
        auc = cross_val_score(DecisionTreeClassifier(max_depth=3), x, y,
                              cv=cv, scoring="roc_auc").mean()
        if auc >= threshold:
            flagged.append((col, round(auc, 3)))
    return sorted(flagged, key=lambda t: -t[1])
```
A flag is a reason to investigate, not proof of leakage; some features are legitimately strong.

## 2. Train-test contamination (fitting on evaluation data)

Steps that learn from data and therefore must be fitted on training folds only:
- Scaling and normalisation, imputation with statistics, PCA and other projections.
- Encoders that learn categories, frequencies or target statistics (one-hot vocabulary, target encoding, frequency encoding).
- Feature selection driven by the target (univariate tests, model-based selection, recursive elimination).
- Resampling (undersampling, oversampling, SMOTE).
- Text vectorisers (vocabulary, IDF weights).
- Outlier removal based on data statistics.
- Any hyperparameter, threshold or calibration choice.

Test: grep the code for `.fit(`, `.fit_transform(` and pandas operations computing statistics (`.mean()`, `.std()`, `.quantile()`, `value_counts()`) on the full dataset before the split. Every such call should be inside a `Pipeline` passed to the cross-validation or search object, or applied to the training portion only.

Shuffled-label sanity test:
```python
import numpy as np
from sklearn.model_selection import cross_val_score

rng = np.random.default_rng(0)
y_perm = rng.permutation(y_train)
score = cross_val_score(full_pipeline, X_train, y_perm, cv=cv, scoring="roc_auc").mean()
assert score < 0.55, f"Permuted labels score {score:.3f}; contamination likely"
```
Adjust the bound to the metric: ROC AUC near 0.5, average precision near the positive rate.

## 3. Temporal leakage

| Check | Test | Fix |
| --- | --- | --- |
| Random split on time-dependent data | Inspect the splitter; plot train and test date ranges | Use forward-chaining splits and a most-recent holdout |
| Training window overlaps label horizon | Label at time t depends on events up to t + H; training rows within H of the test start leak | Add a gap of at least H between train end and test start (`TimeSeriesSplit(gap=...)` or manual purge) |
| Features using future data | Rolling windows computed with centred windows, backfill, or full-history normalisation | Use trailing windows only; compute with `closed="left"` style semantics; fit scalers on past data |
| Backfilled or corrected records | Source tables updated after the fact (late-arriving corrections) | Use snapshot or bitemporal data reflecting what was known at the time |
| Target drift masked | Label rate varies over time | Report metrics per time period, not only pooled |

Assertion:
```python
horizon = pd.Timedelta(days=30)
assert train["event_time"].max() + horizon <= test["event_time"].min(), "train window overlaps test horizon"
```

## 4. Group leakage

Entities with many rows (customers, patients, devices, sessions, documents split into chunks, images of the same object) let the model memorise entity-specific patterns.

```python
overlap = set(train["customer_id"]) & set(test["customer_id"])
assert not overlap, f"{len(overlap)} customers appear in both train and test"
```
Fix: `GroupKFold`, `StratifiedGroupKFold` or `GroupShuffleSplit` with the entity column as `groups`. Decide whether deployment predicts for new entities (strict group split) or known entities (time split may be enough); match evaluation to that reality.

Near-duplicate leakage: hash normalised rows or text (lowercase, strip whitespace) and check for identical hashes across splits; for images, use perceptual hashes.
```python
key_cols = [c for c in X.columns if c not in ("row_id",)]
h_train = pd.util.hash_pandas_object(train[key_cols], index=False)
h_test = pd.util.hash_pandas_object(test[key_cols], index=False)
dupes = set(h_train) & set(h_test)
```

## 5. Evaluation process leakage

- Test set consulted repeatedly during development: track the number of test evaluations; ideally one.
- Feature engineering decisions made by looking at all data: do EDA on training data only.
- Hyperparameters and thresholds chosen on the reporting set: use inner CV or a validation period.
- Early stopping on the test set: early stopping must use a validation split carved from training data.
- Publishing the best of many models without correction: report all candidates or estimate with nested CV.

## 6. Training-serving skew (production leakage in reverse)

| Check | Test |
| --- | --- |
| Feature logic duplicated in training and serving code | Compute features for a sample of production requests with both code paths; assert equality within tolerance |
| Default values differ | Compare missing-value handling and defaults between pipelines |
| Data freshness differs | Training uses end-of-day snapshots, serving uses real-time values; compare distributions for the same entities |
| Categorical vocabulary changes | Count unseen categories at serving time; alert on growth |

Best fix: one feature definition used by both paths (shared library or feature store with point-in-time retrieval), and the serialised scikit-learn pipeline including preprocessing, not only the estimator.

## 7. Sign-off table

| Item | Result | Evidence |
| --- | --- | --- |
| Feature availability audit complete | | |
| Single-feature screen run; flags explained | | |
| All fitted steps inside pipeline | | |
| Shuffled-label check near chance | | |
| Temporal gap >= label horizon | | |
| Zero entity overlap (or justified) | | |
| No duplicates across splits | | |
| Test set used once | | |
| Training-serving parity test passed | | |
