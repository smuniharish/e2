---
name: quality-process-improvement
description: Improve process quality and performance with data - DMAIC and PDCA, process mapping, statistical process control charts with control-limit calculation and run rules, measurement system analysis and gauge R&R, capability, root-cause tools, lean waste and flow (takt, WIP, Little's law), defect metrics (DPMO, yield), standard work and sustaining controls. Use when a process has defects, delays, variation or waste; when setting up or interpreting control charts; when judging whether a measurement system can be trusted; or when planning, running or reviewing an improvement project in manufacturing, services or software delivery.
---

# Quality and Process Improvement

## Purpose
Reduce defects, variation, delay and waste in a process, and keep the gains. The skill helps an agent define the problem in measurable terms, check that the data can be trusted, separate common-cause from special-cause variation, find and verify root causes, pick proportionate improvements, and install controls so performance does not drift back.

## When to use
- A process has recurring defects, rework, long lead times, high variation or customer complaints.
- Setting up, reviewing or interpreting control charts.
- Deciding whether a gauge, test or inspection method is good enough.
- Planning or reviewing an improvement project (DMAIC, PDCA, kaizen event, A3).
- Designing standard work, visual management or audit routines that sustain improvements.

## Scope and non-goals
- Covers improvement methods, SPC, MSA, capability concepts, lean flow and sustaining controls across manufacturing, services and digital delivery.
- Manufacturing industrialisation, PFMEA and control plans belong to `manufacturing-engineering`; quality management systems and audits to `quality-engineering`.
- Deep statistics (hypothesis tests, regression, designed experiments) belong to `statistical-analysis`; structured causal investigations to `root-cause-analysis`.
- Out of scope: falsifying, deleting or smoothing data to meet targets; approving product release.

## Required inputs and context
- Customer or business requirement (CTQ), current performance and target, with operational definitions.
- Process map or value stream, owners, volumes and cycle times.
- Raw data with time order, subgroup structure and stratification factors (shift, machine, operator, supplier, product).
- Measurement method details and any prior gauge studies.
- Constraints: safety, regulation, cost, staffing and change windows.

## Key concepts
- **DMAIC**: Define (problem, scope, CTQ, charter), Measure (baseline, MSA), Analyse (verified causes), Improve (solutions, pilot), Control (control plan, SPC, handover). PDCA is the shorter cycle for smaller problems.
- **Common vs special cause**: common-cause variation is inherent to the system and needs system change; special causes are assignable events that need local investigation. Reacting to common cause as if special (tampering) increases variation.
- **Control limits vs specification limits**: control limits come from process data (about three standard errors around the centre); specifications come from customers. Never put specification limits on a control chart as control limits.
- **Chart selection**: X-bar and R (subgroups 2 to about 9), X-bar and s (larger subgroups), individuals and moving range (one value at a time), p and np (defective proportion or count), c and u (defect counts per unit or per area).
- **Run rules**: one point beyond 3 sigma; two of three beyond 2 sigma on the same side; four of five beyond 1 sigma on the same side; eight consecutive on one side of the centre line; also trends and cyclic patterns. More rules raise false-alarm rates.
- **MSA**: resolution (typically at least a tenth of the tolerance or process spread), bias, linearity, stability, repeatability (equipment variation) and reproducibility (appraiser variation). Gauge R&R as a share of total variation or tolerance, and number of distinct categories.
- **Capability**: Cp, Cpk, Pp, Ppk only on stable processes with adequate measurement.
- **Lean wastes**: defects, overproduction, waiting, unused talent, transport, inventory, motion and extra processing.
- **Flow**: Little's law, WIP = throughput x lead time; reducing WIP reduces lead time at the same throughput.
- **Defect metrics**: DPU, DPMO, first-pass yield, rolled throughput yield.

## Workflow
1. **Define the problem.** Measurable statement (what, where, when, how much, compared with what), CTQ, scope boundaries, owner, charter and stakeholders.
2. **Map the process.** SIPOC, then detailed process map or value stream with cycle times, waits, rework loops and WIP.
3. **Validate the measurement system.** Operational definitions, gauge R&R or attribute agreement analysis; fix measurement before analysing the process.
4. **Baseline performance.** Plot data in time order (run or control chart), compute defect rates, yield or lead time, and capability if stable.
5. **Stratify and analyse.** Pareto, stratified charts, scatter plots, cause-and-effect diagram, 5 whys, and statistical tests where needed.
6. **Verify causes.** Confirm with data, experiments or switch-on/switch-off evidence; distinguish correlation from causation.
7. **Generate and select solutions.** Prefer error-proofing and process redesign over inspection and retraining; assess cost, risk and side effects.
8. **Pilot.** Small-scale trial with before-and-after comparison using the same measurement system; check for unintended effects.
9. **Implement and standardise.** Standard work, updated procedures, training, visual controls and error-proofing.
10. **Control.** Control plan, control charts with reaction plans, audits, and process owner handover.
11. **Confirm sustained results.** Re-measure after a defined period; compare with baseline; record financial and customer impact honestly.
12. **Share learning.** Close the project with lessons learned and replicate where applicable.

## Decision guidance
| Situation | Guidance |
|---|---|
| Problem size | Quick fix for obvious single causes; PDCA or A3 for contained problems; DMAIC for complex, cross-functional or data-heavy problems |
| Which chart | Continuous with rational subgroups: X-bar and R; single values or slow processes: individuals and moving range; pass/fail: p chart; defect counts: c or u chart |
| Gauge R&R result | Under about 10 % of total variation: acceptable; 10 to 30 %: conditional, depending on use and cost; over 30 %: improve the measurement system first; aim for at least 5 distinct categories |
| Out-of-control signal | Investigate and fix special cause; do not recalculate limits to absorb it |
| Recalculate limits | Only after a deliberate, verified process change, with enough new data |
| Solution choice | Eliminate, then error-proof, then simplify and standardise; inspection and training as interim or supplementary controls |

- A target is not a control limit, and a specification is not a control limit.
- Improvement claims need the same measurement method before and after and enough time to rule out natural variation.
- Beware of local optimisation that moves waste downstream.

## Core practices
- **Must:** Run work as a managed process: plan it, do it, check it against objectives, and act on the results to improve.
- **Should:** Define, measure, analyse, improve and control: confirm the measurement system and baseline before changing the process, and verify gains statistically.
- **Should:** Map the work to a shared process taxonomy so ownership, hand-offs and performance measures are explicit.
- **Should:** Compute control limits from the process's own data, separate common from special causes before acting, and validate the measurement system before judging capability.

## Implementation patterns
- X-bar chart limits: centre x-double-bar, limits x-double-bar +/- A2 x R-bar; R chart limits D3 x R-bar and D4 x R-bar.
- Individuals chart: centre x-bar, limits x-bar +/- 2.66 x MR-bar; MR chart upper limit 3.267 x MR-bar.
- p chart: p-bar +/- 3 sqrt(p-bar (1 - p-bar) / n), floor at 0.
- c chart: c-bar +/- 3 sqrt(c-bar), floor at 0.
- DPMO = defects / (units x opportunities) x 1 000 000.

Individuals chart helper (standard Python):
```python
def imr_limits(xs):
    mrs = [abs(b - a) for a, b in zip(xs, xs[1:])]
    xbar = sum(xs) / len(xs)
    mrbar = sum(mrs) / len(mrs)
    return {"centre": xbar, "ucl": xbar + 2.66 * mrbar,
            "lcl": xbar - 2.66 * mrbar, "mr_ucl": 3.267 * mrbar}
```

## Verification and acceptance
- Problem statement and CTQ are measurable, with operational definitions.
- Measurement system results support the decisions made with the data.
- Baseline and post-change data are plotted in time order with control limits computed from data.
- Root causes are verified with evidence, not only brainstormed.
- Solution pilots show improvement beyond natural variation, with side effects checked.
- Control plan, standard work, reaction plans and owner exist; sustained results confirmed after the agreed period.
- Reported benefits are traceable to data and agreed with finance or the process owner.

## Common failure modes
- **Specification limits drawn as control limits** -> wrong signals -> compute limits from data.
- **Tampering** -> adjusting on every point increases variation -> act only on signals.
- **Unvalidated measurement** -> chasing gauge noise -> MSA first.
- **Jumping to solutions** -> symptoms return -> verify causes before solutions.
- **Recalculating limits after every excursion** -> special causes absorbed into "normal" -> freeze limits until a verified change.
- **Too many run rules** -> false alarms and fatigue -> choose rules deliberately and document them.
- **No control phase** -> gains decay -> standard work, audits and ownership.
- **Vanity metrics** -> claims without customer impact -> tie metrics to CTQ and business outcomes.

## Troubleshooting
- Many points near limits or sudden instability: check subgrouping (mixing streams inflates or deflates limits), measurement changes and data entry.
- Limits too tight, frequent alarms on individuals data: check autocorrelation and whether a time-series model or longer sampling interval is needed.
- p chart limits vary: subgroup sizes differ; compute limits per subgroup or use a standardised chart.
- No improvement after the change: confirm the change was implemented as designed and that the cause was verified.
- Pilot makes results worse or causes side effects: stop the pilot, restore the previous standard work, settings and controls, and contain any affected output. Record the result as evidence against the hypothesised cause. Changes to production processes, and restarting the pilot, need approval from the process owner.

## Escalation and limitations
- Product safety, regulatory reporting, patient or public safety issues go to accountable quality and safety owners immediately.
- Escalate suspected data manipulation, uncontained non-conforming product and changes needing formal approval.
- This skill cannot certify a quality system, approve product release or validate regulated processes.

## Expected output
Project charter; process map or value stream; MSA results; baseline charts and capability; Pareto and cause analysis with verification; solution selection and pilot results; control plan, standard work and reaction plans; benefits and sustainment review.

## Related skills
- `manufacturing-engineering` - PFMEA, control plans and capability for production.
- `quality-engineering` - quality management systems and audits.
- `statistical-analysis` - hypothesis tests, regression and designed experiments.
- `root-cause-analysis` - structured causal investigations.
- `business-operations` - operational processes and ownership.
- `data-analytics` - data preparation and dashboards.

## Reference files
- [SPC, MSA and DMAIC worked examples](references/spc-msa-dmaic.md) - control-limit calculations for X-bar and R, individuals, p and c charts, constants table, gauge R&R arithmetic, DPMO and yield, Little's law, DMAIC tollgate questions and lean waste prompts.

## Agent conduct and safety
- Never fabricate, delete or adjust data to make a process look stable or capable.
- Do not change production controls, inspection plans or safety limits without authorization and qualified review.
- State assumptions, operational definitions, sample sizes, subgrouping and data limitations.
- Distinguish correlation, verified cause, pilot evidence and sustained results.
- Escalate safety, regulatory and non-conformance issues to accountable owners.

## Completion checklist
- [ ] Problem, CTQ and baseline are measurable and defined.
- [ ] Measurement system is validated for the decisions being made.
- [ ] Charts use limits computed from data and appropriate chart types.
- [ ] Root causes are verified before solutions are chosen.
- [ ] Pilot results exceed natural variation and side effects were checked.
- [ ] Controls, owner and sustainment check are in place.
