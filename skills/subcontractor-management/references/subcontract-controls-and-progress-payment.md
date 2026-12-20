# Subcontract controls and progress payment

Implementation detail for the `subcontractor-management` skill. Legal thresholds, retention limits, payment periods and reporting rules differ by jurisdiction and contract form; confirm locally.

## 1. Prequalification checklist

| Area | Evidence to request | Gate or scored |
|---|---|---|
| Legal status | Registration, ownership, beneficial owners | Gate |
| Licences and trade registrations | Copies with expiry dates, verified with the issuer where possible | Gate |
| Insurance | Certificates for the classes and limits required by the prime contract | Gate |
| Restricted-party screening | Screening result for entity and principals | Gate |
| Health and safety system | Written system, risk assessment examples, training matrix, incident statistics with hours worked and basis, enforcement history | Gate (system exists) and scored (quality) |
| Quality system | Inspection and test plans, nonconformance handling, certification if required | Scored |
| Financial capacity | Recent accounts or credit report; turnover vs package value (a package above roughly 25 to 30 percent of annual turnover is a concentration warning) | Scored, with gate for insolvency |
| Experience and resources | Comparable projects, references contacted, named key personnel, equipment | Scored |
| Labour practices | Employment model, wage payment method, working-hours records, use of labour agencies, worker accommodation if any | Scored, gate if serious indicators |
| Security and data | Access needs, data handling, device standards, incident notification | Gate where data or system access exists |
| Lower tiers | Planned lower-tier subcontractors and labour providers | Scored; each must be approved |

## 2. Flow-down matrix

| Prime obligation | Subcontract clause | Owner in prime | Owner in subcontractor | Evidence of compliance | Lower tier flow-down required |
|---|---|---|---|---|---|
| Quality plan and inspection points | Clause on quality | Package manager | Site supervisor | Inspection records | Yes |
| Health and safety requirements | Clause on safety | Safety lead | Safety representative | Permits, inspections, training records | Yes |
| Confidentiality and data | Clause on confidentiality | Information owner | Delivery lead | Access logs, deletion certificates | Yes |
| Audit and records access | Clause on audit | Commercial manager | Commercial manager | Audit report | Yes |
| Labour standards | Clause on labour | Responsible sourcing lead | Operations manager | Payroll sample, worker interviews | Yes |
| Insurance | Clause on insurance | Commercial manager | Finance | Certificates | As applicable |
| Customer-specific requirements | Schedule | Package manager | Delivery lead | As specified | As specified |

Every row with no clause or no owner is a gap to close before award.

## 3. Interface and responsibility matrix (excerpt)

| Item | Prime | Subcontractor | Notes |
|---|---|---|---|
| Site access and induction | Provides | Attends, keeps records | Induction is per worker |
| Permit to work for hot work | Issues and audits | Requests, implements controls | No work without valid permit |
| Energy isolation | Isolates and locks | Verifies zero energy, applies personal locks | Joint verification signed |
| Temporary power and water | Provides at agreed points | Distributes from those points | |
| Scaffolding | As contracted | As contracted | Name the inspecting competent person |
| Waste removal | Provides skips | Segregates and fills | Hazardous waste handled per local rules |
| As-built documents | Reviews and accepts | Produces | Format and deadline stated |

## 4. Payment certificate template and worked example

```text
A  Contract value                                  480,000
B  Verified percent complete                          55 %
C  Earned value of original scope (A x B)          264,000
D  Approved variations valued to date                    0
E  Gross certified to date (C + D)                 264,000
F  Retention rate                                      5 %
G  Retention held (E x F)                           13,200
H  Net certified to date (E - G)                   250,800
I  Previously certified net                        180,000
J  Amount due this certificate (H - I)              70,800
   Claimed by subcontractor: 62 % = 297,600 gross; difference 33,600 gross, with measurement evidence attached
```

Valuation rules:
- Measure against a defined method: milestones with objective completion criteria, measured quantities, or weighted progress of a breakdown agreed at contract.
- Do not value materials delivered to site but not incorporated unless the contract allows it and ownership and insurance are clear.
- Deduct for defective work until rectified.
- Apply any contractual cap on retention and the release schedule (often part at completion and the rest after the defects period).
- Respect contractual and statutory payment periods and notice requirements (jurisdiction-specific).

## 5. Variation register

| No. | Instruction date | Description | Basis (rates, quotation, daywork) | Value claimed | Value agreed | Time impact | Status |
|---|---|---|---|---|---|---|---|

Track cumulative agreed variations as a percentage of contract value; a rising percentage signals scope definition problems and should trigger review.

## 6. Safety metric normalisation

```text
Frequency rate = number of cases x N / hours worked
```

N is the normalising base. Example: 3 recordable cases and 1 lost-time injury in 410,000 hours.
- With N = 200,000: recordable rate = 3 x 200,000 / 410,000 = 1.46.
- With N = 1,000,000: lost-time injury frequency = 1 x 1,000,000 / 410,000 = 2.44.

Use the basis and case definitions required where the work is done. When hours are small, one case moves the rate a lot; report counts and hours alongside rates and pair them with leading indicators: inspections completed, findings closed on time, permits audited, near misses reported, toolbox talks held.

## 7. Nonconformance and incident handling

1. Make safe or stop work where risk is not controlled; any worker may stop unsafe work.
2. Preserve evidence and report internally; meet external reporting duties.
3. Contain: quarantine defective work or materials.
4. Investigate root cause jointly; avoid blaming individuals without system analysis.
5. Agree corrective action with owner and date; verify effectiveness before closure.
6. Reflect outcome in the subcontractor's performance evaluation.

## 8. Closeout checklist

- Final inspection passed and acceptance certificate signed by an authorised person.
- As-built drawings, manuals, test and commissioning records, warranties received.
- Defects list agreed with dates; defects period start recorded.
- Site, system and data access revoked; badges, keys, devices and tools returned; deletion or return of data certified.
- Final account agreed, including all variations and contra-charges.
- Retention release dates diarised.
- Lessons learned and performance evaluation recorded for future prequalification.
