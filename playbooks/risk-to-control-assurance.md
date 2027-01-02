---
name: risk-to-control-assurance
description: "End-to-end operating playbook for risk to control assurance, including roles, decision gates, evidence, controls and measurable outcomes."
---

# Risk to Control Assurance

## Trigger and intended outcome
A material uncertainty, obligation, control weakness or assurance requirement is identified.

**Outcome:** Identify and treat risk proportionately, test control design and operation, and report residual exposure.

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
1. Define objectives, scope, risk criteria, risk owner and assurance mandate.
2. Identify threats, opportunities, causes, events and consequences with stakeholders.
3. Assess inherent risk using explicit likelihood/impact rationale and uncertainty.
4. Map existing controls to risk causes and consequences; assess design adequacy.
5. Select treatment: avoid, reduce, transfer/share or accept within authority.
6. Define control owner, evidence, frequency, thresholds and escalation path.
7. Test control design and operating effectiveness using appropriate sampling/evidence.
8. Record exceptions, compensating controls, residual risk and remediation owner.
9. Report to accountable governance body with clear limitations and overdue actions.
10. Monitor triggers and reassess when context, systems or obligations change.

## Decision gates and human approvals
- **Risk criteria gate:** Anchored likelihood and consequence scales, appetite, tolerance and the acceptance matrix are approved by the accountable body before any risk is scored, and assurer independence threats are declared with safeguards.
- **Assessment challenge gate:** Each material risk has a cause-event-consequence statement, single owner and an inherent rating with evidence and confidence that the second line has challenged.
- **Treatment and acceptance gate:** Every risk above tolerance has a costed treatment with owner and date or an acceptance signed by the authority named in the acceptance matrix with an expiry date.
- **Test independence gate:** Testers are independent of control design and operation, the population is proven complete, and sample size and selection method are fixed before testing starts.
- **Findings rating gate:** Findings are rated on the published scale with root cause, compensating controls are credited only when tested, and management actions have owners and dates; rating disputes are escalated, not negotiated.
- **Governance reporting gate:** The accountable governance body receives residual risk against appetite, scope limitations, accepted risks with expiry and overdue remediation, and minutes its decisions.

## Specialist skills to load
- `governance-risk-compliance`
- `internal-audit`
- `security-engineering`
- `privacy-engineering`
- `business-continuity`
- `board-governance`

Load only the skills relevant to the actual scope. The process owner/integrator must reconcile conflicting recommendations and keep a single source of truth for decisions.

## Required artifacts
- Risk register
- Control matrix
- Treatment plan
- Test workpapers
- Assurance report
- Remediation tracker


## Measures and review cadence
- Residual high risks
- Control failure rate
- Overdue remediation
- Repeat findings
- Risk exposure trend

Define each measure with formula, unit, population, exclusions, source, owner, frequency, target rationale and known limitations. Review operational signals at a cadence proportionate to risk; review outcomes and control effectiveness periodically.

## Common failure modes
- Risk heat maps without evidence: ratings scored before criteria are approved or without cited rationale.
- Control existence mistaken for effectiveness: walkthrough or policy review treated as an operating test.
- Self-review conflicts: control designers or operators testing their own controls.
- Sampling from an unreconciled or filtered population, or replacing exception samples.
- Risk accepted above tolerance by someone without authority, or acceptances left running past expiry.
- Findings closed on a management status update without independent retest.


## Agent and automation boundaries
Agents may analyze evidence, draft artifacts, identify gaps, prepare options, reconcile records and execute reversible low-risk steps within granted permissions. They must not invent approvals, legal interpretations, customer evidence, financial facts or test results. External communications, binding commitments, regulated submissions, personnel decisions, payments, contract signatures, safety-critical actions and production changes require the authorization specified by the organization. Use least privilege, log material actions and provide rollback/compensation paths where feasible.

## Completion report
Report the outcome, decisions, artifacts, accountable owners, evidence inspected, controls checked, metrics baseline, unresolved exceptions, assumptions and work not performed. Never report a process as complete merely because its documents were generated.
