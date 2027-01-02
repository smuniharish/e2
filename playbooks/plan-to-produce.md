---
name: plan-to-produce
description: "End-to-end operating playbook for plan to produce, including roles, decision gates, evidence, controls and measurable outcomes."
---

# Plan to Produce

## Trigger and intended outcome
Demand, orders or replenishment requirements need to be converted into production.

**Outcome:** Deliver conforming output at required time and cost while managing capacity, materials and risk.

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
1. Validate demand signals, order priorities, forecast bias and service commitments.
2. Translate demand into master schedule and feasible production quantities.
3. Check capacity, labor, tooling, maintenance windows and material availability.
4. Run material requirements and resolve shortages, substitutions and supplier risks.
5. Release controlled work orders, routings, specifications and quality plans.
6. Execute production with traceability, work instructions and process controls.
7. Inspect and test outputs; segregate nonconforming product and manage disposition.
8. Record yield, scrap, downtime, labor, material consumption and genealogy.
9. Reconcile schedule attainment and constraints; adjust plan with controlled authority.
10. Feed quality, maintenance, supplier and demand learning back into planning.

## Decision gates and human approvals
- **Demand plan gate:** demand signals are reconciled into one plan with forecast bias measured, firm orders and service commitments prioritized by an agreed rule, and assumptions and gaps decided in the sales and operations planning review.
- **Capacity commitment gate:** rough-cut and detailed capacity checks show the master schedule within key-resource capacity, or each overload has an approved decision (leveling, overtime, alternate routing, subcontracting or schedule change); frozen-fence changes have explicit approval.
- **Material readiness gate:** shortages inside lead time are resolved or rescheduled, and every material substitution or deviation has engineering and quality approval with traceability before work orders are released.
- **Work order release gate:** the work order references the current approved revision of bill of materials, routing, specification and quality plan, and the kit, tooling, gauge calibration and maintenance status are confirmed.
- **Product release gate:** required inspections and tests are complete with records; nonconforming product is segregated; any use-as-is, rework, scrap or return disposition is authorized by the review board, with customer concession where the contract requires it.
- **Plan change gate:** schedule changes that breach time fences or alter customer commitments are approved by the authorized planning owner with the impact on orders, inventory and cost stated.

## Specialist skills to load
- `production-planning`
- `manufacturing-engineering`
- `quality-engineering`
- `inventory-management`
- `procurement`
- `facilities-asset-management`

Load only the skills relevant to the actual scope. The process owner/integrator must reconcile conflicting recommendations and keep a single source of truth for decisions.

## Required artifacts
- Demand plan
- Master production schedule
- Capacity plan
- Material plan
- Work order
- Inspection record
- Production performance review


## Measures and review cadence
- Schedule attainment
- On-time delivery
- First-pass yield
- Scrap/rework
- OEE with defined assumptions
- Inventory turns

Define each measure with formula, unit, population, exclusions, source, owner, frequency, target rationale and known limitations. Review operational signals at a cadence proportionate to risk; review outcomes and control effectiveness periodically.

## Common failure modes
- Unconstrained forecasts passed to the schedule without rough-cut capacity checks.
- Hidden bottlenecks: the constraint is not scheduled first, so throughput is lost while other centers build work in progress.
- Undocumented material substitutions that break genealogy and may introduce new failure modes.
- Releasing work orders against superseded or unapproved drawing, routing or specification revisions.
- Inaccurate bills of materials, routings or stock records producing false shortages and wrong orders.
- Nonconforming product mixed with good stock because it was not physically segregated and status-controlled.
- Schedule changes inside the frozen fence made informally, causing nervousness and expediting.


## Agent and automation boundaries
Agents may analyze evidence, draft artifacts, identify gaps, prepare options, reconcile records and execute reversible low-risk steps within granted permissions. They must not invent approvals, legal interpretations, customer evidence, financial facts or test results. External communications, binding commitments, regulated submissions, personnel decisions, payments, contract signatures, safety-critical actions and production changes require the authorization specified by the organization. Use least privilege, log material actions and provide rollback/compensation paths where feasible.

## Completion report
Report the outcome, decisions, artifacts, accountable owners, evidence inspected, controls checked, metrics baseline, unresolved exceptions, assumptions and work not performed. Never report a process as complete merely because its documents were generated.
