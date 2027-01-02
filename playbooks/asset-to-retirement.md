---
name: asset-to-retirement
description: "End-to-end operating playbook for asset to retirement, including roles, decision gates, evidence, controls and measurable outcomes."
---

# Asset to Retirement

## Trigger and intended outcome
A physical, digital, financial or information asset is acquired or created.

**Outcome:** Control asset lifecycle, utilization, condition, security, cost and safe retirement.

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
1. Define asset classes, owners, criticality and required inventory attributes.
2. Acquire/register asset with provenance, value, configuration and warranty data.
3. Assign custody, location, access, configuration and maintenance responsibility.
4. Monitor utilization, condition, vulnerabilities, depreciation and lifecycle cost.
5. Perform preventive maintenance, patching, inspection and calibration as applicable.
6. Assess repair, replace, upgrade, redeploy or retain using risk and total cost.
7. Plan continuity and migration before asset change or disposal.
8. Sanitize data, revoke credentials, remove hazardous materials and dispose lawfully.
9. Reconcile financial records and inventory; retain disposal evidence.

## Decision gates and human approvals
- **Asset classification gate:** operations, safety and finance owners approve asset classes, owning roles, criticality scales and mandatory inventory attributes.
- **Register completeness gate:** an automated check confirms each new entry has a unique tag, all mandatory attributes and a value that ties to the purchase order or build record.
- **Lifecycle decision gate:** the budget holder approves repair, replace, upgrade, redeploy or retain on equivalent annual cost and risk, and any renewal deferral names the risk accepted.
- **Decommission readiness gate:** dependent service owners and the records manager confirm the replacement is validated, data has migrated and no legal hold blocks disposal.
- **Sanitization and disposal gate:** information security verifies sanitization independently of the performer, credentials are revoked and hazardous items have lawful transfer documentation.
- **Derecognition approval gate:** the financial controller approves the disposal journal and register retirement, prepared by someone else, and the subledger reconciles.

## Specialist skills to load
- `facilities-asset-management`
- `inventory-management`
- `security-engineering`
- `finance-accounting`
- `business-continuity`
- `sustainability-esg`

Load only the skills relevant to the actual scope. The process owner/integrator must reconcile conflicting recommendations and keep a single source of truth for decisions.

## Required artifacts
- Asset register
- Ownership/custody record
- Maintenance history
- Lifecycle decision
- Sanitization/disposal certificate


## Measures and review cadence
- Asset utilization
- Unplanned downtime
- Maintenance compliance
- Lifecycle cost
- Unknown/unowned assets

Define each measure with formula, unit, population, exclusions, source, owner, frequency, target rationale and known limitations. Review operational signals at a cadence proportionate to risk; review outcomes and control effectiveness periodically.

## Common failure modes
- **Spreadsheet inventory drift:** the register diverges from reality because discovery scans and physical samples are never reconciled to it.
- **No owner:** assets without a custodian go unpatched, unmaintained and unrecovered at leaver or contract end.
- **Replacing on age alone:** time-based renewal ignores condition and failure pattern, spending capital without reducing risk.
- **Silent renewal deferral:** replacement is postponed without anyone recording the operational or safety risk accepted.
- **Decommission before migration:** an asset is switched off while a dependent service or held record still relies on it.
- **Insecure disposal:** media leave custody deleted but not sanitized, or credentials and licences tied to the asset stay live.
- **Books not closed:** disposed assets remain on the ledger or register, overstating value and hiding losses.


## Agent and automation boundaries
Agents may analyze evidence, draft artifacts, identify gaps, prepare options, reconcile records and execute reversible low-risk steps within granted permissions. They must not invent approvals, legal interpretations, customer evidence, financial facts or test results. External communications, binding commitments, regulated submissions, personnel decisions, payments, contract signatures, safety-critical actions and production changes require the authorization specified by the organization. Use least privilege, log material actions and provide rollback/compensation paths where feasible.

## Completion report
Report the outcome, decisions, artifacts, accountable owners, evidence inspected, controls checked, metrics baseline, unresolved exceptions, assumptions and work not performed. Never report a process as complete merely because its documents were generated.
