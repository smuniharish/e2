# Exercise programme

How to plan, run and learn from continuity exercises so that plans, people and capabilities are proven, not assumed.

## 1. Exercise types

| Type | Format | Proves | Typical duration | Risk to operations |
|---|---|---|---|---|
| Plan walkthrough | Owners read the plan step by step | Plan is complete, current and understood | 1-2 h | None |
| Tabletop | Facilitated scenario with injects; participants discuss decisions | Decision-making, coordination, escalation, communication | 2-4 h | None |
| Call-tree / notification drill | Activate contact lists and acknowledgement | Reachability and timeliness | Under 1 h | Minimal |
| Functional test | Exercise a specific capability, e.g. remote access at scale, restore of a dataset, alternate-site set-up | Capability meets RTO/RPO | Hours | Low to moderate |
| Simulation / full-scale | Multiple teams act in near-real conditions over time | End-to-end response under pressure | Half day to days | Moderate |
| Live recovery test | Real failover or relocation of production activity | Actual recovery and return | Varies | Material; needs safeguards and approval |

## 2. Multi-year programme design

1. List prioritized activities and strategies with their last test date and result.
2. Assign each a target frequency based on criticality and change rate (for example highest-criticality activities exercised at least annually with a functional or higher test; others on a two-to-three year rotation; call-tree drills several times a year).
3. Escalate realism over time: walkthrough, then tabletop, then functional, then simulation.
4. Prioritise strategies never yet proven, recent changes, and dependencies on suppliers.
5. Include at least one scenario per cycle with concurrent failures (for example cyber attack during staff shortage).
6. Coordinate with IT disaster recovery tests and supplier tests to avoid duplication and to test the interfaces between plans.
7. Publish the calendar to sponsors; record deferrals with reasons.

## 3. Planning an individual exercise

| Element | Content |
|---|---|
| Aim | One sentence, e.g. "Validate that customer service can operate from home within 4 hours of office loss" |
| Objectives | Three to five measurable objectives tied to plan steps and objectives |
| Scope | Teams, sites, systems, suppliers; what is simulated and what is real |
| Scenario | Plausible, specific, relevant to risks; avoid scenarios that make the plan irrelevant in the first minute |
| Injects | Timed messages that develop the scenario and test decisions |
| Roles | Facilitator, players, simulators (play external parties), evaluators, safety officer for live tests |
| Ground rules | No-fault learning, real vs exercise message marking ("EXERCISE EXERCISE EXERCISE"), stop conditions |
| Safeguards | For live tests: rollback plan, go/no-go criteria, change approval, monitoring, customer communication if needed |
| Evaluation criteria | Observable measures per objective (time to invoke, time to restore, accuracy of messages) |
| Logistics | Date, duration, venue or bridge, materials, observers |

## 4. Writing injects

- Start with a realistic first signal (monitoring alert, staff call, supplier email), not an announcement of the disaster.
- Add complications at intervals: media enquiry, key person unavailable, partial information, supplier not answering, regulator request, second system failure.
- Include at least one inject that requires a judgement call with incomplete information and one that tests authority (who can approve spending or customer communication).
- Prepare expected actions for each inject so evaluators can compare.
- Keep a master timeline; the facilitator can accelerate or hold injects to keep learning value.

Example inject sequence for a tabletop on warehouse site loss:

| Time | Inject | Expected response |
|---|---|---|
| 00:00 | Security calls: fire alarm and evacuation at main warehouse, 06:40 | Safety first; account for people; crisis lead notified |
| 00:15 | Fire service: building unusable for at least 5 days | Invoke plan; convene crisis team; assess orders at risk |
| 00:30 | WMS supplier reports their service is unaffected but your site scanners are lost | Switch to manual pick lists at overflow provider |
| 01:00 | Social media posts showing smoke; journalist calls | Holding statement approved by authorized person |
| 01:30 | Overflow provider can take only 50% of volume | Apply MBCO prioritization; customer messaging |
| 02:00 | Largest customer asks about contractual delivery commitments | Check contract terms with legal; account manager response |

## 5. Running the exercise

- Brief participants on aim, ground rules and that it is a learning exercise.
- Evaluators record times, decisions, information gaps and deviations from plan, using objective-linked observation sheets.
- Stop immediately if a real incident occurs or safety is at risk.
- Close with a hot debrief: what went well, what was difficult, what surprised people.

## 6. Evaluation and report

| Section | Content |
|---|---|
| Summary | Aim, scenario, participants, overall result per objective (met, partially met, not met) |
| Timeline | Key decisions and actions with times |
| Measured results | Actual times vs RTO, data recovered vs RPO, notification reach rates |
| Findings | Issue, evidence, impact, root cause |
| Strengths | Practices to keep |
| Corrective actions | Action, owner, due date, retest method |
| Plan updates | Specific changes required |

Write findings about plans, capabilities and systems, not about individuals.

## 7. Corrective-action tracking

- Register each action with severity and due date; high-severity gaps affecting prioritized activities are reported to the sponsor.
- An action closes only when the plan is updated and the capability is re-tested or otherwise evidenced.
- Track programme metrics: share of prioritized activities exercised in cycle, objectives met at last test, overdue actions, mean time to close.

## 8. Testing with suppliers

- Request evidence of supplier continuity testing relevant to your services (scope, date, results), not just a policy.
- Where contracts allow, run joint exercises for the most critical suppliers.
- Test the exit or workaround if the supplier cannot recover in time.
