---
name: requirement-to-verified-delivery
description: "End-to-end operating playbook for requirement to verified delivery, including roles, decision gates, evidence, controls and measurable outcomes."
---

# Requirement to Verified Delivery

## Trigger and intended outcome
A customer, business, regulatory or technical requirement is accepted for delivery.

**Outcome:** Deliver a traceable solution whose behavior is verified against explicit acceptance criteria.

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
1. Identify stakeholders, user outcomes, system boundary and decision authority.
2. Elicit functional, quality, data, interface, operational and compliance requirements.
3. Resolve ambiguity, conflicts, priorities, assumptions and measurable acceptance criteria.
4. Decompose requirements into architecture, work packages and traceability links.
5. Assess risks, dependencies, change impact, security, privacy and safety constraints.
6. Implement with reviewable changes and appropriate specialist collaboration.
7. Verify through analysis, tests, inspection, simulation or other fit-for-purpose evidence.
8. Validate the integrated solution in representative user and operational contexts.
9. Obtain acceptance, document known limitations and transition to operations.
10. Monitor outcomes and manage changes through controlled baselines.

## Decision gates and human approvals
- **Intake gate:** purpose, owner, scope, authority and acceptance criteria are clear.
- **Feasibility gate:** resources, dependencies, data, supplier and operational constraints are understood.
- **Risk gate:** safety, security, privacy, legal, financial, regulatory and reputational exposures have accountable owners and treatments.
- **Commitment gate:** spend, publication, contract, customer promise, employment action, filing, production change or irreversible action has explicit approval from the authorized human.
- **Acceptance gate:** evidence demonstrates the agreed outcome; exceptions and residual risks are accepted by the correct authority.

## Specialist skills to load
- `requirements-engineering`
- `systems-engineering`
- `architecture-engineering`
- `software-design`
- `testing-engineering`
- `quality-engineering`
- `release-engineering`

Load only the skills relevant to the actual scope. The process owner/integrator must reconcile conflicting recommendations and keep a single source of truth for decisions.

## Required artifacts
- Requirements baseline
- Traceability matrix
- Design/decision records
- Verification evidence
- Acceptance record
- Operations handover


## Measures and review cadence
- Requirement coverage
- Escaped defects
- Change failure rate
- Acceptance lead time

Define each measure with formula, unit, population, exclusions, source, owner, frequency, target rationale and known limitations. Review operational signals at a cadence proportionate to risk; review outcomes and control effectiveness periodically.

## Common failure modes
- Unverifiable requirements; traceability theater; testing components but not integration; unapproved scope changes.


## Agent and automation boundaries
Agents may analyze evidence, draft artifacts, identify gaps, prepare options, reconcile records and execute reversible low-risk steps within granted permissions. They must not invent approvals, legal interpretations, customer evidence, financial facts or test results. External communications, binding commitments, regulated submissions, personnel decisions, payments, contract signatures, safety-critical actions and production changes require the authorization specified by the organization. Use least privilege, log material actions and provide rollback/compensation paths where feasible.

## Completion report
Report the outcome, decisions, artifacts, accountable owners, evidence inspected, controls checked, metrics baseline, unresolved exceptions, assumptions and work not performed. Never report a process as complete merely because its documents were generated.
