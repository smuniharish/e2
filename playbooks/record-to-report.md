---
name: record-to-report
description: "End-to-end operating playbook for record to report, including roles, decision gates, evidence, controls and measurable outcomes."
---

# Record to Report

## Trigger and intended outcome
A financial transaction or reporting period requires accounting treatment and close.

**Outcome:** Produce complete, accurate, controlled financial information with traceable evidence.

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
1. Confirm accounting basis, entity scope, period and reporting requirements.
2. Capture source transactions with authorization and supporting documentation.
3. Apply approved chart of accounts, policies, dimensions and tax treatment.
4. Reconcile subledgers, bank, intercompany and key balance sheet accounts.
5. Review accruals, estimates, journals and unusual movements with evidence.
6. Enforce segregation of duties, approval thresholds and close calendar.
7. Prepare financial statements and management variance analysis.
8. Review material judgments, estimates, going concern and disclosure obligations.
9. Obtain authorized controller/CFO review and lock the period.
10. Retain records and track control deficiencies and remediation.

## Decision gates and human approvals
- **Intake gate:** purpose, owner, scope, authority and acceptance criteria are clear.
- **Feasibility gate:** resources, dependencies, data, supplier and operational constraints are understood.
- **Risk gate:** safety, security, privacy, legal, financial, regulatory and reputational exposures have accountable owners and treatments.
- **Commitment gate:** spend, publication, contract, customer promise, employment action, filing, production change or irreversible action has explicit approval from the authorized human.
- **Acceptance gate:** evidence demonstrates the agreed outcome; exceptions and residual risks are accepted by the correct authority.

## Specialist skills to load
- `finance-accounting`
- `accounts-payable`
- `accounts-receivable`
- `general-ledger-period-close`
- `treasury-cash-management`
- `internal-audit`
- `tax-compliance`

Load only the skills relevant to the actual scope. The process owner/integrator must reconcile conflicting recommendations and keep a single source of truth for decisions.

## Required artifacts
- Close calendar
- Journal support
- Reconciliation pack
- Variance analysis
- Financial statements
- Control sign-off


## Measures and review cadence
- Close cycle time
- Unreconciled balances
- Post-close adjustments
- Control exceptions
- Reporting timeliness

Define each measure with formula, unit, population, exclusions, source, owner, frequency, target rationale and known limitations. Review operational signals at a cadence proportionate to risk; review outcomes and control effectiveness periodically.

## Common failure modes
- Unsupported journals; late reconciliations; spreadsheet control gaps; mixing management estimates with facts.


## Agent and automation boundaries
Agents may analyze evidence, draft artifacts, identify gaps, prepare options, reconcile records and execute reversible low-risk steps within granted permissions. They must not invent approvals, legal interpretations, customer evidence, financial facts or test results. External communications, binding commitments, regulated submissions, personnel decisions, payments, contract signatures, safety-critical actions and production changes require the authorization specified by the organization. Use least privilege, log material actions and provide rollback/compensation paths where feasible.

## Completion report
Report the outcome, decisions, artifacts, accountable owners, evidence inspected, controls checked, metrics baseline, unresolved exceptions, assumptions and work not performed. Never report a process as complete merely because its documents were generated.
