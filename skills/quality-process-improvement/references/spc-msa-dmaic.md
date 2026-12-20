# SPC, MSA and DMAIC Worked Examples

Numbers were recomputed with a script. Data are illustrative; constants are the standard tabulated values for normally distributed data.

## 1. Control chart constants (selected)

| n | A2 | D3 | D4 | d2 |
|---|---|---|---|---|
| 2 | 1.880 | 0 | 3.267 | 1.128 |
| 3 | 1.023 | 0 | 2.574 | 1.693 |
| 4 | 0.729 | 0 | 2.282 | 2.059 |
| 5 | 0.577 | 0 | 2.114 | 2.326 |
| 6 | 0.483 | 0 | 2.004 | 2.534 |

Small differences in the third decimal between published tables (for example 2.114 vs 2.115 for D4 at n = 5) come from rounding and do not matter in practice.

## 2. X-bar and R chart

Twenty-five subgroups of five consecutive parts; grand mean 25.02 mm, average range R-bar 0.30 mm.
- X-bar chart: UCL = 25.02 + 0.577 x 0.30 = 25.193; LCL = 25.02 - 0.173 = 24.847; centre 25.02.
- R chart: UCL = 2.114 x 0.30 = 0.634; LCL = 0 (D3 is 0 for n under 7).
- Within-subgroup sigma estimate: R-bar / d2 = 0.30 / 2.326 = 0.129 mm.

Procedure:
1. Check the R chart first; if ranges are out of control, the X-bar limits are not reliable.
2. Investigate points outside limits and run-rule violations; remove a subgroup from the limit calculation only when the special cause is found and removed.
3. Freeze the limits and use them for ongoing monitoring; recalculate only after a verified process change.

Rational subgrouping: units within a subgroup should be made under essentially the same conditions (consecutive parts), so that between-subgroup differences reveal shifts. Mixing machines or cavities within a subgroup inflates R-bar and hides shifts.

## 3. Individuals and moving range chart

Daily cycle-time averages; mean 12.5, average moving range MR-bar 0.42.
- Individuals: UCL = 12.5 + 2.66 x 0.42 = 13.617; LCL = 12.5 - 1.117 = 11.383.
- Moving range: UCL = 3.267 x 0.42 = 1.372; LCL 0.
- 2.66 = 3 / d2 with d2 = 1.128 for moving ranges of two.

Watch-outs: individuals charts are sensitive to non-normality and autocorrelation; check with a histogram and a lag plot.

## 4. Attribute charts

p chart (fraction defective), constant subgroup size n = 200, p-bar = 0.04:
- sigma_p = sqrt(0.04 x 0.96 / 200) = 0.01386.
- UCL = 0.04 + 3 x 0.01386 = 0.0816; LCL = 0.04 - 0.0416 = -0.0016, set to 0.
- With variable n, compute limits per subgroup.

c chart (defects per unit of constant size), c-bar = 4:
- UCL = 4 + 3 x 2 = 10; LCL = 4 - 6 = -2, set to 0.
- A lower limit of zero means the chart cannot signal improvement by a single point; use run rules (for example eight in a row below centre).

## 5. Gauge repeatability and reproducibility

Variance components from a crossed study (10 parts, 3 appraisers, 3 trials) estimated by analysis of variance:
- Repeatability sigma 0.010; reproducibility sigma 0.006.
- sigma_GRR = sqrt(0.010^2 + 0.006^2) = 0.01166.
- Part-to-part sigma 0.040; total sigma = sqrt(0.01166^2 + 0.040^2) = 0.04167.
- %GRR of total variation = 0.01166 / 0.04167 = 28.0 % - conditionally acceptable at best.
- Precision-to-tolerance ratio with tolerance 0.30: 6 x 0.01166 / 0.30 = 23.3 %.
- Number of distinct categories = 1.41 x 0.040 / 0.01166 = 4.8, rounded down to 4; below the usual minimum of 5.

Conclusions: the gauge may be acceptable for pass/fail sorting with guard bands but is marginal for SPC and capability. Repeatability dominates, so look at the instrument, fixturing and part location before appraiser training.

Note: variance components, not standard deviations, add. Do not sum percentages of total variation; they will not total 100 %.

Attribute measurement (pass/fail inspection): use attribute agreement analysis - within-appraiser, between-appraiser and appraiser-versus-standard agreement, with kappa statistics - and include borderline parts.

## 6. Defect metrics

- 5000 units, 12 defect opportunities per unit, 380 defects observed.
- DPU = 380 / 5000 = 0.076. DPMO = 380 / 60 000 x 1 000 000 = 6333.
- Expressed as a short-term sigma level with the conventional 1.5 sigma shift: about 4.0. The shift convention is an assumption; report DPMO and yield as primary metrics.
- Define opportunities consistently; inflating opportunities makes DPMO look better without any change.

Rolled throughput yield example: steps with first-pass yields 98 %, 95 %, 99 %, 97 % give 89.4 %.

## 7. Flow and Little's law

- A team completes 40 items per day on average; average lead time 3.5 days. Average WIP = 40 x 3.5 = 140 items.
- To halve lead time at the same throughput, halve WIP to 70 (limit work in process, reduce batch sizes).
- Little's law holds for long-run averages in a stable system; it does not predict individual item times.

## 8. DMAIC tollgate questions

Define:
- Is the problem stated with a baseline, a target, a scope and a customer impact?
- Are the sponsor, process owner and team named?

Measure:
- Are operational definitions written and the measurement system validated?
- Is baseline data in time order and stratifiable?

Analyse:
- Which causes are verified with data, and how?
- What was ruled out?

Improve:
- Why were these solutions chosen over alternatives?
- Did a pilot show improvement beyond natural variation, with side effects checked?

Control:
- Who owns the process?
- What chart, reaction plan, standard work and audit sustain the gain?
- When will results be rechecked?

## 9. Lean waste prompts

| Waste | Prompt questions |
|---|---|
| Defects | Where is rework or correction happening? |
| Overproduction | Are we making or doing work before it is needed? |
| Waiting | Where do items or people wait for approvals, machines or information? |
| Unused talent | Are people's ideas and skills being used? |
| Transport | How far do materials or information move between steps? |
| Inventory | Where does WIP or stock accumulate? |
| Motion | Do people search, reach or walk unnecessarily? |
| Extra processing | Which steps add no value the customer would pay for? |

Freshness: thresholds for gauge studies and capability are conventions set by customer and industry manuals, which are revised; confirm the version your customer requires; last reviewed 2026-12.
