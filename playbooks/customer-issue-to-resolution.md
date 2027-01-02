---
name: customer-issue-to-resolution
description: "End-to-end operating playbook for customer issue to resolution, including roles, decision gates, evidence, controls and measurable outcomes."
---

# Customer Issue to Resolution

## Trigger and intended outcome
A customer reports a problem, request, complaint or service-impacting issue.

**Outcome:** Resolve the issue accurately and empathetically while preserving customer trust and systemic learning.

## Accountable roles
- **Process owner:** accountable for end-to-end outcomes, controls, resources and process improvement.
- **Decision owner/sponsor:** makes scope, risk, funding and exception decisions within delegated authority.
- **Delivery lead:** coordinates work, dependencies, schedule and status evidence.
- **Specialists:** provide bounded discipline expertise; they do not silently assume the process owner's accountability.
- **Independent reviewer:** challenges material assumptions, evidence and acceptance where risk warrants it.
- **Affected users/customers/operators:** validate usability and operational reality.

## Required context
Establish the jurisdiction, organization policy, process boundary, service/customer commitments, materiality, risk tier, decision authority, budget/capacity, data sensitivity and required evidence. Mark unknowns explicitly. Do not assume a universal legal rule, accounting treatment, industry standard or approval threshold.

## End-to-end workflow
1. Authenticate appropriately and classify request, impact, urgency and vulnerability.
2. Acknowledge within the defined service target and set expectations.
3. Gather reproducible facts while minimizing sensitive data collection.
4. Resolve at first contact when safe and authorized; otherwise route to the right owner.
5. Escalate based on impact, risk, skill and service-level thresholds.
6. Coordinate specialists with one accountable case owner and customer updates.
7. Validate the fix or answer with the customer and update knowledge records.
8. Close with reason, outcome, customer confirmation and required follow-up.
9. Analyze themes, root causes and avoidable demand; assign prevention work.

## Decision gates and human approvals
- **Triage completeness gate:** the case has a verified contact, type (incident, request, question or complaint), impact and urgency scored on the published matrix with a reason for any override, a vulnerability flag where indicated, and running response and update clocks.
- **Escalation ownership gate:** each escalation has a trigger, level, a single accepting case owner, an escalation manager at the higher levels, a written brief with a specific ask, and a check for related cases or a wider incident.
- **Customer commitment gate:** refunds, credits, goodwill, fault admissions, delivery dates and policy exceptions offered to the customer are approved within delegated authority, with legal review for admissions or regulatory matters.
- **Resolution confirmation gate:** the fix or answer is verified with evidence the customer can check, and the customer has confirmed it or the agreed confirmation period has passed with notice; complaints received a final response stating any review or referral route.
- **Problem ownership gate:** recurring themes and avoidable demand are linked to problem records that the owning product or service team has accepted, with a prevention action, owner and due date.

## Specialist skills to load
- `customer-support`
- `ticket-lifecycle`
- `support-escalation-management`
- `knowledge-management`
- `customer-experience`
- `service-level-management`

Load only the skills relevant to the actual scope. The process owner/integrator must reconcile conflicting recommendations and keep a single source of truth for decisions.

## Required artifacts
- Case record
- Customer communications
- Escalation package
- Resolution evidence
- Knowledge article
- Problem trend report


## Measures and review cadence
- First response time
- Resolution time
- Reopen rate
- Customer effort
- Repeat contact rate

Define each measure with formula, unit, population, exclusions, source, owner, frequency, target rationale and known limitations. Review operational signals at a cadence proportionate to risk; review outcomes and control effectiveness periodically.

## Common failure modes
- Treating ticket closure as success while reopen and repeat-contact rates rise.
- Tickets bouncing between teams because hand-off acceptance criteria are undefined.
- Passwords, secrets or unnecessary personal data pasted into tickets, screenshots or knowledge articles.
- Escalations with no single owner, brief or ask, so pressure rises without progress.
- Closing before the customer confirms, or parking cases in pause states to stop the clock.
- Complaints logged as ordinary tickets, losing the review route and trend analysis.
- Promising dates or compensation before engineering or the authorized approver has committed.


## Agent and automation boundaries
Agents may analyze evidence, draft artifacts, identify gaps, prepare options, reconcile records and execute reversible low-risk steps within granted permissions. They must not invent approvals, legal interpretations, customer evidence, financial facts or test results. External communications, binding commitments, regulated submissions, personnel decisions, payments, contract signatures, safety-critical actions and production changes require the authorization specified by the organization. Use least privilege, log material actions and provide rollback/compensation paths where feasible.

## Completion report
Report the outcome, decisions, artifacts, accountable owners, evidence inspected, controls checked, metrics baseline, unresolved exceptions, assumptions and work not performed. Never report a process as complete merely because its documents were generated.
