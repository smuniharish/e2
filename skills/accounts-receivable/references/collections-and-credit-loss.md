# Collections and credit loss

Operational depth for `accounts-receivable`: cash application, collections, disputes, credit-loss allowance and KPIs. Thresholds and cadences below are design examples to adapt, not norms.

## 1. Cash-application matching hierarchy
Apply rules in order; stop at the first confident match and record which rule matched.

| Rank | Rule | Confidence | Action |
| --- | --- | --- | --- |
| 1 | Virtual account or unique payment reference maps to one invoice | High | Auto-apply |
| 2 | Structured remittance lists invoice numbers whose total equals the receipt | High | Auto-apply |
| 3 | Invoice number found in bank narrative, amount equals open item | High | Auto-apply |
| 4 | Customer identified (payer account on file), amount equals a single open item | Medium | Auto-apply with review sample |
| 5 | Customer identified, amount equals a combination of open items | Medium | Suggest; analyst confirms |
| 6 | Customer identified, amount differs (short or over payment) | Low | Apply to identified invoices, create deduction or on-account item |
| 7 | Payer unknown | None | Unapplied; research queue |

Controls: the person applying cash does not handle receipts or issue credit notes; auto-match rules are change-controlled; a weekly sample of rule-4 matches is reviewed; unapplied cash is aged with targets (for example cleared within 5 business days) and escalated thereafter.

Lapping check: compare the receipt date on the bank statement with the posting date to the customer; consistent delays for particular customers, or credit notes issued to customers whose receipts were posted late, warrant investigation.

## 2. Collections strategy by segment
| Segment | Definition (example) | Cadence |
| --- | --- | --- |
| Strategic | Top accounts by revenue | Pre-due courtesy contact by account owner; personal follow-up at +5 days; joint escalation with account manager |
| High risk | Weak credit score or history of late payment | Reminder at -5 days; call at +1; credit hold review at +15; formal notice at +30 |
| Standard | Remainder, business customers | Automated reminders at -3, +3, +15; call at +20; formal notice at +45 |
| Low value | Small balances | Automated reminders only; batched referral at +60 |
| Consumer | Individuals | Follow consumer-protection and collection-conduct rules; hardship options; no contact outside permitted times (jurisdiction-specific; confirm locally) |

Each contact records date, channel, person, outcome and next action. A promise to pay records amount and date; a broken promise escalates one step. Late-payment interest or fees are charged only where the contract and applicable law allow (jurisdiction-specific; confirm locally).

Escalation ladder: reminder -> call -> account-manager involvement -> credit hold (with sales informed) -> formal demand -> external agency or legal action with legal approval. Write-off only after the ladder or a documented reason (insolvency, uneconomic to pursue).

## 3. Dispute and deduction codes
| Code | Meaning | Owner | Resolution |
| --- | --- | --- | --- |
| PRC | Price differs from contract | Billing / sales | Credit note or evidence to customer |
| QTY | Quantity or service not received | Fulfilment | Proof of delivery or credit |
| DMG | Damaged or defective goods | Quality | Return authorisation, credit |
| PRM | Promotion or rebate claim | Sales | Validate against agreement |
| TAX | Tax treatment disputed | Tax | Review with `tax-compliance` |
| PO | Missing or wrong PO reference | Billing | Reissue invoice with PO |
| DUP | Customer claims duplicate billing | Billing | Confirm and credit if valid |
| UNK | Short payment without reason | AR | Request explanation within target days |

Track value and count by code monthly; recurring codes are root-cause items for billing, fulfilment or contract teams. Resolution of a dispute is either a credit note approved under authority or documented rejection sent to the customer.

## 4. Credit limit setting
Inputs: financial statements or credit-agency data, payment history, requested exposure, margin on the business and security available (guarantees, deposits, letters of credit, credit insurance). A simple approach: risk grade from score and history; limit = expected monthly sales x (terms days + buffer days) / 30, capped by the risk grade's maximum. Example: monthly sales 60,000, terms 30 days, buffer 15 days -> 60,000 x 45 / 30 = 90,000 before cap. Review limits annually and on triggers (late payments, adverse news, limit breaches).

## 5. Credit-loss allowance procedure (provision-matrix approach)
1. Segment receivables with similar loss patterns (customer type, region, product, rating).
2. Build historical loss rates per aging bucket from a migration analysis over enough periods to cover a cycle: the share of balances in each bucket that were ultimately written off.
3. Adjust historical rates for current conditions and reasonable, supportable forward-looking information (for example macroeconomic indicators linked to defaults); document the link and the size of the overlay.
4. Apply rates to current bucket balances; assess large, credit-impaired or disputed balances individually and exclude them from the matrix to avoid double counting.
5. Reconcile the roll-forward: opening allowance + charge - write-offs + recoveries (if credited to the allowance per policy) = closing allowance.
6. Back-test: compare prior-period allowance with actual losses that emerged; explain material differences.
7. Submit the calculation, assumptions and back-test for controller review; material judgements go to qualified accounting review.

Worked matrix (illustrative rates):

| Bucket | Balance | Rate | Allowance |
| --- | ---: | ---: | ---: |
| Current | 800,000 | 0.5% | 4,000 |
| 1-30 days | 250,000 | 2% | 5,000 |
| 31-60 days | 90,000 | 6% | 5,400 |
| 61-90 days | 40,000 | 15% | 6,000 |
| Over 90 days | 20,000 | 50% | 10,000 |
| Total | 1,200,000 | 2.53% | 30,400 |

Under IFRS-based reporting, the simplified approach requires lifetime expected losses for trade receivables and contract assets without a significant financing component; other frameworks differ (for example incurred-loss or different expected-loss models). Confirm the applicable framework and policy; this procedure supports, but does not replace, the accounting judgement.

## 6. KPI formulas and worked numbers
Inputs: opening AR 1,100,000; quarterly credit sales 3,000,000 (monthly 950,000, 1,000,000, 1,050,000, oldest first); closing AR 1,200,000 of which current 800,000; 90 days.

| KPI | Formula | Result |
| --- | --- | ---: |
| DSO (simple) | Closing AR / credit sales x days | 36.0 days |
| Countback DSO | Latest month 1,050,000 covers 30 days; remaining 150,000 / 1,000,000 x 30 = 4.5 | 34.5 days |
| Best possible DSO | Current AR / credit sales x days | 24.0 days |
| Average days delinquent | DSO - best possible DSO | 12.0 days |
| CEI | (Opening + sales - closing AR) / (opening + sales - closing current AR) x 100 | 87.9% |
| Percent past due | Past-due AR / total AR | 33.3% |

Also track unapplied cash as a percentage of receipts, auto-match rate, dispute count and value by age, promise-to-pay kept rate and write-offs as a percentage of sales. Report trends, not single points, and state the aging basis.

## 7. Refunds and credit balances
Refund only to the original payment instrument or to details verified through a known contact with second approval. Review credit balances monthly; old unclaimed balances may be subject to escheat or unclaimed-property rules (jurisdiction-specific; confirm locally).
