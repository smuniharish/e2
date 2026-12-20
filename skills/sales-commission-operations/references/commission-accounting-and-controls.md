# Commission accounting and controls

Commission operations produces the data; qualified accountants decide the accounting. This reference explains what data accounting needs, illustrates the arithmetic, and sets out a control matrix. Treatments shown are illustrations of commonly applied rules under IFRS 15 and US GAAP (ASC 340-40), not conclusions for any entity.

Freshness: accounting standards and interpretive guidance change; confirm the current requirements and entity policy with accounting; last reviewed 2026-12.

## 1. Which commission costs can be capitalised

Both frameworks require an asset for incremental costs of obtaining a contract with a customer when the entity expects to recover them. A cost is incremental only if it would not have been incurred had the contract not been obtained. Costs incurred regardless of whether the contract is obtained are expensed unless explicitly chargeable to the customer.

| Cost | Typical assessment (accounting to confirm) | Data commission operations provides |
|---|---|---|
| Commission paid on a signed customer contract | Usually incremental | Amount by contract id, payee, date earned |
| Manager or overlay commission on the same contract | Often incremental if contingent on obtaining the contract | Same, flagged by role |
| Commission on renewals or expansions | Incremental to the renewal or expansion contract | Amount, linked original contract |
| Commission triggered by a pool of contracts (attainment bonus) | May be incremental; needs judgement | Contracts contributing to the pool, allocation basis |
| Base salary, draws not contingent on contracts, bonuses on non-contract measures | Not incremental | Separate from contract-linked payouts |
| Payroll taxes and benefits on commissions | Policy-dependent | Amounts by contract if policy includes them |

Practical expedient: an entity may expense incremental costs when incurred if the amortisation period of the asset would have been one year or less. The election and its use must be applied consistently and disclosed.

## 2. Amortisation period

The asset is amortised on a systematic basis consistent with the transfer to the customer of the goods or services to which it relates, which can include specifically anticipated contracts such as expected renewals. A common analysis:

| Situation | Likely amortisation period (accounting to confirm) |
|---|---|
| Commission on a 1-year contract; renewal commissions commensurate with the initial one | Contract term (one year) -> practical expedient may apply |
| Commission on a 1-year contract; renewals pay little or no commission | Longer period reflecting expected renewals (expected customer relationship) -> capitalise |
| Commission on a multi-year contract | At least the contract term; longer if renewals are anticipated and not commensurately commissioned |

Commission operations must therefore deliver, per plan: initial and renewal commission rates (to support the commensurate assessment), contract terms, renewal history by cohort to support expected customer life, and any changes during the year. Changes in expected timing are accounted for as changes in estimate.

## 3. Impairment

An impairment loss is recognised when the carrying amount of the asset exceeds the remaining consideration expected for the related goods or services, less the costs that relate directly to providing them and have not yet been expensed.

```
carrying amount of capitalised commission       9,600
remaining expected consideration                9,000
less direct costs still to be incurred          1,500
recoverable amount                              7,500
impairment loss                                 2,100
```
Reversal: US GAAP prohibits reversing a previously recognised impairment; IFRS 15 permits reversal when conditions improve, limited to the amount that would have existed without the impairment. Commission operations reports cancellations, downgrades and churn by contract promptly so accounting can test.

## 4. Journal flow (illustrative)

Contract signed; 12,000 commission earned, paid next month, capitalised; accounting has set a 60-month amortisation period.

```
on earning      Dr  Capitalised contract costs (asset)   12,000
                Cr  Commissions payable (liability)       12,000
on payment      Dr  Commissions payable                  12,000
                Cr  Cash (via payroll)                    12,000
each month      Dr  Commission expense (amortisation)        200
                Cr  Capitalised contract costs              200
after 12 months asset balance = 12,000 - 12 x 200 = 9,600
```
Earned-but-unpaid commission at period end is accrued whether or not it is capitalised. Commissions under the practical expedient, or not incremental, go directly to expense when incurred.

If the customer cancels and 16,000 of an earlier commission is clawed back from the seller, accounting decides how the recovery and any remaining asset are treated; commission operations supplies the contract id, original amount, clawback amount and date.

## 5. Data handoff to accounting each period

| Dataset | Content | Check |
|---|---|---|
| Commission register | Every payout line: payee, plan, contract id, credit, rate, amount, earned date, paid date, capitalisable flag | Total equals payroll commission total |
| Accrual schedule | Earned not yet paid by payee and contract | Ties to calculation run |
| Capitalisation additions | Capitalisable amounts by contract with amortisation start and period | Ties to register |
| Cancellations and clawbacks | Contract id, date, amounts | Ties to CRM cancellations |
| Plan parameters | Initial vs renewal rates, contract terms | Approved plan versions |

## 6. Control matrix

| Objective | Control activity | Frequency | Evidence | Owner |
|---|---|---|---|---|
| Only approved plans are applied | Plan versions loaded from signed documents; changes need HR, finance and legal approval | Per change | Approval record, version history | Compensation operations |
| Credit data complete and accurate | Reconcile credited bookings to finance bookings by count and value | Each run | Reconciliation with sign-off | Compensation operations, finance |
| Calculations correct | Independent recalculation of outliers and a random sample; automated test suite on logic changes | Each run; per change | Recalc workpaper, test results | Reviewer outside preparer |
| Manual adjustments authorised | Adjustment log with reason, approver, evidence; approver not a beneficiary | Each run | Adjustment log | Sales operations leader |
| Segregation of duties | Preparer, reviewer, approver are different; system access by role | Each run; quarterly access review | Approval trail; access review | Finance |
| Payments match approved results | Payroll file totals agree to approved register | Each run | Totals check | Payroll |
| Accounting data accurate | Register ties to general ledger accrual and asset roll-forward | Monthly | Roll-forward | Accounting |
| Gaming detected | Analytics on deals near thresholds and period ends, discount levels, early cancellations | Quarterly | Analysis memo | Sales operations, internal audit |

## 7. Monthly calendar (example)

| Business day | Activity |
|---|---|
| BD1-BD2 | Bookings close; credit data extracted from snapshot |
| BD3 | Credit validation and reconciliation to finance |
| BD4 | Calculation run; exceptions reviewed |
| BD5 | Independent recalculation sample; approvals |
| BD6 | Accrual and capitalisation data to accounting |
| BD7-BD8 | Statements issued; payroll file sent per payroll cut-off |
| Following 30 days | Dispute window open |

## 8. Dispute procedure

1. Participant submits dispute within the window with deal ids and the plan clause relied on.
2. Compensation operations reproduces the calculation from the stored snapshot and checks crediting rules.
3. Decision: correct (adjust in next run with approval), reject (explain with clause), or escalate (rule gap or material amount) to the plan committee.
4. Record outcome, rule cited and any rule clarification; publish clarifications to all participants for the next period.
5. Track dispute volume, cycle time and root causes; recurring causes indicate unclear plan language or data defects.
