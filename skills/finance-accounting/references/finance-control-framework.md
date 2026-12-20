# Finance control framework

A reusable baseline for designing, documenting and testing finance controls. Specialist finance skills add process-specific rows; this file defines the shared structure.

## 1. Control matrix template
Each row links one risk to the assertion it threatens and to the control that addresses it.

| Field | What to record | Example |
| --- | --- | --- |
| Control ID | Process prefix + number | `R-GL-07` |
| Risk | What could go wrong, in one sentence | Manual journal posted to a closed period without review |
| Assertion | Existence/occurrence, completeness, accuracy/valuation, cut-off, classification, rights/obligations, presentation | Occurrence, accuracy |
| Control description | Who does what, when, using which evidence, and what happens to exceptions | Controller reviews all manual journals above the review threshold before posting; system blocks posting to locked periods |
| Type | Preventive or detective; manual, automated or IT-dependent manual | Preventive automated (lock) + preventive manual (review) |
| Frequency | Per transaction, daily, weekly, monthly, quarterly, annual | Per journal; lock at close |
| Owner | Role, not person | Financial controller |
| Evidence | Artefact proving operation | Workflow approval log; period-status report |
| Key control? | Whether failure alone could cause a material misstatement | Yes |
| Test approach | Inquiry, observation, inspection, reperformance; sample size per policy | Reperform: attempt posting to locked period in test environment; inspect 25 journals for approval |
| Dependencies | ITGCs, reports and interfaces the control relies on | Access to period-status configuration restricted to two admins |

Rules of thumb:
- A control description without an owner, a frequency and evidence is not testable; rewrite it.
- Automated controls rely on IT general controls: access management, change management and computer operations. If ITGCs are weak, test the automated control more often or add manual detective controls.
- Reports used by a control (aging, exception lists) need their own completeness and accuracy check - "information produced by the entity" can silently drop rows.

## 2. Segregation-of-duties conflict matrix
Mark conflicts (X) where one person holding both duties could both commit and conceal an error or fraud.

| Duty | Maintain supplier/customer master | Approve invoice/credit | Release payment | Post manual journal | Reconcile bank | Maintain user access |
| --- | --- | --- | --- | --- | --- | --- |
| Maintain master data | - | X | X | | X | X |
| Approve invoice/credit | X | - | X | | X | X |
| Release payment | X | X | - | X | X | X |
| Post manual journal | | | X | - | X | X |
| Reconcile bank | X | X | X | X | - | X |
| Maintain user access | X | X | X | X | X | - |

Procedure:
1. Export user-to-role assignments from each finance system, including emergency or firefighter IDs and service accounts.
2. Map each role to duties; a role can carry several duties.
3. Flag every user with a conflicting pair. Distinguish real conflicts from read-only access.
4. For each conflict: remove access, or document a compensating control (independent review of the conflicted user's activity log, owner sign-off, frequency).
5. Recertify quarterly or on role change; emergency access is time-boxed and reviewed after use.

## 3. Evidence standard
Acceptable evidence is contemporaneous, attributable, complete and retrievable.
- **Attributable**: shows who performed or approved and when (system log, e-signature, workflow stamp). A spreadsheet with a typed name is weak evidence.
- **Complete**: includes the population and parameters (report run date, filters, record count) so a reviewer can confirm nothing was omitted.
- **Contemporaneous**: produced when the control operated, not reconstructed later. Back-dated evidence is a red flag and must be escalated.
- **Retrievable**: stored in the controlled repository under the retention schedule (retention periods are jurisdiction-specific; confirm locally).

## 4. Materiality and review thresholds
Materiality is an entity judgement documented by management and discussed with auditors. Common practice is to start from a benchmark (for example a percentage of profit before tax, revenue, total assets or expenses, chosen for stability and user focus) and then set:
- **Overall materiality** for the financial statements.
- **Performance (tolerable) materiality** lower than overall, to leave headroom for undetected and uncorrected items.
- **Clearly trivial threshold** below which differences are not accumulated.
- **Review thresholds** for journals, reconciling items and estimates, set below performance materiality.

Percentages differ by entity, sector and auditor methodology; never apply a number from another entity. Qualitative overrides always apply: fraud, illegal acts, related parties, covenant or regulatory thresholds, items that turn a loss into a profit, and management override.

## 5. Issues log for judgements
| Field | Content |
| --- | --- |
| Issue | One-sentence accounting or control question |
| Facts | Contract terms, amounts, dates, evidence references |
| Framework references | Standard and paragraph to be confirmed by the reviewer (do not assert the conclusion) |
| Alternatives | Each plausible treatment with its effect on the statements |
| Proposed treatment | Marked "proposal for qualified review" |
| Sensitivity | Range of outcomes if estimates change |
| Decision | Decider, date, rationale (filled by the authorized reviewer) |

## 6. Escalation table
| Trigger | Escalate to | Timing |
| --- | --- | --- |
| Suspected fraud, override or collusion | Fraud/ethics channel, audit committee chair per policy | Immediately; preserve evidence, do not alert the suspect |
| Potential material misstatement or prior-period error | Controller and CFO; external auditor as appropriate | Before close sign-off |
| Control deficiency that could be significant | Control owner, internal audit, management | Within the deficiency-reporting window in policy |
| Covenant, regulatory or filing threshold at risk | CFO, treasury, legal | As soon as identified |
| Framework, law or standard-edition uncertainty | Qualified accountant or adviser in the jurisdiction | Before treatment is finalised |

## 7. Shared finance KPIs
| KPI | Formula | Note |
| --- | --- | --- |
| Days to close | Working days from period end to ledger lock | Track alongside post-close adjustments, not alone |
| Reconciliation completion | Accounts reconciled and reviewed on time / accounts in scope | Weight by risk |
| Manual journal rate | Manual journals / total journals | Rising rate signals process or system gaps |
| Unreconciled aged items | Count and value of reconciling items older than policy age | Older than 60-90 days usually needs write-off or escalation decision per policy |
| Control exceptions | Failed control instances / tested instances | Report with root cause |
| Duplicate/erroneous payments recovered | Value recovered / value paid | Prevention beats recovery |

## 8. Framework currency
Accounting frameworks change. For example, the presentation standard replacing the long-standing statement-presentation requirements under IFRS Accounting Standards is effective for annual periods beginning on or after 1 January 2027, and adoption by a jurisdiction may differ in timing.
Freshness: verify current standard editions, effective dates and local adoption with the standard setter and local regulator; last reviewed 2026-12.
