# Drift monitoring for production models

A layered monitoring design for deployed models, with statistics, threshold calibration, delayed-label strategies and alert rules. Monitoring answers two questions: is the system working, and is the model still fit for its decision?

## 1. Monitoring layers

| Layer | Signals | Typical alert | Latency of signal |
| --- | --- | --- | --- |
| Service health | Request rate, error rate, latency p50/p95/p99, saturation | SLO burn rate | Seconds |
| Data quality | Schema conformance, null rate, out-of-range rate, unseen categories, row counts, freshness of upstream tables | Hard failure or rate above bound | Minutes |
| Input drift | Per-feature distribution distance vs reference | Sustained distance above calibrated threshold on important features | Hours to days |
| Prediction drift | Score distribution, positive-decision rate, class mix | Sustained shift; decision rate outside band | Hours |
| Proxy outcomes | Early signals correlated with the label (clicks, first payment, complaint) | Divergence from expected | Days |
| Labelled performance | Primary metric, calibration and slice metrics when labels mature | Drop beyond tolerance relative to validated baseline | Days to months |
| Business KPI | The outcome the model is meant to improve | Trend break | Weeks |

Investigate from the top: a data-quality break explains most sudden "drift". Only after pipelines are confirmed healthy does drift indicate a changed world.

## 2. Reference windows

- **Training reference**: the training or validation data distribution. Simple, but seasonal patterns trigger false alarms.
- **Rolling reference**: the previous N days of production. Detects sudden change; slow drift is absorbed.
- **Seasonal reference**: the same period last cycle (same weekday, same month). Use for strongly seasonal domains.
Use more than one: a training reference for "are we outside what the model learned?" and a rolling reference for "did something just change?".

## 3. Statistics

### Population Stability Index (PSI)
- Bin the reference into quantile bins (often 10), compute the fraction of reference and current data per bin, and sum `(cur - ref) * ln(cur / ref)` across bins, clipping zeros to a small epsilon.
- Symmetric, scale-free, interpretable per bin (which range moved).
- Conventional cut-offs (under 0.1, 0.1 to 0.25, over 0.25) are industry heuristics; validate them against your own history.
- Sensitive to binning choices and to small samples; require a minimum current-window size (for example several hundred rows) before evaluating.

### Two-sample Kolmogorov-Smirnov
- Statistic D is the maximum distance between empirical CDFs; the p-value tests equality of distributions.
- With large samples, trivially small D values become significant. Alert on D (effect size) with a p-value condition, not on p-value alone.
- Less sensitive to differences in tails than in the centre of the distribution.

### Chi-square test for categorical features
- Build a contingency table of category counts for reference and current windows; test homogeneity.
- Merge categories with small expected counts into "other"; track new categories separately as a data-quality signal.
- As with KS, large samples make tiny shifts significant; also compute a distance such as PSI over categories or total variation distance (half the sum of absolute frequency differences).

### Other distances
- Jensen-Shannon distance: bounded, symmetric, works on binned continuous or categorical data.
- Wasserstein distance: in units of the feature, useful when the magnitude of a shift matters.
- Domain classifier: train a classifier to separate reference and current rows; AUC near 0.5 means indistinguishable. Feature importances of this classifier point to the drifting features and interactions that univariate tests miss.

### Multiple testing
Testing hundreds of features every hour guarantees false alarms. Options: prioritise features by model importance, apply a false discovery rate correction, require persistence across consecutive windows, and aggregate into a weighted drift score.

## 4. Threshold calibration procedure

1. Pick a historical period known to be healthy (labelled performance stable, no incidents).
2. Replay the monitoring computation over that period with the production window size and reference choice.
3. Record the distribution of each statistic per feature; set warning at, for example, the 99th percentile and critical higher, adjusted for business tolerance.
4. Inject synthetic shifts (scale a feature, drop a category, null out a column) into a copy of recent data and confirm the alerts fire.
5. Review thresholds after each incident and seasonally.

## 5. Delayed labels

When ground truth matures slowly (fraud chargebacks, loan default, churn), combine:
- **Leading indicators**: prediction drift, input drift on top features, proxy outcomes.
- **Cohort performance**: evaluate each prediction cohort (for example by week) as its labels mature; plot metric versus cohort with confidence intervals.
- **Partial-label metrics**: precision on cases whose labels are already known can be biased; document the bias direction.
- **Holdout or exploration groups**: a small random fraction not subject to the model's decision provides unbiased labels where feedback loops would otherwise censor outcomes (for example, approved-only repayment data). Requires business and ethics approval.
- **Human audit sampling**: periodic expert review of a random sample of predictions.

## 6. Concept drift diagnosis

Signs that P(Y|X) changed rather than P(X):
- Labelled performance falls while input drift is small.
- Calibration shifts: predicted probabilities systematically above or below observed rates in recent cohorts.
- Residuals change sign or magnitude for specific segments.
Response: confirm label pipeline integrity, then retrain on recent data, consider weighting recent data, and re-examine features whose relationship to the target changed.

## 7. Alert design

| Severity | Condition example | Action |
| --- | --- | --- |
| Page | Service SLO burn; schema break; null rate of a top-5 feature above bound; decision rate outside hard band | On-call responds; fallback if needed |
| Ticket | Sustained moderate drift on important features for 3+ windows; cohort performance below tolerance | Owner investigates within days |
| Log only | Drift on low-importance features; single-window spikes | Reviewed in weekly model health review |

Every alert needs an owner, a runbook link and the dashboard that shows the evidence. Avoid alerts nobody can act on.

## 8. Runbook skeleton for a drift alert

1. Confirm data pipeline health: upstream freshness, row counts, schema, recent deployments to feature code.
2. Localise: which features, which segments, since when; compare to known events (marketing campaign, product launch, holiday).
3. Check prediction drift and decision rate; estimate business impact.
4. Check labelled or proxy performance for affected cohorts.
5. Decide: no action (benign), fix pipeline, adjust threshold temporarily with approval, retrain through gates, or roll back to the previous model or fallback.
6. Record the incident, decision and threshold adjustments.

## 9. Logging requirements for monitoring

Log per prediction: request ID, timestamp, model name and version, feature vector or hash plus key features, score, decision, threshold used, latency. Join labels later by request ID. Apply retention limits and minimise personal data.
