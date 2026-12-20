# Close and reconciliation playbook

Implementation detail for `general-ledger-period-close`. Offsets are working days relative to period end (BD0 = last working day of the period). Adapt to entity size, systems and reporting deadlines.

## 1. Close calendar skeleton
| Offset | Task | Owner | Evidence | Dependency |
| --- | --- | --- | --- | --- |
| BD-5 | Confirm calendar, owners, cut-off times; open issues from last close reviewed | Close lead | Published calendar | Prior retrospective |
| BD-3 | Pre-close reconciliations of stable accounts (fixed assets, prepaids, low-activity accounts) | Account owners | Draft reconciliations | Previous month locked |
| BD-2 | Intercompany pre-match on transactions to date; dispute list to counterparties | Intercompany team | Match report | Intercompany agreements |
| BD0 | Cut-off: receiving, shipping, invoicing, timesheets, bank feed | Subledger owners | Cut-off confirmations, last document numbers | - |
| BD+1 | Subledger close and interface totals agreed to ledger; recurring entries posted | AP, AR, payroll, inventory | Interface control totals | Cut-off |
| BD+1 | Accruals (goods received not invoiced, services, payroll, bonus, utilities) | GL accountants | Accrual schedules | Subledger close |
| BD+2 | FX revaluation; intercompany final match; depreciation and amortisation | GL, intercompany | Rate evidence, schedules | Rates published |
| BD+2 | Tax entries (current and deferred estimates) | Tax | Provision workpaper | Pre-tax ledger |
| BD+3 | Balance-sheet reconciliations (tier 1 and 2) prepared and reviewed | Account owners, reviewers | Signed reconciliations | Entries posted |
| BD+3 | Flux review and explanations | Controller, business partners | Flux file | Draft trial balance |
| BD+4 | Consolidation and eliminations; reporting pack draft | Consolidation | Elimination report | Intercompany agreed |
| BD+5 | Sign-off, lock, distribute; events-after-period check up to sign-off | Controller | Lock log, certification | All above |

## 2. Reconciliation risk tiers
| Tier | Typical accounts | Frequency | Review |
| --- | --- | --- | --- |
| 1 - high | Cash, AR and AP control, intercompany, suspense/clearing, revenue-related (deferred revenue, contract assets), judgemental reserves, tax payable | Monthly | Independent reviewer, due BD+3 |
| 2 - medium | Prepaids, accrued liabilities, inventory, fixed assets, payroll liabilities | Monthly or quarterly per policy | Independent reviewer |
| 3 - low | Low-activity, low-balance accounts | Quarterly with monthly flux check | Reviewer may sample |

Escalate any tier-3 account whose balance or activity crosses the review threshold to tier 1 for that period.

## 3. Reconciliation procedure
1. Pull the ledger balance at the locked cut-off with report parameters.
2. Obtain independent support: bank statement, subledger aging, third-party confirmation, asset register, roll-forward (opening + additions - releases = closing).
3. List reconciling items with origin date, amount, description, owner and planned clearance date.
4. Unexplained difference must be zero; if not, escalate - never post a plug to suspense.
5. Age reconciling items (0-30, 31-60, 61-90, >90 days). Items beyond the policy limit need a correcting or write-off journal proposal with approval.
6. Reviewer checks support independently (re-pulls one source), challenges stale items, and signs with date.

### Bank reconciliation worked example
| Book side | Amount | Bank side | Amount |
| --- | --- | --- | --- |
| Ledger balance | 152,400 | Statement balance | 158,915 |
| Less bank fees not yet booked | -85 | Less outstanding cheques/payments | -9,060 |
| Add interest credited not yet booked | +40 | Add deposits in transit | +2,500 |
| Adjusted book balance | 152,355 | Adjusted bank balance | 152,355 |

The fees and interest require journals; outstanding items should clear in the next statement or be investigated (stale cheques, failed payments). Payments outstanding beyond the policy period may need reissue or unclaimed-property handling, which is jurisdiction-specific; confirm locally.

