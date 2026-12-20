# Lifecycle handoffs and governance

Use this reference to write handoff contracts between functions, define decision rights and run definition change control. Times and thresholds are illustrative; set them from customer impact and capacity.

## 1. Handoff contract template

```
handoff:            Marketing qualified lead -> Sales accepted lead
sender / receiver:  Marketing operations / Sales development team lead
entry criteria:     fit score above agreed threshold AND engagement event in last 30 days AND consent recorded
required data:      contact, account (matched), source campaign, fit attributes, engagement history
receiver SLA:       first meaningful contact attempt within 1 business day; accept or reject within 3 business days
reject reasons:     not in target segment | duplicate | no contact data | existing open opportunity | other (comment)
recycle rule:       rejected-for-timing leads return to nurture with reason; duplicates merged
escalation:         unaccepted after 3 business days -> sales manager queue -> weekly RevOps report
measures:           acceptance rate, median time to first contact, rejection mix, conversion to opportunity by cohort
change control:     owner RevOps; changes need marketing and sales leader approval; effective dates announced
```

## 2. Core handoffs and what to measure

| Handoff | Entry criteria example | Key SLA measure | Typical failure |
|---|---|---|---|
| Lead -> sales acceptance | Fit plus intent signal | Time to first contact; acceptance rate | Leads aging unworked |
| Sales development -> account executive | Discovery meeting booked with qualified contact | Meeting held rate | Meetings without decision-maker |
| Opportunity -> solution or technical team | Requirements documented | Time to assign; proof criteria agreed | Unscoped proofs of concept |
| Closed won -> order management | Signed contract and accepted quote | Time to order booked; booking rejections | Missing billing data, re-keying |
| Order -> onboarding or delivery | Order booked, kickoff contact named | Time to kickoff; time to first value | Promises in sales notes not in contract |
| Onboarding -> ongoing success | Onboarding exit criteria met | Adoption milestones | Unowned accounts |
| Success -> renewal | Renewal window opens | Renewal opportunity created on time; forecast at lag | Renewals discovered at expiry |
| Any -> finance for revenue review | Flagged commercial feature | Review completed before booking | Late accounting surprises |

## 3. Closed-won handoff checklist

- Signed document matches the accepted quote (products, quantities, prices, term, start date, entity, currency).
- Billing contact, bill-to and ship-to, tax identifiers where required, payment terms within policy or approved.
- Non-standard commitments (custom features, service levels, delivery dates) captured as structured fields or attachments, not only in notes.
- Revenue-recognition flags resolved or routed.
- Onboarding owner and kickoff date set; customer success sees the same commitments as the contract.
- Commission credit can be computed from the same record without manual interpretation.

## 4. Decision rights (example RACI)

| Decision | RevOps | Sales leadership | Marketing leadership | Customer success leadership | Finance |
|---|---|---|---|---|---|
| Lifecycle stage definitions | R | A (sales stages) | A (marketing stages) | A (post-sale stages) | C |
| Booking and ARR definitions | R | C | I | C | A |
| Handoff SLAs | R | A | A | A | I |
| CRM and integration changes | A/R | C | C | C | C (financial fields) |
| Territory and quota rules | R | A | I | C | C |
| Compensated metrics | C | R | R | R | A (with HR) |

R responsible, A accountable, C consulted, I informed. Adjust to the organisation; the point is that each decision has exactly one accountable role.

## 5. Definition change control

1. Request: proposer states the change, reason, affected metrics, reports, incentives and systems.
2. Impact assessment: RevOps estimates the effect on historical series and on compensated or externally reported metrics.
3. Approval: accountable owner per the decision-rights table; finance approval for any financial definition; HR and legal review if compensation is affected.
4. Implementation: change in a test environment, reconciliation of old vs new on a past period, documentation updated.
5. Communication: effective date, training for managers, annotations on dashboards.
6. Post-change review after one full cycle: did the metric behave as expected, did any team's results move for definitional rather than real reasons?

Do not change definitions mid-period for compensated metrics unless the plan document allows it and approvers sign off.

## 6. Review cadence

| Forum | Frequency | Participants | Inputs | Decisions |
|---|---|---|---|---|
| Handoff health | Weekly | RevOps, team leads | SLA breaches, orphan and rejection reports | Fixes, staffing moves |
| Revenue review | Monthly | Function leaders, finance | Metric tree, reconciliation pack, forecast vs actual | Priorities, corrective actions |
| Definition board | Monthly or as needed | RevOps, finance, function owners | Change requests | Approve, reject, defer |
| Planning | Quarterly and annually | Leadership, finance | Capacity, targets, territories, incentives | Targets and investments |

## 7. Variance attribution without blame

When an outcome misses (for example, new ARR 15 percent below plan), decompose it along the metric tree on shared cohorts:

```
new ARR = opportunities created x win rate x average deal size (lagged by cycle time)
plan:   400 x 0.25 x 50k = 5,000k
actual: 380 x 0.22 x 51k = 4,264k
```
Swap one driver at a time from plan to actual, in a stated order, to attribute the gap:
```
volume effect:     (380 - 400) x 0.25 x 50k = -250k
win-rate effect:   380 x (0.22 - 0.25) x 50k = -570k
deal-size effect:  380 x 0.22 x (51k - 50k)  = +83.6k
total                                        = -736.4k  (= 4,264k - 5,000k after rounding)
```
The order of substitution changes the split of interaction effects; state the order used. The result points to win rate, which leads to inspection of qualification and competitive losses rather than a demand for more leads.
