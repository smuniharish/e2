---
name: order-to-fulfillment
description: "End-to-end operating playbook for order to fulfillment, including roles, decision gates, evidence, controls and measurable outcomes."
---

# Order to Fulfillment

## Trigger and intended outcome
A validated customer order or service request is accepted.

**Outcome:** Fulfill the exact customer commitment with traceability and transparent exception handling.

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
1. Validate order, customer, pricing, credit, scope and delivery terms.
2. Check available-to-promise inventory, capacity, configuration and dependencies.
3. Confirm dates and constraints before communicating commitments.
4. Allocate inventory/capacity and trigger pick, build, schedule or service work.
5. Verify product identity, configuration, quality status and required documentation.
6. Pack, dispatch or provision using secure chain-of-custody controls.
7. Track delivery and proactively manage delays, damage or partial fulfillment.
8. Capture proof of delivery/acceptance and resolve discrepancies.
9. Trigger billing, warranty, onboarding or service obligations.
10. Review fulfillment exceptions and improve promise accuracy.

## Decision gates and human approvals
- **Intake gate:** purpose, owner, scope, authority and acceptance criteria are clear.
- **Feasibility gate:** resources, dependencies, data, supplier and operational constraints are understood.
- **Risk gate:** safety, security, privacy, legal, financial, regulatory and reputational exposures have accountable owners and treatments.
- **Commitment gate:** spend, publication, contract, customer promise, employment action, filing, production change or irreversible action has explicit approval from the authorized human.
- **Acceptance gate:** evidence demonstrates the agreed outcome; exceptions and residual risks are accepted by the correct authority.

## Specialist skills to load
- `sales-operations`
- `inventory-management`
- `warehouse-operations`
- `logistics-management`
- `production-planning`
- `billing-invoicing`
- `customer-onboarding`

Load only the skills relevant to the actual scope. The process owner/integrator must reconcile conflicting recommendations and keep a single source of truth for decisions.

## Required artifacts
- Accepted order
- Availability check
- Fulfillment work order
- Shipment/provisioning record
- Proof of delivery
- Customer acceptance


## Measures and review cadence
- Perfect order rate
- On-time delivery
- Order cycle time
- Backorder rate
- Damage/return rate

Define each measure with formula, unit, population, exclusions, source, owner, frequency, target rationale and known limitations. Review operational signals at a cadence proportionate to risk; review outcomes and control effectiveness periodically.

## Common failure modes
- Promise before feasibility; incorrect configuration; missing export/regulatory checks; lost proof of delivery.


## Agent and automation boundaries
Agents may analyze evidence, draft artifacts, identify gaps, prepare options, reconcile records and execute reversible low-risk steps within granted permissions. They must not invent approvals, legal interpretations, customer evidence, financial facts or test results. External communications, binding commitments, regulated submissions, personnel decisions, payments, contract signatures, safety-critical actions and production changes require the authorization specified by the organization. Use least privilege, log material actions and provide rollback/compensation paths where feasible.

## Completion report
Report the outcome, decisions, artifacts, accountable owners, evidence inspected, controls checked, metrics baseline, unresolved exceptions, assumptions and work not performed. Never report a process as complete merely because its documents were generated.
