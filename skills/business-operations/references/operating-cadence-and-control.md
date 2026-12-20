# Operating cadence and control

How to run a process once it is designed: measures, review rhythm, roles, standard work and response to signals.

## 1. KPI tree
Start from the outcome the customer and the business care about and decompose into drivers that a team can influence daily.

```
Outcome: on-time completion within service level (percent)
  Driver: lead time (days)                <- WIP, throughput
    Driver: WIP per step (items)          <- WIP limits, intake rules
    Driver: throughput per day (items)    <- staffed capacity, effort per item
  Driver: first pass yield (percent)      <- input completeness, decision rules, training
Outcome: cost per item (currency)
  Driver: effort minutes per item         <- process design, automation
  Driver: rework rate (percent)           <- FPY
Outcome: customer complaints per 1,000 items
  Driver: errors reaching customer        <- control effectiveness
```
Rules: every KPI has an owner, a definition, a data source, a frequency, a target and a response rule; no more than five to seven KPIs per review level; balance speed, quality, cost and people measures so that one is not improved at the expense of another.

## 2. Tiered operating cadence
| Tier | Who | Frequency and length | Inputs | Outputs |
|---|---|---|---|---|
| Tier 1 team huddle | Team and team lead | Daily, 10-15 minutes, standing at the visual board | Yesterday's throughput, WIP, blockers, safety or quality issues | Today's priorities, blockers assigned, escalations to tier 2 |
| Tier 2 process review | Process owner and team leads | Weekly, 30-45 minutes | KPI trends and control charts, escalated blockers, improvement actions | Decisions on resourcing within authority, actions, escalations |
| Tier 3 operations review | Function head and process owners | Monthly, 60-90 minutes | KPI tree results, capacity forecast, risk and audit findings, improvement portfolio | Priorities, investments within delegated authority, corrective actions |
| Tier 4 business review | Executive team | Quarterly | Outcome trends, strategic initiatives, capacity and cost | Strategy and budget adjustments |

Escalation rule: an issue moves up a tier when it cannot be resolved within the tier's authority or within an agreed time (for example two working days). Record each escalation and its closure.

## 3. RACI rules
- Exactly one Accountable per activity or decision; that person can say yes or no and answers for the result.
- At least one Responsible; Accountable and Responsible may be the same person for small activities.
- Keep Consulted (two-way) and Informed (one-way) lists short; long C lists slow decisions.
- Check the matrix by row (does every activity have one A?) and by column (does any role hold too many A or R entries to be realistic?).
- Segregation of duties: the person who initiates a payment, access change or record correction must not be the one who approves it.

## 4. Standard operating procedure template
- Title, process owner, version, effective date, review date.
- Purpose and scope (which variants, which locations).
- Trigger and inputs with quality criteria (definition of ready).
- Steps: numbered, verb-first, one action per step, with the system screen or tool and expected result.
- Decision rules written as conditions and outcomes; link to policy for thresholds.
- Controls embedded in the procedure (checks, approvals, records kept) and evidence location.
- Exceptions and escalation path.
- Outputs with acceptance criteria (definition of done).
- Records retained and retention period per policy.
- Change history.

Keep SOPs at task level and the swimlane model at process level; when they disagree, the process owner resolves and both are updated.

## 5. Control charts
Choose the chart by the data type:

| Data | Chart | Centre line and limits |
|---|---|---|
| One measurement per period (lead time per day, cost per week) | Individuals and moving range | mean +/- 2.66 x average moving range |
| Proportion defective with sample size n | p-chart | p-bar +/- 3 x sqrt(p-bar (1 - p-bar) / n) |
| Count of defects per unit of constant size | c-chart | c-bar +/- 3 x sqrt(c-bar) |

The constant 2.66 equals 3 divided by 1.128, the bias-correction constant for moving ranges of two consecutive points.

Worked individuals chart: daily median lead time in hours for ten baseline days: 42, 38, 45, 40, 44, 39, 41, 47, 43, 40. Mean 41.9; average moving range 4.44; upper limit 53.7; lower limit 30.1. Day 11 at 58 hours is above the upper limit: investigate that day's special cause (for example a system outage or a batch of complex cases). Day 12 at 41 is common-cause noise: no action.

Worked p-chart: baseline defect proportion 5 percent with 200 items checked per day gives limits 0.4 percent to 9.6 percent. A day at 8 percent is within limits and is not a signal on its own.

Signal rules commonly used in addition to points beyond limits: a run of eight or more consecutive points on one side of the centre line, or six points steadily increasing or decreasing. Agree the rule set in the control plan before use; more rules mean more false alarms.

Recalculate limits only after a deliberate process change has been confirmed, never to make an out-of-control point disappear.

## 6. Control plan
| Measure | Owner | Chart and limits | Frequency | Signal rule | Response | Record |
|---|---|---|---|---|---|---|
| Daily lead time | Team lead | Individuals chart, limits from baseline | Daily | Beyond limits or eight on one side | Investigate cause within one working day; contain; log | Control log |
| Verify FPY | Process owner | p-chart | Daily | Beyond limits | Review rejected items; check input quality at intake | Corrective-action record |

## 7. Corrective action record
1. Nonconformity: what happened, when, where, how detected, scale.
2. Containment: immediate actions to protect customers and stop spread.
3. Root cause: method used and evidence that confirms the cause.
4. Corrective action: change to process, standard, training or system; owner; due date.
5. Effectiveness check: measure and period used to confirm the problem does not recur.
6. Closure: approved by process owner; documentation and SOPs updated.
