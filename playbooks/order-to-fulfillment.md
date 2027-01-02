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
- **Order acceptance gate:** Customer entity, contracted price, configuration, credit exposure and restricted-party/export screening are verified, or each hold is released by the authorised credit or trade compliance owner.
- **Promise commitment gate:** The date and quantities communicated to the customer are backed by an available-to-promise or capable-to-promise result; expedites, partials, substitutions and frozen-fence changes are approved before communication.
- **Release-to-ship gate:** Item identity, configuration, lot/serial and quality release are verified by someone independent of the picker or builder, and export, certificate and dangerous-goods documents for the destination are complete.
- **Delivery acceptance gate:** Proof of delivery or acceptance exists for every shipped line, and each discrepancy has an approved replacement, return or credit decision within authority.
- **Billing handoff gate:** Billing quantities reconcile to accepted delivery quantities less approved credits, and the billing, warranty and onboarding handoffs carry the order and proof-of-delivery references.
- **Promise accuracy review gate:** The process owner accepts the root-cause analysis of missed promises and fulfilment exceptions and approves the corrective actions and any change to promise rules.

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
- Promise before feasibility: dates quoted from on-hand stock that includes quarantined, held or already-allocated units.
- Configuration or substitution changed after confirmation without re-validating the order or telling the customer.
- Export, sanctions or dangerous-goods checks run only at order entry and not again at release-to-ship.
- Carrier damage or loss reported after the contractual claim period, forfeiting recovery.
- Missing or unmatched proof of delivery, so billing runs on shipped rather than accepted quantities and disputes follow.
- Replacement shipments billed alongside the original lines because the lost shipment was never flagged.


## Agent and automation boundaries
Agents may analyze evidence, draft artifacts, identify gaps, prepare options, reconcile records and execute reversible low-risk steps within granted permissions. They must not invent approvals, legal interpretations, customer evidence, financial facts or test results. External communications, binding commitments, regulated submissions, personnel decisions, payments, contract signatures, safety-critical actions and production changes require the authorization specified by the organization. Use least privilege, log material actions and provide rollback/compensation paths where feasible.

## Completion report
Report the outcome, decisions, artifacts, accountable owners, evidence inspected, controls checked, metrics baseline, unresolved exceptions, assumptions and work not performed. Never report a process as complete merely because its documents were generated.
