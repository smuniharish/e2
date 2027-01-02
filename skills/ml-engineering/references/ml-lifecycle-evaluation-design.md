# ML lifecycle and evaluation design

A stage-by-stage view of an ML system with the artefact each stage produces and the gate it must pass, followed by an evaluation design template to complete before any modelling starts.

## 1. Lifecycle stages, artefacts and gates

| Stage | Key questions | Artefact | Gate to proceed | Specialist skill |
| --- | --- | --- | --- | --- |
| 1. Problem framing | What decision? Who acts? What does each error cost? When is the prediction made? | Framing note with cost matrix | Decision owner agrees; ML is justified vs simpler options | `ai-solution-selection` |
| 2. Data acquisition | Which sources? Rights to use? Label process and delay? | Data inventory and data contract | Access approved; privacy review done for personal data | `data-quality-engineering`, `privacy-engineering` |
| 3. Data validation | Schema, ranges, nulls, duplicates, label quality, point-in-time correctness | Validation report and automated checks | Checks pass; known issues documented | `data-quality-engineering` |
| 4. Evaluation design | Split, metrics, slices, baselines, thresholds for acceptance | Evaluation design document (template below) | Reviewed before training starts | this skill, `classical-machine-learning` |
| 5. Baselines | What does a trivial or current process achieve? | Baseline results | Recorded on the same splits | `classical-machine-learning` |
| 6. Feature engineering | Which signals are available at prediction time, computed identically in serving? | Feature definitions with owners | Point-in-time audit passed | `classical-machine-learning`, `data-engineering` |
| 7. Modelling and tuning | Which model families? How to tune without leaking? | Tracked experiments | Beats baselines; nested or period-based estimate recorded | `classical-machine-learning`, `deep-learning-engineering` |
| 8. Evaluation | Generalisation, calibration, slices, robustness, thresholds | Evaluation report | Acceptance criteria met on locked test set | `classical-machine-learning`, `llm-evaluation` |
| 9. Packaging | Is the preprocessing bundled with the model? Is the schema explicit? | Registered model version with lineage | Promotion gates pass | `mlops` |
| 10. Deployment | Batch or online? Rollout plan? Fallback? | Deployment plan, shadow/canary results | Pass criteria met; rollback rehearsed | `mlops`, `model-serving-inference` |
| 11. Monitoring | Health, data quality, drift, delayed-label performance, KPI | Dashboards, alerts, runbooks | Alerts tested with injected faults | `mlops`, `observability-engineering` |
| 12. Maintenance | When to retrain? Who reviews? When to retire? | Retraining policy, model card, inventory entry | Periodic review completed | `mlops`, `governance-risk-compliance` |

## 2. Evaluation design template

Complete and review this before training. Changing it after seeing test results must be recorded with justification.

```
Decision supported:
Decision owner:
Prediction moment (what is known when the prediction is requested):
Unit of prediction:
Label definition (exact query or rule) and label delay:
Population in scope / out of scope:

Error cost matrix:
                predicted positive   predicted negative
actual positive   gain/cost TP         cost FN
actual negative   cost FP              gain/cost TN
Operational capacity (e.g. reviewers can handle K cases/day):

Split strategy:
  - Type: random / stratified / group (key: ...) / temporal (cut-off dates, gap = label horizon)
  - Training period / validation period / test period:
  - Test set locked by: (who, where)

Metrics:
  - Primary (model selection):
  - Decision metric at threshold/capacity:
  - Secondary:
  - Calibration requirement (if probabilities consumed):
  - Slices (pre-declared) and floors:

Baselines:
  - Dummy:
  - Current process / heuristic:

Acceptance criteria (all must hold on the test set):
  - Primary metric >= ... with 95% CI lower bound >= baseline + margin
  - No slice below floor ...
  - p95 latency <= ... ms; model size <= ...
  - Leakage checklist complete

Online validation plan:
  - Shadow/canary/A-B, guardrails, rollback conditions
```

## 3. Choosing the split from deployment reality

Ask: at deployment, will the model score (a) future time periods, (b) new entities, (c) both, or (d) a random sample from the same distribution?

