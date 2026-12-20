# Payroll controls matrix

Layered preventive and detective controls for payroll and benefits. Adapt frequencies and thresholds to size and risk; small teams use compensating controls where full segregation is impossible.

## 1. Segregation of duties
| Activity | Role A | Role B | Must not combine |
|---|---|---|---|
| Create or terminate employee | HR operations | Payroll (processes) | HR creation with payroll release |
| Change pay rate | Manager requests; HR or reward approves | Payroll enters | Entering and approving own change |
| Change bank details | Employee via authenticated self-service, or payroll after verification | Second person reviews change report | Changing bank details and releasing payment |
| Run payroll | Payroll processor (maker) | Payroll reviewer (checker) | Same person |
| Release payment | Finance or treasury approver | Payroll | Approver who also processed the run |
| Maintain system configuration (rates, rules) | Payroll systems admin | Payroll lead approves changes | Admin who also runs payroll unreviewed |

Compensating controls for small teams: owner or finance lead reviews the master data change log and the variance report each run and signs off before release; bank independently reconciles net pay; periodic external review.

## 2. Control matrix
| Risk | Control | Type | Frequency | Evidence |
|---|---|---|---|---|
| Unauthorised new employee (ghost) | HR record and approval required before payroll setup; payroll-to-HR headcount reconciliation | Preventive / detective | Each run | Approval, reconciliation |
| Pay after leaving | Termination feed from HR; report of payments after termination date | Preventive / detective | Each run | Exception report |
| Bank detail fraud | Verified change channel; notification to employee's previous contact; report of changes in last 30 days reviewed before release | Preventive / detective | Each run | Change log, verification record |
| Incorrect rates | Rate changes require approved HR transaction; review of rate changes report | Preventive / detective | Each run | Approval, report sign-off |
| Unapproved overtime | Time approval workflow; overtime cap report | Preventive / detective | Each run | Approved timesheets |
| Calculation error | Configuration change control and parallel tests; variance review | Preventive / detective | On change / each run | Test results, variance sign-off |
| Bank file tampering | System-generated file, restricted access, control totals compared, secure transmission | Preventive | Each run | Totals comparison |
| Unauthorised deductions | Deduction authority register; review of new deduction codes | Preventive | Monthly | Register |
| Late or wrong filings | Filing calendar; second-person check; reconciliation of liabilities | Preventive / detective | Per filing | Submission receipts |
| Benefits overbilling | Invoice reconciliation to enrolment | Detective | Monthly | Reconciliation |
| Data exposure | Role-based access, encrypted exports, masked test data, access reviews | Preventive / detective | Continuous / quarterly | Access review |

## 3. Bank detail change verification procedure
1. Accept changes only through authenticated self-service or a defined form submitted through a controlled channel.
2. For any change received by email or phone, verify by calling the employee on a number already on file (not one in the request), or in person with identification.
3. Send an automatic notice of the change to the employee's existing contact details.
4. Flag changes made shortly before a payroll cut-off, multiple employees changing to the same account, and changes followed by address or email changes.
5. Reviewer checks the change report before releasing payroll; hold payment to a newly changed account if verification is incomplete and pay through a safe alternative where required by law.

## 4. Off-cycle payments
- Allowed reasons defined (correction of underpayment, final pay, legally required payments).
- Same evidence and calculation review as regular runs; two approvals.
- Paid to the bank account already on file; no new account for an off-cycle without full verification.
- Off-cycle volume and value reported monthly; frequent off-cycles signal process failure.

## 5. Retroactive changes
- Retro triggers (backdated rate changes, missed allowances) logged with approval.
- Calculations reviewed by a second person; pension and overtime knock-on effects checked.
- Count and value of retro items tracked; repeated causes fixed upstream (late HR approvals).

## 6. Provider oversight (outsourced payroll)
- Contract defines service levels, accuracy measures, data protection, sub-processors, audit rights and exit.
- Employer keeps approval of inputs and release of payments.
- Obtain independent assurance reports on the provider's controls where available, review exceptions and map the complementary controls the employer must operate.
- Monthly service review: errors, root causes, late items, legislative change readiness.

## 7. Fraud indicators
- Employees with no leave taken, no manager, or no system logins (possible ghost).
- Several employees sharing a bank account or address.
- Pay rate changes without HR transactions.
- Overtime concentrated in one approver's team without workload drivers.
- Payroll staff approving their own changes.
- Repeated manual adjustments just under review thresholds.

Escalate indicators to finance leadership and internal audit; preserve evidence; do not confront individuals before an investigation plan is agreed (see `employee-relations`).

## 8. Key metrics
| Metric | Formula | Target example |
|---|---|---|
| Payroll accuracy | Payslips without error / total payslips | 99.5% or more |
| On-time payment | Runs paid on scheduled date / runs | 100% |
| Off-cycle rate | Off-cycle payments / payslips | Declining trend |
| Unreconciled liability items over 30 days | Count and value | Zero |
| Bank change verification compliance | Verified changes / changes | 100% |
| Benefits invoice variance | Disputed amount / invoice total | Declining trend |
