---
name: contract-to-obligation
description: "End-to-end operating playbook for contract to obligation, including roles, decision gates, evidence, controls and measurable outcomes."
---

# Contract to Obligation

## Trigger and intended outcome
A commercial, employment, procurement, partnership or service agreement is proposed or changed.

**Outcome:** Create, approve, monitor and close contractual obligations with authorized legal review.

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
1. Classify agreement, parties, jurisdiction, value, data, IP, safety and risk.
2. Confirm authority, business purpose, scope, deliverables and non-negotiables.
3. Use approved templates and clause playbooks; identify deviations.
4. Review liability, indemnity, warranties, confidentiality, privacy, security, IP, termination and dispute clauses.
5. Route deviations and risk acceptances to authorized legal/business owners.
6. Verify counterparty identity, approvals, signature authority and execution.
7. Record metadata, obligations, renewal dates, notice windows and owners.
8. Monitor performance, evidence, change control, invoices and compliance obligations.
9. Manage disputes, amendments, renewals and termination with legal oversight.
10. Close, archive and retain records under applicable policy and law.

## Decision gates and human approvals
- **Intake and authority gate:** Risk tier and review path are assigned, and the business owner, budget, approval chain and authorised signatory are confirmed from the delegation matrix.
- **Deviation approval gate:** Every outside-fallback or ambiguous clause is approved by counsel and every commercial trade-off by the authorised business owner; no fallback outside the playbook is offered without approval.
- **Execution integrity gate:** The executed version is verified identical to the approved version, counterparty identity matches registration records, and both signatories held authority.
- **Obligation register gate:** Every obligation has owner, trigger, due date, evidence and reminder; notice dates are independently recalculated; downstream procure-to-pay or lead-to-cash owners have acknowledged constraining terms.
- **Change and termination gate:** Amendments, renewals, notices, settlements and terminations are approved by the authorised owner with counsel, and notices follow the contract's form and timing.
- **Closure and retention gate:** Exit obligations are evidenced, surviving obligations remain registered, and the record has an approved retention trigger with no disposition under legal hold.

## Specialist skills to load
- `legal-contract-management`
- `procurement`
- `sales-operations`
- `privacy-engineering`
- `governance-risk-compliance`
- `document-record-management`

Load only the skills relevant to the actual scope. The process owner/integrator must reconcile conflicting recommendations and keep a single source of truth for decisions.

## Required artifacts
- Contract intake
- Clause deviation log
- Approval record
- Executed agreement
- Obligation register
- Renewal/termination plan


## Measures and review cadence
- Contract cycle time
- Unapproved deviations
- Obligation completion
- Missed notice windows
- Dispute rate

Define each measure with formula, unit, population, exclusions, source, owner, frequency, target rationale and known limitations. Review operational signals at a cadence proportionate to risk; review outcomes and control effectiveness periodically.

## Common failure modes
- Treating AI output as legal advice or inventing fallbacks outside the approved playbook under deadline pressure.
- Signing without authority, or with the wrong contracting entity or counterparty name.
- Version drift at signature: the executed copy differs from the approved draft.
- Reviewing the main body only while schedules or incorporated online terms override negotiated positions.
- Missing renewal and notice obligations because the register has no owner or notice dates were never independently checked.
- Records disposed of while a dispute or legal hold applies, or exit data-deletion never evidenced.


## Agent and automation boundaries
Agents may analyze evidence, draft artifacts, identify gaps, prepare options, reconcile records and execute reversible low-risk steps within granted permissions. They must not invent approvals, legal interpretations, customer evidence, financial facts or test results. External communications, binding commitments, regulated submissions, personnel decisions, payments, contract signatures, safety-critical actions and production changes require the authorization specified by the organization. Use least privilege, log material actions and provide rollback/compensation paths where feasible.

## Completion report
Report the outcome, decisions, artifacts, accountable owners, evidence inspected, controls checked, metrics baseline, unresolved exceptions, assumptions and work not performed. Never report a process as complete merely because its documents were generated.
