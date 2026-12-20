# Model promotion, rollout and rollback

Procedures and templates for moving a model version from candidate to production and back.

Freshness: registry features and API names vary by tool and version; verified against MLflow 3.18 (aliases, `name=` in `log_model`, stages deprecated since 2.9); last reviewed 2026-12.

## 1. Promotion gates

A candidate is promoted only when every gate passes. Gates run automatically in the training pipeline and fail closed.

| Gate | Check | Typical criterion |
| --- | --- | --- |
| Data validation | Schema, ranges, null rates, label rate of the training snapshot | Within bounds defined in the data contract |
| Lineage complete | Dataset ID, commit SHA, environment, parameters, seed recorded | All fields present |
| Offline quality | Primary metric on the evaluation set vs champion on the same set | Not worse beyond tolerance; better by agreed margin if the change is purely a retrain for quality |
| Slice quality | Metric per protected or critical slice | No slice degrades more than tolerance; floors respected |
| Calibration | Reliability curve and Brier or ECE | Within tolerance of champion when probabilities are consumed |
| Robustness | Performance on stress sets (missing features, rare categories, recent period) | No catastrophic failure |
| Operational | Model size, p95 latency in a load test, memory | Within serving budget |
| Compatibility | Input/output signature matches serving contract | Exact match or versioned API change |
| Security | Artefact from trusted pipeline; dependencies scanned | No critical findings |
| Documentation | Model card updated and reviewed | Approved by owner; risk reviewer for high-risk tiers |

## 2. Rollout stages

1. **Offline replay**: score a recent logged window with champion and challenger; compare decisions, distributions and slice metrics.
2. **Shadow**: challenger scores live traffic in parallel; outputs logged, not acted on. Compare: agreement rate of thresholded decisions with the champion, PSI between the two score distributions, challenger latency p95 and error rate, and a human-reviewed sample of disagreements before canary.
3. **Canary**: challenger serves 1%, then 5%, 25%, 50%, 100% with hold periods long enough to observe guardrail metrics. Automatic rollback when guardrails breach.
4. **A/B test (optional)**: fixed split with pre-registered primary metric, minimum detectable effect, sample size and duration when causal business impact must be measured.
5. **Full rollout**: alias moved; previous version kept deployable for a defined retention period.

For batch models: write challenger predictions to a parallel table, compare, then switch the consumer view or table pointer; keep the previous prediction table for rollback.

## 3. Guardrail metrics during canary

- Service: error rate, latency p95, timeouts.
- Model: score distribution PSI vs champion, decision rate, fallback rate.
- Business: short-horizon KPIs that respond within the hold period (conversion, approval rate, manual-review queue size).
Define the rollback condition numerically before starting, for example "decision rate differs from champion by more than 2 percentage points for 30 minutes" or "p95 latency above budget for 10 minutes".

## 4. Alias-based registry workflow

```
train pipeline -> register version N (immutable)
              -> set alias "challenger" -> N
gates pass    -> shadow/canary uses "challenger"
approve       -> set alias "champion" -> N ; record approver, timestamp, evidence link
rollback      -> set alias "champion" -> N-1 ; record reason
```
Serving resolves `models:/<name>@champion` at startup or on a controlled reload signal. Pin the resolved version number in logs so every prediction is attributable. Restrict alias changes for production names to the deployment identity and approvers.

## 5. Rollback runbook

1. Trigger: guardrail breach, incident, or owner decision.
2. Re-point the production alias (or traffic split) to the last known good version; for batch, restore the previous prediction table pointer.
3. Confirm the serving fleet loaded the previous version (version in logs and health endpoint).
4. Verify guardrail metrics recover.
5. Freeze further promotions of the failed version; tag it with the incident ID.
6. Root-cause analysis; add a regression check to the gates that would have caught it.
Target: time to rollback measured in minutes for online models; rehearse at least each quarter or on platform changes.

## 6. Model card template

```
# Model card: <name> v<version>
Owner / accountable person:
Risk tier and review cadence:
Intended use and decision supported:
Out-of-scope uses:
Users and affected people:
Training data: sources, date range, snapshot ID, known gaps and biases, personal data handling
Features: list or reference; sensitive attributes used or excluded and why
Label definition and delay:
Evaluation: dataset and period, primary and secondary metrics with intervals, baselines, champion comparison
Slice results: table by agreed segments
Calibration and decision threshold: method, threshold, rationale and cost assumptions
Limitations and failure modes:
Monitoring: signals, thresholds, owners, runbook links
Retraining policy:
Ethical and legal considerations; approvals:
Change log:
```

## 7. Reproducibility record

| Element | How to pin |
| --- | --- |
| Code | Commit SHA; tag release |
| Environment | Lock file with hashes or container image digest |
| Data | Immutable snapshot ID, table version, or content hash of files |
| Features | Feature definition version; point-in-time retrieval timestamp |
| Randomness | Seeds for splitters, estimators and frameworks; note nondeterministic GPU kernels |
| Hardware | Accelerator type when results depend on it |
| Parameters | Full configuration file logged as an artefact |

Reproduction test: on a schedule, re-run a past training run from its record and compare metrics within tolerance; investigate any mismatch.

## 8. Decommissioning

- Remove aliases and serving deployments; keep registry versions per retention policy.
- Archive the model card with the decommission reason and date.
- Delete or archive prediction logs and training snapshots according to retention and privacy rules.
- Update the model inventory and inform downstream consumers.
