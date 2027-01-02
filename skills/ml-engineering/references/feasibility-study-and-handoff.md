# Feasibility study and handoff

Load this reference when deciding whether a machine learning or data science approach is worth building before committing to a product: framing the problem, running a minimum viable experiment, recording verdicts and handing the result to product requirements. Evaluation design after the decision to build is in [ml-lifecycle-evaluation-design.md](ml-lifecycle-evaluation-design.md); baselines and metrics in `classical-machine-learning`; metric definitions in `data-analytics`.

## 1. When a feasibility study is needed

Run one when any of these is uncertain: whether the data can support the prediction, whether a simple rule already solves it, whether the achievable accuracy is enough for the decision, or whether the cost and risk of a model are justified. Skip it only when a comparable model already runs on the same data and decision.

## 2. Study structure

Keep a single study record with stable, study-local identifiers (for example F-1 for framings, H-1 for hypotheses, E-1 for experiments) so later documents can cite them.

| Section | Content |
| --- | --- |
| Decision and user | The decision the model would support, who makes it, current process and cost of errors |
| Data inventory | Datasets, grain, time range, label source and quality, access approval (see `data-engineering` access preflight) |
| Candidate framings | Section 3 |
| Hypotheses and success criteria | Each hypothesis with a measurable threshold set before the experiment |
| Experiments | Section 4 |
| Results and verdicts | Section 5 |
| Recommendation | Section 6 |
| Superseded items | Framings, hypotheses or experiments that were replaced, kept with the reason instead of deleted |

## 3. Problem framing before experiment selection

List the candidate framings first, without ranking them, and keep them separate from choosing experiments. For example, reducing missed deliveries could be framed as: classify orders at risk; predict delivery time and flag long predictions; rank routes for manual review; or detect anomalies in carrier scans. For each framing record the label it needs, whether that label exists, the decision it supports, and known risks (leakage, feedback loops, fairness).

Only after the list is complete, choose which framings to test and why. Separating the two steps prevents the first idea from becoming the only one considered.

## 4. Minimum viable experiment

Design the smallest experiment that can invalidate the main hypothesis:

1. **Baseline:** a rule, heuristic or simple model using existing data, and the current process performance.
2. **Split:** reflect deployment (time-based split when predicting the future); check for leakage before training.
3. **Simple model:** the simplest credible model for the framing.
4. **Evaluation:** the pre-registered metric and threshold, with an uncertainty estimate and key slices.
5. **Cost check:** rough cost to build, run and maintain, and the value of the improvement over baseline.

Stop early if the data cannot provide the label, the baseline already meets the need, or leakage explains the result.

## 5. Verdicts and conformance are separate

For each hypothesis, record a verdict:

| Verdict | Meaning |
| --- | --- |
| Validated | Met the pre-set threshold with adequate evidence |
| Invalidated | Clearly failed the threshold |
| Mixed | Met it for some slices or conditions, not others; name them |
| Inconclusive | Evidence too weak or uncertain to decide; state what would decide it |
| Not evaluable | Could not be tested (no label, no access, broken data); state the blocker |

Separately, record **execution conformance**: whether the experiment ran as designed (data, split, metric and threshold unchanged). A validated verdict from an experiment that changed its threshold after seeing results is not a validated verdict; record the deviation and downgrade to inconclusive unless rerun.

## 6. Recommendation exits

End with one explicit recommendation and its conditions:

- **Build:** proceed to product requirements with the validated framing.
- **Build a non-ML solution:** the baseline or rule is sufficient.
- **Investigate further:** name the next experiment, its cost and the decision it will settle.
- **Stop:** the approach is not feasible or not worth it; record why so it is not re-proposed without new evidence.

## 7. Reproducibility record

Every experiment records four elements so someone else can rerun it:

1. **Data:** dataset names, versions or snapshot ids, filters and time range.
2. **Parameters:** model settings, random seeds, thresholds and feature lists.
3. **Code:** repository and commit of the exact code run.
4. **Environment:** language and library versions, hardware where relevant, container image or lock file.

## 8. Handoff to product requirements

The handoff note cites study identifiers rather than restating results, and includes: the chosen framing and decision supported; validated hypotheses with evidence links; the baseline to beat; acceptance thresholds for the production model; known risks, slices where performance is weak, and mitigations; data dependencies and access approvals; open questions with owners. Product requirements that depend on inconclusive or not-evaluable hypotheses must say so.

## 9. Failure modes

- Jumping to a model before confirming the label exists and is trustworthy.
- Ranking framings by enthusiasm and never testing simpler alternatives.
- Thresholds set after seeing results.
- Success claimed on a random split when the use case predicts the future.
- Deleting failed framings, so they are proposed again next year.
- Handoffs that lose the caveats, turning "mixed" into "validated".