## 4. Accruals and deferrals
| Item | Evidence for amount | Entry pattern | Reversal |
| --- | --- | --- | --- |
| Goods received not invoiced | Receipt quantity x PO price, from the receiving subledger or GR/IR clearing | Dr expense/inventory, Cr accrued liabilities | Auto-reverse, or cleared by invoice match in GR/IR |
| Services received not invoiced | Contract rate x days or milestones achieved; owner confirmation | Dr expense, Cr accrued liabilities | Auto-reverse |
| Payroll and bonus | Days worked since last payroll; bonus plan formula and performance estimate | Dr payroll expense, Cr accrued payroll | Auto-reverse (payroll); true-up (bonus) |
| Prepaid expense | Invoice and service period | Dr prepaid, Cr AP; then monthly Dr expense, Cr prepaid | Schedule release |
| Deferred revenue | Billing and performance schedule from revenue process | Dr AR/cash, Cr contract liability; release on performance | Schedule release |

Worked example - services accrual: consultant contract at 1,200 per day; 14 days worked in the period, no invoice received. Accrue 16,800 with auto-reversal; when the invoice for 16,800 arrives next period it posts against the reversed accrual, leaving zero net next-period expense for this work. If the invoice is 18,000 because of extra approved days, the 1,200 difference is next-period expense unless material and attributable to this period.

Accrual quality check: compare last period's accruals with the invoices that actually arrived (accrual true-up analysis). Persistent over- or under-accrual indicates a method problem.

## 5. Intercompany procedure
1. Both counterparties record in the transaction currency with the same reference.
2. Match by counterparty pair, reference and amount; tolerance for FX rounding per policy.
3. Typical breaks: timing (one side not yet booked), FX rate differences, disputes, wrong counterparty code, VAT/withholding treatment differences.
4. Resolve before elimination: the side in error corrects; disputes go to the intercompany owner with deadline.
5. Settle balances on schedule; long-outstanding intercompany balances can have tax and transfer-pricing consequences - involve `tax-compliance`.

## 6. FX revaluation
- Monetary items (cash, receivables, payables, loans) in foreign currency are remeasured at the closing rate; differences go to P&L under most frameworks. Non-monetary items at historical cost are generally not remeasured. Hedge accounting and net-investment rules differ; confirm with a qualified reviewer.
- Use one documented rate source and rate time for all entities; store the rate table with the close evidence.
- Worked example: payable USD 10,000 booked at 0.90 (9,000 functional). Closing rate 0.93 gives 9,300; post Dr FX loss 300, Cr payable 300. When settled at 0.92 next period (9,200), reverse or adjust so the realised gain of 100 relative to the remeasured amount is recognised.

## 7. Flux review thresholds
Set thresholds by line type, combining absolute and relative tests, for example: explain if the change exceeds both an absolute amount and a percentage of the prior balance. Thresholds are entity policy, usually set below performance materiality.

Good explanation: driver + quantification + evidence ("Freight up 42k: 3 extra expedited shipments for order 5531 (31k, invoices attached) and 6% carrier rate increase from 1 Oct (11k)"). Poor explanation: "higher activity".

## 8. Journal entry testing
Filter the full journal population (not a sample) for risk attributes, then inspect support for hits:
- Posted after the close date or to a reopened period.
- Posted by senior or unusual users, or by users who do not normally post.
- Round amounts, amounts just below approval thresholds, or unusual account combinations (for example revenue debited against a cash or suspense credit).
- Weekend or holiday posting; blank or generic descriptions.
- Entries reversing just after period end (possible window dressing).

## 9. Lock and reopen control
- Lock sequence: subledgers, then ledger, then consolidation.
- Reopen only with documented request, reason, approver above the requester and a time limit; log entries posted during reopen and re-lock. Review reopen logs monthly.