| Deployment reality | Split |
| --- | --- |
| (a) future periods, same entities | Temporal split with gap >= label horizon; forward-chaining CV |
| (b) new entities, same period | Group split by entity |
| (c) future periods and new entities | Temporal split, then evaluate separately on entities unseen in training |
| (d) same distribution, independent rows | Stratified random split |

Also mirror the data pipeline: if production features come from a nightly snapshot, build evaluation features from historical nightly snapshots, not from today's corrected tables.

## 4. Metric selection quick guide

| Consumption of the output | Selection metric | Decision metric |
| --- | --- | --- |
| Probability feeds pricing or risk | Log loss or Brier | Calibration error; expected cost |
| Top-K list for human review | Average precision | Precision at K, recall at K |
| Binary action with asymmetric costs | Average precision or log loss | Net value at tuned threshold |
| Ranking for users | NDCG or MRR (see `information-retrieval`) | Online engagement guardrails |
| Point forecast | MAE or RMSE matching the target functional | Cost-weighted error by segment |
| Interval forecast | Pinball loss | Coverage of prediction intervals |
| Generative output | Task rubric and groundedness (see `llm-evaluation`) | Severe-error rate |

## 5. Acceptance criteria examples

- "Average precision on the last 8 weeks (test) is at least 0.42, with bootstrap 95% CI lower bound above the current rules engine's 0.31."
- "At the threshold chosen on validation, the review queue stays under 400 cases/day while recall of confirmed fraud is at least 70%."
- "For each region slice with at least 500 positives, recall is within 5 percentage points of overall."
- "Calibration: in each populated decile, observed rate within 3 percentage points of mean predicted probability."
- "p95 online latency under 40 ms at 300 requests/second on the target instance type."

## 6. Robustness and stress evaluation

- Recent-period slice: performance on the most recent weeks, to catch decay already present.
- Missing-feature stress: set each upstream source to missing in turn; the model should degrade gracefully, not fail.
- Rare-category stress: unseen categorical values handled without errors.
- Adversarial or gaming cases where users can manipulate inputs (fraud, spam): evaluate on known evasion patterns and avoid easily manipulated features.
- Counterfactual sanity checks: changing a non-causal attribute (e.g. a name) should not change the prediction where policy requires invariance.

## 7. Human oversight design

- Define which predictions are automated, which are advisory and which require human approval, based on error cost and confidence.
- Provide reviewers with the top contributing features and the model's uncertainty, and record their overrides; overrides are valuable labels and a monitoring signal.
- Monitor automation bias: if reviewers accept nearly all suggestions, sample-audit their decisions.

## 8. Lifecycle anti-patterns

- Modelling before the label definition and prediction moment are fixed.
- Evaluation design written after results are known.
- Feature code copied between notebook and service.
- One-off manual deployment without registry entry.
- Monitoring only service uptime, not model behavior.
- Retraining on a schedule with automatic promotion and no gates.

## 9. Evaluation harness integrity

A broken harness can report gains that do not exist. Before trusting any comparison:

- **Null and positive controls.** **Should:** Score a null model (constant prediction, shuffled labels or random ranking) and a positive control (a known-good model, or the labels themselves where meaningful) on every harness change. The null must land near chance and the positive control near its known score; if either does not, the harness is wrong, not the model.
- **Reproduce before improving.** **Should:** Reproduce the published or previously recorded baseline on your harness, data snapshot and seeds before claiming an improvement over it; report the reproduced figure next to the original and explain any gap. Without this, a "gain" may only be a difference in preprocessing, splits or metric code.
- **Prove each new check can fail.** When adding a leakage test, data validation rule or metric assertion, run it once on deliberately broken input (duplicated rows across splits, a target-derived feature, a shifted timestamp) and confirm it fails; keep that case as a test.
- **Log held-out access.** Record every read of the locked test or held-out set (who, when, which model, which code commit). More than one scored read per model selection round is a finding to explain, because repeated looks turn the test set into a validation set.
- **Leakage taxonomy check.** Go through the common leakage types before reporting: no separation between training and test data, preprocessing fitted on all data, duplicates across splits, features unavailable at prediction time, temporal leakage, and non-independence between training and test units (same patient, user or site). Record the answer for each in the evaluation report.
- **Report for reproduction.** Record data snapshot, code commit, environment, seeds, number of runs and the spread across runs, and hyperparameter search ranges, so another person can obtain similar results.
