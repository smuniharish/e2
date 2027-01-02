# Leave accrual calculations

Calculation methods with worked numbers. Entitlement levels, accrual rules, carryover, payout and rounding are jurisdiction-, contract- and agreement-specific; the figures here are illustrative only. Confirm locally with employment counsel or payroll specialists.

## 1. Methods compared
| Method | How | Pros | Cons |
|---|---|---|---|
| Upfront grant | Full entitlement at leave-year start (prorated for joiners) | Simple; supports planning | Leavers may have taken more than earned |
| Monthly accrual | Entitlement / 12 per month | Predictable; matches service | Small fractions; rounding rules needed |
| Per pay period | Entitlement / periods per year | Aligns with payroll | Pay frequency changes complicate |
| Per hour worked | Rate x hours worked | Fair for variable hours | Needs accurate time data; overtime treatment rules |

## 2. Monthly accrual and joiner proration
- Annual entitlement 25 days: monthly accrual = 25 / 12 = 2.0833 days.
- Joiner on 16 March in a 31-day month, calendar-day proration: 2.0833 x 16 / 31 = 1.0753 days for March (16 days counted including the start date).
- Alternative rule (whole-month): accrue for the month only if started on or before the 15th. Pick one rule, document it, and apply it consistently.
- Full first leave year for a 16 March joiner with January-December leave year: March 1.0753 + 9 months x 2.0833 = 1.0753 + 18.75 = 19.825 days (before rounding).

## 3. Part-time and hours-based entitlement
- FTE method: 25 days x 0.6 FTE = 15 days per year (1.25 per month).
- Days-per-week method: worker on 3 days of a 5-day week: 25 x 3 / 5 = 15 days.
- Hours method (better for irregular patterns): full-time entitlement in hours = 25 days x 8 hours = 200 hours; 0.6 FTE = 120 hours. Leave taken is deducted in the hours actually scheduled for the day off, so a 10-hour shift day uses 10 hours.
- Public holidays: treat consistently for part-timers (for example pro rata public holiday hours) so they are not disadvantaged compared with full-timers; rules are jurisdiction-specific.

## 4. Change of hours mid-year
Split the year at the change date and compute each segment separately.

Example: 25-day full-time entitlement; January-June at 1.0 FTE, July-December at 0.6 FTE.
- Segment 1: 25 x 6/12 x 1.0 = 12.5 days.
- Segment 2: 25 x 6/12 x 0.6 = 7.5 days.
- Total 20 days. If the system records hours, convert at the hours per day applicable in each segment rather than converting the remaining balance at the new rate, which can unfairly shrink earned leave.

## 5. Carryover
- Rule example: up to 5 days carried into the next year, expiring after 3 months if unused.
- Year-end: earned 25, taken 18, balance 7; carry 5, forfeit 2 (if forfeiture is lawful for that portion).
- Statutory minimum leave may not be forfeitable if the worker could not take it (for example due to sickness or family leave) or was not given a real opportunity and was not informed; jurisdiction-specific; confirm locally.
- Track statutory and contractual portions separately where their rules differ.

## 6. Exit settlement
1. Compute accrued entitlement up to the last day (including carryover).
2. Subtract leave taken.
3. Positive balance: payout or require use during notice, per law and contract.
4. Negative balance (leave taken in advance): recovery only where law and contract allow, and with deduction rules satisfied; confirm locally.

Example: upfront grant of 25 days; leaver on 30 June with January-December year; earned = 25 x 6/12 = 12.5; taken 15; balance -2.5 days. Recovery only if lawful and authorised.

Daily rate for payout: methods vary (annual salary / 260 working days, or average earnings over a reference period including regular overtime and commission where required). Example: 52,000 / 260 = 200 per day; 4.5 days payout = 900 gross.

## 7. Leave liability estimate (period end)
For accumulating leave:
```text
liability = sum over employees of (unused entitlement expected to be used or paid)
            x current daily cost (salary plus on-costs that will be incurred)
```
Example: 300 employees, average 4 unused days, average daily cost 210 including on-costs: full balance 300 x 4 x 210 = 252,000. If entitlement does not vest (not paid on exit) and history shows 85% is used before expiry, the estimate may be 252,000 x 0.85 = 214,200. Method, assumptions and data date go to finance; accounting judgement belongs to `finance-accounting`.

## 8. Rounding rules
- Decide unit (days to 2 decimals, hours to 2 decimals, or half days).
- Round once (for example on the annual total or at display) rather than at each monthly accrual, or cumulative drift appears: 12 monthly accruals of 2.0833 rounded to 2.08 = 24.96, not 25.
- Never round in a way that takes workers below statutory minimums.

## 9. Test cases (minimum)
| Case | Inputs | Expected |
|---|---|---|
| Full-time full year | 25 days, Jan-Dec | 25.00 |
| Joiner 16 March, calendar proration | As section 2 | 19.83 (2 dp) |
| Part-time 0.6 FTE full year | 25 days | 15.00 |
| Hours change on 1 July | 1.0 then 0.6 FTE | 20.00 |
| Carryover cap 5, balance 7 | Year-end | Carry 5, forfeit 2 (if lawful) |
| Leaver 30 June, upfront 25, taken 15 | Exit | -2.50 |
| Monthly rounding drift | 12 x round(2.0833, 2) | 24.96 shows the drift risk |
| Leave year change or migration | Old and new year | Balance preserved, no double grant |

## 10. Correcting calculation errors
When a rule or configuration error is found after balances have been issued or paid:
1. Freeze further automated adjustments for the affected rule; do not overwrite balances in place.
2. Recalculate every affected worker from source data (dates, FTE history, leave taken) under the corrected rule, including leavers in the period.
3. Produce a difference schedule: balance corrections, underpaid or overpaid leave pay and payout, and statutory minimum shortfalls.
4. Underpayments and statutory shortfalls are corrected in the worker's favour; any reduction of a balance already communicated, or recovery of overpaid pay, needs HR and payroll approval and a lawful basis (confirm locally), with notice to the worker before it takes effect.
5. Post corrections through payroll's retro process with an audit trail, tell affected workers what changed and why, and add the failing case to the test suite.
Balance increases and back-pay are straightforward to apply; reductions and recoveries can be contested and may be unlawful, so treat them as irreversible in practice until approved.
