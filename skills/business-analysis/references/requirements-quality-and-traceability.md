# Requirements quality and traceability

Checklists and templates for steps 8 to 13 of the business-analysis workflow.

## 1. Individual requirement checklist
| Characteristic | Question | Typical defect | Fix |
|---|---|---|---|
| Necessary | Would removing it leave an objective or obligation unmet? | Gold-plating, personal preference | Trace to an objective or delete |
| Appropriate | Is it at the right level (business, stakeholder, solution)? | Design detail in a business requirement | Move detail to solution level or design |
| Unambiguous | Can it be read only one way? | Vague adjectives, pronouns without referent | Measurable terms; name the actor |
| Complete | Does it state actor, action, object, condition and constraint? | Missing condition or performance limit | Add the missing element |
| Singular | Does it state one thing? | "and", "or", lists in one statement | Split |
| Feasible | Can it be achieved within known constraints? | Conflicting with budget, law or technology | Confirm with delivery and legal owners |
| Verifiable | Can a test, inspection, analysis or demonstration prove it? | "Easy to use", "robust" | Define measure, method and threshold |
| Correct | Does it reflect the source need accurately? | Analyst interpretation not confirmed | Validate with source |
| Conforming | Does it follow the agreed template and vocabulary? | Inconsistent terms for the same thing | Use glossary terms |

Set-level checks: complete (all objectives, stakeholders, exceptions, non-functional qualities and transition needs covered); consistent (no conflicts or duplicates); feasible as a whole (combined cost and time); comprehensible (readers understand scope); able to be validated (stakeholders can confirm the set meets the need).

## 2. Ambiguity word list
Flag and replace: fast, quickly, efficient, user-friendly, easy, flexible, robust, reliable, secure (without a stated control), appropriate, adequate, as required, as needed, normally, usually, etc., and/or, some, several, many, support (as in "the system supports"), minimise, maximise, state of the art, real time (without a latency bound).

Rewrite examples:
| Weak | Strong |
|---|---|
| The report should be available quickly. | The monthly exception report shall be available to finance managers by 09:00 on the second working day of each month. |
| The system shall support approvals. | The system shall route an order above the approval limit to the approver defined in the delegation matrix for the order's cost centre. |
| Users must be able to search customers easily. | A service agent shall be able to find a customer by full or partial name, customer number or postcode; results for 95 percent of searches shall display within 2 seconds under the peak load defined in NFR-03. |
| Data will be migrated. | All open cases and closed cases from the last 7 years shall be migrated with their attachments; reconciliation shall show matching counts and totals per status before cut-over. |

## 3. Requirement attributes
Record for each requirement: unique ID; statement; type (business, stakeholder, functional, non-functional, transition, business rule); source and date; owner; priority and rationale; status (draft, reviewed, approved, implemented, verified, deferred, rejected); acceptance criteria or verification method; trace links; version history.

## 4. Traceability matrix
| Objective | Requirement | Design element | Test case | Benefit measure | Status |
|---|---|---|---|---|---|
| OBJ-1 Cut order approval time from 3 days to 1 day | SR-12 Route over-limit orders to delegate | Workflow rule set v2 | TC-31, TC-32, TC-33 | Median approval time | Verified |
| OBJ-1 | BR-07 Approval decision table | Decision service config | TC-40..TC-47 (all 8 combinations) | Same | Verified |
| OBJ-2 Eliminate duplicate customer records | TR-03 Cleanse duplicates before migration | Match rules | TC-60 | Duplicate rate | In test |

Coverage metrics (compute at each review):
- Objective coverage = objectives with at least one approved requirement / all objectives (target 100 percent).
- Requirement justification = requirements traced to an objective / all requirements (target 100 percent; untraced requirements are scope creep or missing objectives).
- Verification coverage = approved requirements with at least one passed test or verification record / approved requirements (target 100 percent before acceptance).
- Acceptance criteria coverage = solution requirements with acceptance criteria / solution requirements.

Example: 46 approved requirements, 44 traced to objectives, 41 with passed tests -> justification 95.7 percent (two to investigate), verification 89.1 percent (five outstanding before acceptance).

## 5. Change impact procedure
1. Log the change request with requester, reason, urgency and the requirement IDs affected.
2. Follow trace links forwards (design, tests, interfaces, training, data migration) and backwards (objectives, other requirements sharing rules or data).
3. Estimate effect on scope, cost, schedule, risk, benefits, compliance and other initiatives.
4. Present options: accept, accept with trade-off (remove or defer something else), defer, reject.
5. Decision by the authority defined in the analysis plan; record decision and rationale.
6. Update requirements, baselines, trace links and test cases; communicate to affected stakeholders.

## 6. Solution evaluation template
- Objectives and the measures defined before delivery, with baseline values.
- Measured values after a stabilisation period, using the same definitions and data sources.
- Difference and confidence (sample size, seasonality, other changes in the same period).
- Limitations found: solution defects, process workarounds, adoption gaps, data quality, policy conflicts.
- Root causes of shortfalls separated into solution, adoption and context causes.
- Recommendations: keep, adjust, enhance, replace or retire; owners and dates.
- Lessons for future analysis (missed stakeholders, rule defects, assumptions that failed).
