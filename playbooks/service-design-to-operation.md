---
name: service-design-to-operation
description: "End-to-end operating playbook for service design to operation, including roles, decision gates, evidence, controls and measurable outcomes."
---

# Service Design to Operation

## Trigger and intended outcome
A new or materially changed internal or external service is proposed.

**Outcome:** Design a usable, supportable, measurable service and transition it into stable operations.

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
1. Identify users, service outcomes, channels, boundaries and service owner.
2. Map current journey, backstage processes, dependencies and pain points.
3. Define service levels, support model, hours, accessibility and continuity needs.
4. Design roles, processes, knowledge, technology, data and supplier interfaces.
5. Threat-model privacy, security, safety and failure scenarios.
6. Prototype and test with representative users and operators.
7. Define monitoring, alerting, runbooks, capacity, incident and change controls.
8. Pilot service with clear entry/exit criteria and support coverage.
9. Obtain operational acceptance and publish service catalogue/knowledge.
10. Review experience, reliability, cost and outcomes continuously.

## Decision gates and human approvals
- **Service ownership gate:** a named service owner accepts end-to-end accountability, including supplier and cross-team failures, for a bounded service.
- **Service level commitment gate:** SLOs are achievable given dependency objectives, external SLAs keep margin below internal targets and recovery objectives come from an approved impact analysis.
- **Design risk acceptance gate:** residual security, privacy, safety and failure risks from threat modelling and use-error analysis are within appetite or accepted with expiry by the accountable risk owner.
- **Pilot entry gate:** alerts, runbooks, on-call cover, capacity headroom and a rehearsed rollback exist before real users or data enter the pilot.
- **Operational acceptance gate:** pilot exit criteria are met and the receiving support owner, independent of the delivery team, accepts the service with listed defects and residual risks.
- **Catalogue publication gate:** catalogue entry, SLA wording and knowledge articles match the approved service definition before publication, with legal review for external terms.

## Specialist skills to load
- `service-management`
- `customer-experience`
- `human-factors-engineering`
- `architecture-engineering`
- `observability-engineering`
- `reliability-engineering`

Load only the skills relevant to the actual scope. The process owner/integrator must reconcile conflicting recommendations and keep a single source of truth for decisions.

## Required artifacts
- Service blueprint
- Service definition
- SLA/OLA
- Support model
- Runbooks
- Operational acceptance


## Measures and review cadence
- Service availability
- Customer effort
- Mean time to restore
- Cost per service unit
- SLA attainment

Define each measure with formula, unit, population, exclusions, source, owner, frequency, target rationale and known limitations. Review operational signals at a cadence proportionate to risk; review outcomes and control effectiveness periodically.

## Common failure modes
- **Frontstage-only design:** the interface is redesigned while backstage handoffs, supplier steps and support processes that cause the pain stay unchanged; blueprint the whole service.
- **Unclear service owner:** failures at team or supplier boundaries have nobody accountable; name one owner before design starts.
- **SLA tighter than dependencies:** published targets exceed what the dependency chain can deliver, guaranteeing breach; derive SLOs from dependency objectives.
- **No operational readiness:** go-live without tested alerts, runbooks, on-call cover or rollback; operations accept only with evidence.
- **Testing with colleagues:** usability is validated by staff or designers rather than representative users and operators, including assistive-technology users.
- **Measuring availability alone:** component uptime is reported while customer effort, restore time and cost per unit deteriorate.


## Agent and automation boundaries
Agents may analyze evidence, draft artifacts, identify gaps, prepare options, reconcile records and execute reversible low-risk steps within granted permissions. They must not invent approvals, legal interpretations, customer evidence, financial facts or test results. External communications, binding commitments, regulated submissions, personnel decisions, payments, contract signatures, safety-critical actions and production changes require the authorization specified by the organization. Use least privilege, log material actions and provide rollback/compensation paths where feasible.

## Completion report
Report the outcome, decisions, artifacts, accountable owners, evidence inspected, controls checked, metrics baseline, unresolved exceptions, assumptions and work not performed. Never report a process as complete merely because its documents were generated.
