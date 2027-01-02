---
name: incident-to-restoration
description: "End-to-end operating playbook for incident to restoration, including roles, decision gates, evidence, controls and measurable outcomes."
---

# Incident to Restoration

## Trigger and intended outcome
A service disruption, safety event, security event or material operational anomaly is detected.

**Outcome:** Protect people and assets, contain harm, restore service safely and learn without blame.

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
1. Triage severity, scope, safety implications and incident commander authority.
2. Protect people first; initiate emergency or regulatory notification paths when required.
3. Preserve evidence and logs; avoid destructive troubleshooting and uncontrolled changes.
4. Establish a shared timeline, roles, communication cadence and decision log.
5. Contain impact using reversible, authorized mitigations.
6. Diagnose hypotheses using evidence; parallelize independent specialist investigations.
7. Restore service through tested rollback, failover, repair or controlled workaround.
8. Verify recovery against customer, safety, security and service-level criteria.
9. Communicate status and resolution to affected stakeholders.
10. Run blameless review, identify systemic causes and track corrective actions to closure.

## Decision gates and human approvals
- **Severity declaration gate:** severity is assigned from documented impact criteria, a single incident commander is named, and the major-incident procedure is invoked whenever its thresholds are met; any later downgrade is a recorded decision.
- **Notification duty gate:** safety, personal-data, sector-regulator and contractual notification duties are assessed with the awareness time recorded, and each notification is made, or a decision not to notify is recorded with its rationale, by the designated owner.
- **External statement gate:** customer, public and regulator statements state verified facts and the next update time, and any statement about cause, data exposure, liability or compensation is approved by communications and legal before release.
- **Emergency change gate:** each restoration action (rollback, failover, repair or workaround) is authorised by the expedited change authority with a backout path, and evidence needed for investigation is captured before destructive steps.
- **Recovery verification gate:** user-facing service indicators stay within objective for the agreed observation window, data integrity is reconciled, and for security incidents eradication is confirmed before normal operation is declared.
- **Incident closure gate:** the blameless review is complete, systemic causes are identified beyond individual error, corrective actions have owners and dates in the register, and open causes are transferred to problem management.

## Specialist skills to load
- `service-management`
- `reliability-engineering`
- `security-engineering`
- `business-continuity`
- `support-escalation-management`
- `observability-engineering`

Load only the skills relevant to the actual scope. The process owner/integrator must reconcile conflicting recommendations and keep a single source of truth for decisions.

## Required artifacts
- Incident record
- Timeline and decision log
- Stakeholder updates
- Recovery verification
- Post-incident review
- Corrective action register


## Measures and review cadence
- Time to detect
- Time to contain
- Time to restore
- Repeat incident rate
- Corrective action effectiveness

Define each measure with formula, unit, population, exclusions, source, owner, frequency, target rationale and known limitations. Review operational signals at a cadence proportionate to risk; review outcomes and control effectiveness periodically.

## Common failure modes
- **Late or contested command:** several leaders direct responders; name one incident commander at triage and route executive input through that person.
- **Severity managed for metrics:** incidents are downgraded to protect targets; require documented criteria and a recorded decision for any downgrade.
- **Missed notification clock:** regulatory or contractual deadlines start at awareness and pass unnoticed; record awareness time and assess duties at step 2.
- **Loss of evidence:** restarts, re-imaging or log rotation destroy what investigators need; snapshot and preserve before destructive actions.
- **Unsafe fixes:** untested changes made under pressure widen the outage; prefer tested rollback, failover or flag disable under emergency change authority.
- **Premature root-cause claims:** an early hypothesis is published as fact; communicate verified facts only and keep hypotheses in the decision log.
- **Closing without verified recovery:** the incident closes when symptoms pause; hold closure until indicators stay within objective for the observation window.
- **Blame and shallow review:** analysis stops at human error; look for the system conditions that made the error likely and track actions to verified closure.


## Agent and automation boundaries
Agents may analyze evidence, draft artifacts, identify gaps, prepare options, reconcile records and execute reversible low-risk steps within granted permissions. They must not invent approvals, legal interpretations, customer evidence, financial facts or test results. External communications, binding commitments, regulated submissions, personnel decisions, payments, contract signatures, safety-critical actions and production changes require the authorization specified by the organization. Use least privilege, log material actions and provide rollback/compensation paths where feasible.

## Completion report
Report the outcome, decisions, artifacts, accountable owners, evidence inspected, controls checked, metrics baseline, unresolved exceptions, assumptions and work not performed. Never report a process as complete merely because its documents were generated.
