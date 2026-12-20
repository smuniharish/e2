# Gross-to-net and reconciliations

Calculation order, a worked example and the reconciliations that prove payroll is complete and accurate. All rates below are illustrative only; tax, social insurance, pension and deduction rules are jurisdiction-specific and must be confirmed locally with payroll or tax specialists.

## 1. Calculation order
1. **Earnings**: base pay (salary / periods, or hours x rate), overtime and premiums, allowances, bonuses, commissions, retro adjustments, paid leave, minus unpaid absence.
2. **Gross pay** = sum of earnings.
3. **Pre-tax deductions**: deductions allowed to reduce taxable pay (for example certain pension contributions) - jurisdiction-specific.
4. **Taxable pay** = gross - pre-tax deductions (plus any taxable benefits in kind, where applicable).
5. **Statutory deductions**: income tax withholding on taxable pay; employee social insurance on its own base (which may differ from taxable pay, may have ceilings and floors).
6. **Post-tax deductions**: union dues, voluntary benefits, savings, loan repayments, court-ordered attachments (with protected minimum pay rules where they exist).
7. **Net pay** = gross - all deductions. Check that net pay is not below any lawful minimum after deductions and never negative.
8. **Employer costs**: employer social insurance, employer pension, benefits, payroll levies; posted to expense and liabilities.

Rounding: follow local rules per element; document whether rounding is per element or per total.

## 2. Worked example (illustrative rates)
| Line | Basis | Amount |
|---|---|---|
| Base salary | Monthly | 5,000.00 |
| Overtime | 10 hours x 40.00 | 400.00 |
| **Gross pay** | | **5,400.00** |
| Employee pension (pre-tax) | 5% of base | -250.00 |
| Taxable pay | 5,400 - 250 | 5,150.00 |
| Income tax | 18% of taxable pay (flat for illustration) | -927.00 |
| Employee social insurance | 8% of gross | -432.00 |
| Union dues (authorised) | Fixed | -20.00 |
| **Net pay** | | **3,771.00** |
| Employer social insurance | 10% of gross | 540.00 |
| Employer pension | 6% of base | 300.00 |
| **Total employer cost** | Gross + employer costs | **6,240.00** |

Check: 5,400 - 250 - 927 - 432 - 20 = 3,771. Employer cost: 5,400 + 540 + 300 = 6,240.

Journal (simplified):

| Account | Debit | Credit |
|---|---|---|
| Salaries and wages expense | 5,400 | |
| Employer social insurance expense | 540 | |
| Employer pension expense | 300 | |
| Net pay payable (cleared by bank payment) | | 3,771 |
| Income tax payable | | 927 |
| Social insurance payable (employee 432 + employer 540) | | 972 |
| Pension payable (employee 250 + employer 300) | | 550 |
| Union dues payable | | 20 |
| **Totals** | **6,240** | **6,240** |

## 3. Payslip checks
- Shows period, pay date, employer, employee identifier, each earning and deduction, gross, net and year-to-date figures where customary.
- Every deduction has an authority (law, agreement, written consent).
- Hours and rates match approved time records.
- Content and delivery requirements are jurisdiction-specific; confirm locally.

## 4. Reconciliations
| Reconciliation | Compare | Frequency | Typical differences |
|---|---|---|---|
| Register to ledger | Payroll register totals by element vs journal postings by account | Each run | Mapping errors, manual journals, late corrections |
| Net pay to bank | Register net total and count vs bank file and bank statement | Each run | Rejected payments, manual payments, returned funds |
| Liability accounts | Tax, social insurance, pension, deductions payable balances vs remittances and filings | Monthly | Timing, penalties, unremitted deductions |
| Headcount | Paid employees vs HR active workers | Each run | Leavers paid, joiners missed, unpaid leave |
| Benefits | Provider invoice vs enrolled population and deductions | Monthly | Leavers still billed, missing enrolments, rate changes |
| Year-end | Annual totals vs filings and employee statements | Annually | Corrections across periods |

Reconciliation standard: every balance agrees or each difference is itemised with owner and expected clearance date; ageing over one cycle is escalated.

Liability reconciliation example: tax payable opening 0; month accrues 927 per employee x 100 employees = 92,700; remitted 92,700 the following month. Closing balance 92,700 at month end equals the amount due in the next filing; any residual after remittance is investigated.

## 5. Variance review thresholds (examples)
| Test | Threshold |
|---|---|
| Employee net pay change vs prior period | Over 10% or over a fixed amount |
| Negative or zero net pay | Always |
| New bank account or shared bank account across employees | Always |
| Pay after termination date | Always |
| Overtime hours above policy cap | Always |
| Totals by entity vs prior period | Over 3% unexplained by headcount or known events |

## 6. Benefit accruals at period end
Short-term benefits are generally recognised undiscounted as service is rendered:
- **Unpaid salary** for days worked but not yet paid at period end.
- **Bonus** when there is a present legal or constructive obligation and a reliable estimate.
- **Accumulating paid absence**: liability for unused entitlement that can be carried forward, measured at the additional amount expected to be paid; for non-vesting entitlement, estimate expected usage. Non-accumulating absence (for example certain sick leave) is recognised when the absence occurs.

Example: 120 employees with average 6 unused carry-forward days, average daily cost 230, expected usage 90% of carry-forward: 120 x 6 x 230 x 0.90 = 149,040 accrual. Coordinate with `leave-and-attendance-management` for balances and with `general-ledger-period-close` for posting. Post-employment and long-term benefits (pensions, long-service awards) need actuarial and accounting specialists.

## 7. Retroactive pay calculation
1. Identify effective date and affected periods.
2. Recalculate earnings per period with the new rate, including rate-dependent elements (overtime, shift premiums, pension).
3. Difference = recalculated - originally paid, per element.
4. Apply tax and social insurance per local retro rules (current-period or per-period treatment varies; confirm locally).
5. Show retro lines clearly on the payslip.

Example: rate rise from 5,000 to 5,200 per month effective two months earlier; 10 overtime hours each month at hourly rate base / 160 x 1.5 = 46.875 old and 48.75 new. Retro = 2 x (200 + 10 x 1.875) = 2 x 218.75 = 437.50 gross before deductions.
