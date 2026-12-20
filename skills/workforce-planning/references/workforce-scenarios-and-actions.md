# Scenarios, risks and actions

How to test workforce plans against uncertainty, register workforce risks, and compare actions to close gaps.

## 1. Scenario design
1. List the 3-6 drivers with the largest effect on demand and supply (volume, productivity, attrition, automation timing, new market entry, regulation).
2. For each driver, set low, base and high values with reasoning.
3. Combine into coherent scenarios rather than all-high or all-low mechanically (for example, "rapid growth" pairs high volume with higher attrition from a tight labour market).
4. Add stress scenarios: loss of a site, a key team leaving, sudden regulatory staffing change, failed automation.
5. Compute gaps per scenario and per period.
6. Define triggers: observable indicators that tell you which scenario is unfolding (for example, monthly volume above 11,000 for two consecutive months).
7. Pre-agree actions for each trigger.

Example scenario table (year-end, one segment):

| Scenario | Demand FTE | Supply FTE | Gap | Pre-agreed action |
|---|---|---|---|---|
| Low | 140 | 133 | 7 | Hire 7; no contingent |
| Base | 160 | 133 | 27 | Hire 20; reskill 5 from adjacent team; 2 contingent |
| High | 185 | 128 (higher attrition) | 57 | Base plus 15 contingent, retention action, second hiring wave |
| Stress: automation delay 6 months | 172 | 133 | 39 | Extend contingent contracts; delay redeployment |

## 2. Workforce risk register
| Risk | Cause | Consequence | Likelihood (1-5) | Impact (1-5) | Score | Treatment | Owner | Indicator |
|---|---|---|---|---|---|---|---|---|
| Key-person dependency in payroll systems | Single specialist | Payroll failure | 3 | 5 | 15 | Cross-train second person; document runbooks | Payroll manager | Number of trained backups |
| Scarce data engineering skills | Market shortage | Delayed products | 4 | 4 | 16 | Graduate pipeline; reskilling; pay review | Engineering director | Time to fill |
| Ageing skilled trades workforce | Retirements without successors | Capability loss | 3 | 4 | 12 | Apprenticeships; knowledge capture | Operations director | Succession coverage |
| High first-year attrition | Poor onboarding or role mismatch | Cost and service quality | 4 | 3 | 12 | Onboarding redesign; realistic job previews | HR business partner | 12-month retention |

Scoring scales are organisation-specific; align with the enterprise risk framework and review on a set cadence.

## 3. Option appraisal
Compare actions for a gap on the same criteria:

| Criterion | Build | Buy | Borrow | Redeploy | Automate |
|---|---|---|---|---|---|
| Time to capability | Slow (months) | Medium (time to fill plus ramp) | Fast | Medium | Slow to medium |
| Unit cost | Training plus lower pay | Market pay plus recruiting cost | Premium rates | Training cost | Investment plus run cost |
| Flexibility | Low | Low | High | Medium | Low once built |
| Knowledge retention | High | Medium | Low | High | Process-embedded |
| People impact | Positive (growth) | Neutral | Neutral | Positive if supported | Needs early planning for affected roles |
| Key risks | Programme fails, people leave after training | Pay compression, cultural fit | Classification, dependency, security | Skill mismatch | Delivery risk, change resistance |

Cost comparison example (annual, one FTE equivalent, illustrative): external hire 70,000 salary + 30% on-costs + 12,000 recruiting = 103,000 in year one; contractor 95 per hour x 1,600 billable hours = 152,000; reskilling an internal employee 65,000 + 30% on-costs + 15,000 training + backfill effect. Choose on total cost, timing and risk, not salary alone.

## 4. Critical roles and succession
- Identify critical roles: high impact and hard to replace.
- For each: incumbent risk (retirement, flight risk where assessed fairly), successors with readiness (ready now, 1-2 years, 3+ years), development actions.
- Succession coverage = critical roles with at least one ready-now successor / critical roles.
- Use evidence-based readiness assessments; avoid informal "tap on the shoulder" choices that reproduce existing demographics; open development programmes where possible.
- Restrict access to named succession data; it is sensitive and can damage trust if mishandled.

## 5. Reductions and restructuring (handle with counsel)
When scenarios point to surplus:
1. Use natural attrition, hiring freezes, contract ends, redeployment and reskilling first where feasible.
2. If reductions are still proposed, route to employment counsel before any communication; consultation duties, selection criteria, notice and severance are jurisdiction-specific.
3. Use objective, job-related selection criteria; check outcomes by group where lawful.
4. Plan communication and support with `organizational-change-management`.

## 6. Monitoring
| Indicator | Frequency | Action trigger example |
|---|---|---|
| Actual vs plan headcount and FTE by segment | Monthly | Variance above 5% for two months |
| Attrition by segment | Monthly (12-month rolling) | Rate 3 points above plan |
| Time to fill for critical roles | Monthly | Above lead-time assumption |
| Demand drivers (volume, projects) | Monthly | Scenario trigger reached |
| Succession coverage | Quarterly | Below target |
| Reskilling cohort progress | Quarterly | Completion or competence behind plan |

Refresh the plan quarterly and on trigger events (acquisition, restructuring, major contract win or loss).
