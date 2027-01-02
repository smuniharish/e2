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
- **Close scope gate:** accounting framework and edition, entities, period, materiality and reporting deadlines are confirmed, and the close calendar names a preparer, a different reviewer, due time and evidence for every task before period end.
- **Interface completeness gate:** record counts and amounts from every subledger and bank feed agree to ledger postings at period-end cut-off, and inactive or unmapped accounts received no postings.
- **Reconciliation review gate:** every in-scope balance-sheet account is reconciled and reviewed by someone other than the preparer; suspense and clearing balances are zero or itemized and aged; intercompany pairs agree before elimination.
- **Journal approval gate:** every manual, top-side and estimate journal has support, a preparer different from the approver, and controller review where it exceeds the defined threshold or is high-risk.
- **Statement sign-off gate:** material judgments, estimates, going-concern assessment, subsequent events and disclosures are reviewed and approved by the controller and CFO, with qualified accounting or tax review where treatment is uncertain, before the period is locked and statements are released.
- **Deficiency remediation gate:** control deficiencies are rated against the published scale, significant ones are reported to the audit committee, and remediation is closed only after an independent retest.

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
- Journals posted without support, or approved by the person who prepared them.
- Reconciliations completed after sign-off, or reconciling differences plugged to suspense and never cleared.
- Spreadsheet calculations for accruals and estimates with no version control, input checks or independent recalculation.
- Management estimates presented as if they were measured facts, without stated assumptions or sensitivity.
- Intercompany differences eliminated by plugging rather than resolved in transaction currency.
- Periods reopened informally, so post-close adjustments bypass review.
- Control deficiencies closed on a management status update instead of retest evidence.


## Agent and automation boundaries
Agents may analyze evidence, draft artifacts, identify gaps, prepare options, reconcile records and execute reversible low-risk steps within granted permissions. They must not invent approvals, legal interpretations, customer evidence, financial facts or test results. External communications, binding commitments, regulated submissions, personnel decisions, payments, contract signatures, safety-critical actions and production changes require the authorization specified by the organization. Use least privilege, log material actions and provide rollback/compensation paths where feasible.

## Completion report
Report the outcome, decisions, artifacts, accountable owners, evidence inspected, controls checked, metrics baseline, unresolved exceptions, assumptions and work not performed. Never report a process as complete merely because its documents were generated.
