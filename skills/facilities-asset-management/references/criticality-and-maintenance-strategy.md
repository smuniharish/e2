# Criticality and maintenance strategy

Implementation detail for the `facilities-asset-management` skill.

## 1. Criticality scales

Score consequence and likelihood on documented 1 to 5 scales; take the highest consequence across categories.

| Score | Safety | Environment | Service | Cost (repair plus losses) |
|---|---|---|---|---|
| 1 | No injury | No release | No effect | Very low |
| 2 | First aid | Minor contained | Minor delay, redundancy available | Low |
| 3 | Medical treatment | Reportable minor | Partial loss of service | Moderate |
| 4 | Lost-time or serious injury | Significant release | Major loss of a key service | High |
| 5 | Fatality or multiple serious | Major harm | Total loss of critical service | Very high |

| Likelihood score | Meaning (failures in the operating context) |
|---|---|
| 1 | Not expected over asset life |
| 2 | Possible over asset life |
| 3 | Once in several years |
| 4 | About once a year |
| 5 | Several times a year |

Criticality = consequence x likelihood. Examples: a duty pump with an installed standby that takes over automatically scores consequence 2 x likelihood 5 = 10; a single process pump with no standby whose failure causes partial loss of service scores 3 x 4 = 12. Calibrate thresholds (for example high at 12 or above) to the organisation's risk criteria; safety consequences of 4 or 5 should drive detailed analysis regardless of likelihood, and the standby itself needs a check that it will start on demand (a hidden function). Calibrate the scales with the organisation's own risk matrix so asset risks are comparable with other risks.

## 2. Reliability-centred question set

For each critical system:
1. What are its functions and performance standards in the present operating context?
2. In what ways can it fail to fulfil them (functional failures)?
3. What causes each functional failure (failure modes)?
4. What happens when each failure occurs (effects)?
5. How does each failure matter (consequences: hidden, safety or environmental, operational, non-operational)?
6. What can be done to predict or prevent each failure (proactive tasks and intervals)?
7. What should be done if no suitable proactive task exists (default actions: failure-finding, redesign, run-to-failure)?

Record the analysis in a table: function, functional failure, failure mode, effect, consequence category, task, interval, responsible role.

## 3. Strategy selection logic

```text
Is the failure hidden?               -> yes: failure-finding task; if not feasible and multiple failure is unsafe, redesign
Is there a safety or environmental consequence?
                                     -> yes: a task must reduce risk to tolerable, else redesign
Is degradation detectable with a usable P-F interval?
                                     -> yes and economic: condition-based task
Does probability of failure rise with age, and do most items survive to that age?
                                     -> yes and economic: time- or usage-based restore or replace
Otherwise                            -> planned run-to-failure (documented), or redesign if operational cost is high
```

Technical feasibility asks whether the task can work; worth doing asks whether it costs less than the consequences it prevents.

## 4. P-F interval and inspection frequency

If vibration analysis detects bearing degradation about 6 weeks before functional failure (P-F = 6 weeks), inspect at most every 3 weeks so at least one inspection falls inside the window with time left to plan the repair. Shorten further if detection probability per inspection is low or if planning and parts lead time exceed the remaining net interval. Different techniques give different P-F intervals for the same failure mode (for example vibration earlier than temperature, temperature earlier than noise).

## 5. Spares policy

| Spare type | Policy | Notes |
|---|---|---|
| Consumables and fast movers | Reorder point and quantity (see `inventory-management`) | Usage-driven |
| Slow-moving critical (insurance) spares | Hold one or a few even with low expected use | Compare holding cost with downtime cost times probability of failure during replenishment lead time |
| Long-lead, high-value components | Pooling with other sites or suppliers, rotable repair loops | Track condition and repair turnaround |
| Obsolete parts | Last-time buy, alternates, reverse engineering, redesign | Monitor obsolescence notices |

Link each critical spare to the assets it supports and review when assets are retired.

## 6. Work management flow

1. Request: anyone can raise; capture asset tag, symptom, safety impact.
2. Approve and prioritise: by criticality and risk (for example emergency, urgent within 24 hours, planned within a set number of weeks).
3. Plan: scope, steps, parts, tools, skills, hours, isolations, permits, risk assessment.
4. Schedule: weekly schedule from ready backlog, coordinated with operations; freeze before the week starts.
5. Execute: under permit and isolation, with competence verified; contractors inducted and supervised.
6. Close: failure codes (problem, cause, remedy), actual hours and parts, findings, follow-up work.
7. Review: compliance, schedule break-ins, repeat failures, backlog.

Permits to work and energy isolation rules are jurisdiction-specific; confirm locally and follow the site procedure.

## 7. Asset management system elements

| Element | Content |
|---|---|
| Context and stakeholders | Needs, expectations, constraints, scope of the asset portfolio |
| Policy | Principles and commitments, approved by top management |
| Strategic asset management plan | How organisational objectives become asset management objectives, approach, decision criteria |
| Objectives and plans | Measurable objectives; life-cycle plans for asset groups |
| Support | Resources, competence, awareness, communication, information requirements, documented information |
| Operation | Life-cycle activities, change management, outsourced activities control |
| Performance evaluation | Monitoring, asset performance, audits, management review |
| Improvement | Nonconformity, corrective and preventive action, continual improvement |

Maturity assessment: rate each element on a scale (for example 0 none, 1 aware, 2 developing, 3 competent, 4 optimising, 5 excellent) with evidence, then prioritise gaps that most affect objectives and risk. Freshness: the international asset management standard family was revised in 2024 with updated principles and greater emphasis on value, outcomes and decision-making; confirm current editions; last reviewed 2026-12.

## 8. Facility services checklist

- Statutory inspections and certificates tracked with due dates and competent inspectors (jurisdiction-specific; confirm locally).
- Fire, life-safety and security systems tested with records.
- Energy and water monitored by meter, with abnormal consumption investigated.
- Space utilisation measured against needs.
- Service contracts with clear scope, performance measures and handback conditions.
