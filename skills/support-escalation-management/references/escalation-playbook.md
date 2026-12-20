# Escalation playbook

Operational procedures and templates for customer escalations. Thresholds are examples to adapt; they are not benchmarks.

## 1. Roles and RACI
R = responsible, A = accountable, C = consulted, I = informed.

| Activity | Case owner | Team lead | Escalation manager (E2+) | Engineering / specialist lead | Account owner | Executive sponsor (E3) | Legal / security / comms |
|---|---|---|---|---|---|---|---|
| Detect trigger and propose level | R | A | I | I | I | - | C if risk trigger |
| Write and maintain brief | R | C | A | C | C | I | C |
| Engage specialists | R | A (E1) | A (E2+) | R | I | I | C |
| Customer updates | R | C | A | C | C | I (E3: C) | C for wording on legal or security topics |
| Commercial concessions | C | C | R | - | A within delegated authority | A above limit | C |
| De-escalation decision | R | A (E1) | A (E2+) | C | C | I | C |
| Post-escalation review | C | R (E1 optional) | A | R | C | I | C |

Keep one accountable name per row in the actual matrix; the table shows typical assignment.

## 2. Level procedures
**E1 (team level)**
1. Team lead confirms trigger, assigns or confirms case owner, sets next diagnostic step and time box.
2. Functional escalation to the specialist group with brief and specific ask.
3. Customer informed that the case has specialist attention and when the next update arrives.
4. Promote to E2 if the time box expires without progress, impact rises, or a risk trigger appears.

**E2 (management level)**
1. Escalation manager appointed within the agreed time; confirms brief and plan.
2. Engineering or specialist lead named; daily stand-up scheduled with the case owner, account owner and relevant teams.
3. Workaround options assessed and offered; decisions recorded.
4. Customer update cadence agreed with the customer and kept.
5. Promote to E3 when business-critical impact continues past the agreed window, when legal, safety or regulatory exposure is real, or when the customer's executive is engaged.

**E3 (executive level)**
1. Executive sponsor named; peer contact with the customer's executive established.
2. Dedicated war-room or recurring calls; legal, communications and security engaged as needed.
3. Resource conflicts resolved by the sponsor (for example pausing other work).
4. Written updates at fixed times; summary for leadership after each update.

## 3. Time-based trigger calculation
Use the ticket clock in business or calendar time as the entitlement defines.

- Warning trigger at 50 percent of the target: owner reminded.
- Escalation trigger at 75 percent of the target without a credible plan: team lead engaged (E1).
- Breach: manager informed; for P1 and P2 the case moves to E2 unless a recorded plan shows resolution is imminent.

Worked example: P2 resolution target of 16 business hours (two 8-hour days). At 75 percent, 12 business hours have elapsed. A ticket opened Monday 13:00 with service hours 09:00-17:00 reaches 12 business hours at Tuesday 17:00 (Monday 4 h, Tuesday 8 h), so in practice the team lead acts on the trigger at Wednesday 09:00, and the ticket breaches at Wednesday 13:00. Compute with the same calendar code the ticket system uses so triggers and reports agree.

## 4. Escalation brief template
```text
Title: ESCALATION <level> | Case <id> | <customer> | <short impact statement>
Customer and entitlement: <name, plan, named contacts, contractual targets>
Business impact: <what the customer cannot do, how many users, money, deadlines, safety or data at risk>
Start of impact / first report / escalated at: <UTC timestamps>
Timeline: <dated bullet list of key events and actions>
Evidence: <links to logs, screenshots with secrets removed, reproduction steps>
Tried so far: <actions and results>
Current hypothesis and confidence: <statement, low/medium/high>
Workaround: <available or not, risks, customer acceptance>
Ask: <specific decision or action needed, from whom, by when>
Owners: case owner, escalation manager, engineering lead, account owner
Communication plan: <customer cadence, next update time, internal update audience>
Risks and constraints: <legal, security, contractual, supplier, change freeze>
```

## 5. Customer update template
```text
Subject: [Case <id>] Update <n> - <short status>
Current status: <what is happening now, in plain language>
What we did since the last update: <actions and results>
What happens next: <next actions and owners on our side; anything we need from you>
Workaround: <available steps, or confirmation none is yet available>
Next update: <date and time with time zone>, or sooner if anything changes
Contact: <case owner name and route>
```
Writing rules: state facts and confidence; avoid internal jargon and blame; avoid estimated dates unless engineering has committed; correct any earlier wrong information explicitly; keep the same reference and subject line; have legal or security review wording about data, liability or compensation.

## 6. Executive summary template (E3)
Three to six lines: impact now, trend since last summary, decision needed from leadership, risks, next milestone and time. Attach the brief; do not paste raw logs.

## 7. De-escalation and closure criteria
De-escalate one level when all are true:
- Impact is mitigated by a verified fix or a workaround the customer has accepted.
- Remaining work has a plan with owners and dates.
- The customer has been told and does not object, or their objection is recorded with the reason for proceeding.

Close the escalation when the permanent fix is delivered and verified in the customer's environment, follow-up actions (problem record, documentation, product change) are linked, and the customer has received a closing summary.

## 8. Post-escalation review template
```text
Case and level history:
Customer impact (duration, users, business consequence):
Timeline with detection, escalation, engagement, mitigation and resolution times:
What went well:
Where we were slow or lucky:
Contributing factors (product, process, knowledge, staffing, supplier, communication):
Actions (specific, owner, due date, tracking link):
Was this part of a wider pattern? Linked problem or incident records:
```
Keep it blameless: focus on conditions and decisions given information available at the time.

## 9. Metrics
| Metric | Definition | Use |
|---|---|---|
| Escalation rate | Escalated cases / total cases, by trigger and product | Rising rate in one area points to knowledge, quality or product gaps |
| Time to engage | Trigger to specialist acknowledgement | Tests the matrix and on-call paths |
| Time at level | Duration at E2 and E3 | Shows where authority or resources are short |
| Cadence adherence | Updates sent on time / updates due | Communication reliability |
| Re-escalation rate | Cases escalated again after de-escalation | Premature de-escalation |
| Customer-initiated share | Customer-requested escalations / all escalations | Customers escalating before triggers fire suggests triggers are too late |
| Review completion | Reviews done and actions closed on time | Learning loop health |

## 10. Quarterly tabletop exercise
Pick three scenarios (for example a business-critical outage for one premium customer at a weekend; a suspected data exposure reported by a customer; a supplier fault with no response). Walk through detection, level, contacts, cadence, approvals and communications. Record gaps in contacts, permissions and templates, and fix them with owners and dates.
