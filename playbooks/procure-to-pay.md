---
name: procure-to-pay
description: "End-to-end operating playbook for procure to pay, including roles, decision gates, evidence, controls and measurable outcomes."
---

# Procure to Pay

## Trigger and intended outcome
A business need for external goods or services is approved.

**Outcome:** Acquire fit-for-purpose supply ethically and cost-effectively, control obligations and pay accurately.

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
1. Validate business need, specifications, budget and make/buy alternatives.
2. Classify spend, criticality, data access, safety and regulatory exposure.
3. Select sourcing strategy and competition method proportionate to risk and value.
4. Prequalify suppliers for capability, financial resilience, security, quality and ethics.
5. Evaluate total cost, lifecycle cost, service, risk and contractual terms.
6. Obtain delegated approvals and execute contract or purchase order.
7. Receive goods/services; inspect quantity, quality and acceptance evidence.
8. Resolve three-way match exceptions and validate tax/invoice requirements.
9. Pay according to approved terms and segregation of duties.
10. Review supplier performance, risks, renewal and exit/transition readiness.

## Decision gates and human approvals
- **Requisition gate:** need, specification, quantity and budget owner are confirmed; existing stock, contracts and internal options were checked first; the requirement has not been split to stay below an approval threshold.
- **Sourcing route gate:** category position and competition method are recorded with reasons; any single- or sole-source route has written justification and a named approver; evaluation gates, weights and price formula are locked and timestamped before requests are released.
- **Supplier due diligence gate:** every shortlisted supplier has clear sanctions and restricted-party screening, current certifications and insurance, risk-proportionate security, privacy, financial and labor checks, and every evaluator has a conflict-of-interest declaration on file.
- **Award approval gate:** the award recommendation, lifecycle cost comparison and negotiated terms are approved by the holder of delegated spend authority, who is neither the requester nor an evaluator, before any contract or purchase order is issued.
- **Payment release gate:** purchase order, receipt and invoice agree within tolerance or each variance is approved by the buyer or receiver; tax and entity details are valid; bank details were verified through an independent channel; the payment proposal is released under dual authorization by people who neither processed nor approved the invoice.
- **Renewal decision gate:** renew, renegotiate, re-tender or exit is decided before the notice window using scorecard trend, risk changes and a market check; critical suppliers have a tested exit plan.

## Specialist skills to load
- `procurement`
- `vendor-management`
- `legal-contract-management`
- `accounts-payable`
- `inventory-management`
- `governance-risk-compliance`

Load only the skills relevant to the actual scope. The process owner/integrator must reconcile conflicting recommendations and keep a single source of truth for decisions.

## Required artifacts
- Approved requisition
- Sourcing plan
- Supplier due diligence
- Bid evaluation
- Contract/PO
- Receipt and acceptance
- Matched invoice
- Supplier scorecard


## Measures and review cadence
- Cycle time
- Savings validated against baseline
- On-time/in-full delivery
- Defect rate
- Maverick spend
- Invoice exception rate

Define each measure with formula, unit, population, exclusions, source, owner, frequency, target rationale and known limitations. Review operational signals at a cadence proportionate to risk; review outcomes and control effectiveness periodically.

## Common failure modes
- Single-source awards with no recorded justification, or specifications written around a preferred supplier so only one bid can comply.
- Price-only selection that ignores lifecycle cost, quality failures and supply risk.
- Requirements split below approval thresholds, or purchases made outside agreed contracts (maverick spend).
- Undeclared conflicts of interest, or one person acting as requester, evaluator and approver.
- Receipts recorded without inspection evidence, so the invoice is matched against an unverified delivery.
- Bank-detail changes accepted on email instruction, or the same invoice paid twice through different channels.
- Contracts auto-renew silently because no one owned the notice date.


## Agent and automation boundaries
Agents may analyze evidence, draft artifacts, identify gaps, prepare options, reconcile records and execute reversible low-risk steps within granted permissions. They must not invent approvals, legal interpretations, customer evidence, financial facts or test results. External communications, binding commitments, regulated submissions, personnel decisions, payments, contract signatures, safety-critical actions and production changes require the authorization specified by the organization. Use least privilege, log material actions and provide rollback/compensation paths where feasible.

## Completion report
Report the outcome, decisions, artifacts, accountable owners, evidence inspected, controls checked, metrics baseline, unresolved exceptions, assumptions and work not performed. Never report a process as complete merely because its documents were generated.
