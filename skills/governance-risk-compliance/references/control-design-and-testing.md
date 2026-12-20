# Control design and testing

How to turn obligations and risks into controls that produce evidence, and how to test them. Illustrative values must be replaced by the organization's approved methodology and, for regulated reporting, by the external auditor's or regulator's expectations.

## 1. Obligation register template

| Field | Content |
|---|---|
| Obligation ID | Stable ID, e.g. OB-PRIV-007 |
| Source | Instrument name, article or clause, version or effective date, link to primary text |
| Type | Law, regulation, licence condition, regulator guidance, contract, standard, internal policy, voluntary commitment |
| Applicability | Entities, activities, products, locations and conditions; rationale for applying or not applying |
| Plain-language requirement | One or two sentences; no new meaning added |
| Interpretation status | Settled, internal view, needs counsel; name of interpreter and date |
| Owner | Accountable manager for meeting the obligation |
| Related processes and systems | Where the obligation is met in practice |
| Controls | Control IDs that address it |
| Evidence | What proves compliance and where it is kept |
| Reporting duty | Any notification or filing, deadline and recipient (jurisdiction-specific; confirm locally) |
| Review trigger | Next review date and change events that force review |

Write requirements atomically: one testable obligation per row, even if one clause contains several.

## 2. Control attributes

| Attribute | Options and guidance |
|---|---|
| Objective | What failure it prevents or detects, tied to a risk or obligation |
| Type | Preventive (stops the event), detective (finds it after), corrective (restores state) |
| Nature | Manual, IT-dependent manual (person uses system report), automated (system enforces) |
| Frequency | Per transaction, daily, weekly, monthly, quarterly, annual, event-driven |
| Key or secondary | Key controls alone must be sufficient to address the risk |
| Owner and performer | Owner accountable; performer executes; they can differ |
| Precision | Thresholds and what the performer looks for (e.g. variances above a set amount are investigated) |
| Evidence | Artefact produced each time: signed review, system log, ticket, reconciliation |
| Dependencies | Reports, interfaces, access controls and data the control relies on |
| Segregation | Who must not perform the control (e.g. the requester cannot approve) |

Good control description pattern: "Each [frequency], [role] [action] [object] using [source], investigates [condition above threshold], and records [evidence] in [location]."

Example: "Before each payment run, the treasury analyst compares the changed-bank-details report from the ERP with call-back records, holds any payment to a supplier without a recorded call-back, and attaches the signed report to the run ticket."

## 3. Design assessment (walkthrough)

1. Confirm the risk or obligation the control addresses and that the control acts on the cause or the consequence.
2. Trace one transaction end to end with the performer, inspecting the actual system screens, reports and records.
3. Check precision: would the control catch an error or fraud of the size that matters?
4. Check information used: where does the report come from, is it complete and accurate, who can change it?
5. Check segregation and access: can the performer also originate or alter the transaction?
6. Conclude design effective, effective with recommendation, or ineffective with reason.

## 4. Operating effectiveness testing

Test methods in increasing strength: inquiry (never sufficient alone), observation, inspection of evidence, re-performance.

Commonly used starting points for manual-control sample sizes per period tested (confirm against your audit methodology; larger samples for higher risk or prior exceptions):

| Control frequency | Typical sample |
|---|---|
| Annual | 1 |
| Quarterly | 2 |
| Monthly | 2-5 |
| Weekly | 5-15 |
| Daily | 20-40 |
| Many times per day | 25-60 |

Automated controls: test the configuration once (with change-management and access controls over it tested), then confirm the configuration did not change in the period.

Selection: random or systematic across the whole period, including period-end and any periods of staff change. Document the population, how completeness was confirmed, the selection method and each item tested.

Exceptions: any exception requires understanding of cause. One exception in a small sample generally means the control cannot be concluded effective without extending testing or reporting a deficiency.

## 5. Deficiency evaluation

For each deficiency record: control, nature of failure (design or operation), root cause, compensating controls, potential magnitude, likelihood that a material error, breach or loss would not be prevented or detected, and affected obligations.

Illustrative severity grid:

| Potential magnitude | Reasonably possible not prevented/detected | Remote |
|---|---|---|
| Could breach a mandatory obligation or exceed tolerance | Significant or material; report to governance body | Deficiency; track |
| Within tolerance | Deficiency; track | Observation |

Financial-reporting regimes define "significant deficiency" and "material weakness" precisely; those definitions are jurisdiction-specific, so confirm locally and involve the external auditor's methodology.

## 6. Issue lifecycle

1. **Log** with ID, source (test, incident, audit, regulator, self-identified), severity, owner.
2. **Analyse** root cause; avoid "human error" as a final cause.
3. **Plan** actions that address the cause, with due dates proportionate to severity (for example high within 90 days) and interim compensating controls.
4. **Track** progress at governance meetings; extensions require approval and rationale.
5. **Validate** by retesting the control over a period long enough to show sustained operation.
6. **Close** only with evidence; keep the history.

## 7. Exceptions and waivers

A policy exception is a time-bound, approved departure from a requirement. Minimum record: requirement waived, business reason, risk assessment, compensating controls, approver per authority matrix, start and expiry date, review owner. Mandatory legal obligations cannot be waived internally; route to counsel.

## 8. Three lines in practice

| Activity | First line (management) | Second line (risk, compliance, security, privacy) | Third line (internal audit) |
|---|---|---|---|
| Identify and own risks | Leads | Facilitates, challenges, aggregates | Assesses process |
| Design and operate controls | Leads | Sets standards, advises | Tests independently |
| Monitor KRIs and compliance | Self-assesses | Independent monitoring | Uses as input |
| Report to governing body | Through management | Own view of risk profile | Independent assurance directly |

Keep assurance independent: internal audit must not own or operate the controls it tests. Coordinate assurance maps so that each key risk has defined coverage without unnecessary duplication.

## 9. Evidence quality checklist

- Produced at the time of performance, not reconstructed.
- Attributable to a named performer, with date.
- Shows what was reviewed and the result, including exceptions and follow-up.
- Stored where it is retained per the records schedule and protected from alteration.
- Retrievable for the full period under test.
