---
name: data-to-decision
description: "End-to-end operating playbook for data to decision, including roles, decision gates, evidence, controls and measurable outcomes."
---

# Data to Decision

## Trigger and intended outcome
A business or operational decision requires reliable analysis or reporting.

**Outcome:** Turn governed data into a decision with reproducible methods and explicit uncertainty.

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
1. State decision, decision owner, population, time horizon and action threshold.
2. Define metrics, dimensions, grain, denominator, exclusions and freshness.
3. Identify authoritative sources, lineage, permissions and data quality limitations.
4. Acquire and prepare data reproducibly with validation and privacy controls.
5. Explore distributions, missingness, bias, outliers and plausible confounders.
6. Select analytical method proportionate to question and data; document assumptions.
7. Validate calculations, uncertainty, robustness and alternative explanations.
8. Communicate findings with clear separation of observation, inference and recommendation.
9. Agree action, owner, expected effect and monitoring/rollback trigger.
10. Retain reproducible analysis and evaluate realized decision impact.

## Decision gates and human approvals
- **Intake gate:** purpose, owner, scope, authority and acceptance criteria are clear.
- **Feasibility gate:** resources, dependencies, data, supplier and operational constraints are understood.
- **Risk gate:** safety, security, privacy, legal, financial, regulatory and reputational exposures have accountable owners and treatments.
- **Commitment gate:** spend, publication, contract, customer promise, employment action, filing, production change or irreversible action has explicit approval from the authorized human.
- **Acceptance gate:** evidence demonstrates the agreed outcome; exceptions and residual risks are accepted by the correct authority.

## Specialist skills to load
- `data-analytics`
- `data-engineering`
- `business-analysis`
- `privacy-engineering`
- `ml-engineering`
- `financial-planning-analysis`

Load only the skills relevant to the actual scope. The process owner/integrator must reconcile conflicting recommendations and keep a single source of truth for decisions.

## Required artifacts
- Decision brief
- Metric definitions
- Data lineage
- Analysis notebook/report
- Recommendation and caveats
- Outcome review


## Measures and review cadence
- Decision latency
- Data quality exceptions
- Forecast/calibration error
- Action adoption
- Outcome vs expected

Define each measure with formula, unit, population, exclusions, source, owner, frequency, target rationale and known limitations. Review operational signals at a cadence proportionate to risk; review outcomes and control effectiveness periodically.

## Common failure modes
- Dashboard without decision; metric drift; causal claims from correlation; hidden data exclusions.


## Agent and automation boundaries
Agents may analyze evidence, draft artifacts, identify gaps, prepare options, reconcile records and execute reversible low-risk steps within granted permissions. They must not invent approvals, legal interpretations, customer evidence, financial facts or test results. External communications, binding commitments, regulated submissions, personnel decisions, payments, contract signatures, safety-critical actions and production changes require the authorization specified by the organization. Use least privilege, log material actions and provide rollback/compensation paths where feasible.

## Completion report
Report the outcome, decisions, artifacts, accountable owners, evidence inspected, controls checked, metrics baseline, unresolved exceptions, assumptions and work not performed. Never report a process as complete merely because its documents were generated.
