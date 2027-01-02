# AP control matrix

Process-specific rows for procure-to-pay, using the control-matrix structure from `finance-accounting`. Tailor owners, thresholds and frequencies to the entity.

## 1. Risk-control matrix
| ID | Risk | Assertion | Control | Type | Evidence |
| --- | --- | --- | --- | --- | --- |
| AP-01 | Fictitious or impersonated supplier created | Occurrence | New supplier requires requester, independent master-data team creation, identity and tax-registration validation, sanctions screening, second-person approval | Preventive manual + automated | Onboarding checklist, screening result, approval log |
| AP-02 | Bank details diverted | Occurrence | Change only via controlled form; call-back to a number already on file; second approver; payments held for the cooling-off period defined in policy; confirmation sent to previous contact | Preventive manual | Call-back log, change log, hold report |
| AP-03 | Duplicate invoice paid | Occurrence | System block on supplier + normalised invoice number; periodic fuzzy duplicate report | Preventive automated + detective | Configuration evidence, reviewed report |
| AP-04 | Price or quantity overbilled | Accuracy | Line-level match to PO and receipt within tolerance; blocks routed to buyer/receiver | Preventive automated | Match exception log |
| AP-05 | Unapproved spend | Occurrence | Workflow approval per delegation of authority; approver cannot be invoice processor or payment releaser | Preventive automated | Workflow log, SoD report |
| AP-06 | Liability recorded in wrong period | Cut-off, completeness | GR/IR reconciliation, accrual of receipts not invoiced, review of invoices received after period end | Detective manual | Reconciliation, accrual schedule |
| AP-07 | Payment file altered | Occurrence, accuracy | File generated from approved proposal; integrity check (hash or signed file); dual release in bank channel | Preventive automated | Proposal vs file vs bank totals |
| AP-08 | Payment to sanctioned party | Compliance | Screening of payees at onboarding and before each run | Preventive automated | Screening log, hit dispositions |
| AP-09 | Supplier statement differences ignored | Completeness | Monthly reconciliation of statements for key suppliers | Detective manual | Signed reconciliations |
| AP-10 | Debit balances and unused credits lost | Valuation | Monthly review of debit balances; recovery or offset | Detective manual | Debit-balance report |
| AP-11 | Dormant supplier reactivated for fraud | Occurrence | Block suppliers inactive beyond policy period; reactivation treated as new supplier | Preventive automated | Dormancy report |

## 2. Supplier master-data procedure
1. Request from a business requester with justification; procurement confirms need.
2. Collect legal name, registration number, tax identifiers, address, contacts and bank details on a controlled form (portal preferred over email attachments).
3. Validate identity and tax registration against official registries where available (jurisdiction-specific; confirm locally).
4. Verify bank account ownership independently: bank letter, account-name verification service where the payment scheme offers one, or a test payment confirmed by a known contact. Never use contact details supplied in the same message as the change.
5. Screen against applicable sanctions and restricted-party lists; disposition hits with compliance.
6. Check for duplicates: same tax ID, bank account, address or phone already on file - and match against the employee master (shared bank account or address is a red flag).
7. Second-person approval of creation or change; log before/after values.
8. Review master-data change logs monthly; recertify active suppliers annually; block dormant ones.

## 3. Match tolerance design
| Parameter | Design consideration |
| --- | --- |
| Price tolerance | Combine a percentage and an absolute cap, so both small high-volume and large invoices are protected |
| Quantity tolerance | Usually zero over-receipt for discrete goods; small tolerance for bulk materials measured by weight or volume |
| Freight and surcharges | Match to contract terms; unplanned charges route to buyer |
| Currency | Match in transaction currency, not after conversion |
| Monitoring | Track value accepted within tolerance per supplier; a supplier consistently billing at the top of tolerance is overbilling |

## 4. Payment run checklist
1. Freeze the proposal date and due-date horizon; include discount-eligible invoices whose discount yield clears the hurdle rate.
2. Exclude blocked, disputed, on-hold and recently changed-bank-detail invoices pending verification.
3. Screen payees; review the run for new payees, large amounts, round amounts and payments to personal accounts.
4. Approver reviews the proposal with support for exceptions; approver differs from the preparer.
5. Generate the file from the system; record file total, count and integrity value.
6. Transmit through the bank channel; two authorised signatories release within the bank's mandate limits.
7. Reconcile bank acknowledgement and status reports to file totals; investigate rejections and returns; never re-send a rejected file without confirming the original did not settle.
8. Post payments and clear the AP items; send remittance advice.

## 5. Withholding and supplier reporting
Some jurisdictions require tax withholding on certain supplier payments or annual information returns on payments to certain suppliers. Rules, rates, thresholds and forms are jurisdiction-specific; confirm locally and configure through `tax-compliance` with qualified review.

## 6. KPI formulas
| KPI | Formula |
| --- | --- |
| First-pass match rate | Invoices matched without manual intervention / invoices processed |
| Invoice cycle time | Approval or posting date - receipt date (median and 90th percentile) |
| On-time payment rate | Invoices paid on or before due date / invoices paid |
| Discount capture | Discounts taken / discounts available |
| DPO | Average AP / purchases (or COGS) x days in period |
| Duplicate payment rate | Value of duplicates identified / value paid |
| Exception aging | Blocked invoices by age bucket |

Worked DPO example: average AP 1,800,000; period purchases 5,400,000 over 90 days -> 1,800,000 / 5,400,000 x 90 = 30 days.

## 7. Supplier finance arrangements
When the buyer uses a funder to pay suppliers early (reverse factoring), capture: terms of the arrangement, payable amounts under it, the amounts already paid by the funder, and the range of payment due dates compared with ordinary payables. These feed liquidity analysis and, under IFRS Accounting Standards, the supplier finance disclosures added to IAS 7 and IFRS 7 by amendments effective for annual periods beginning on or after 1 January 2024; whether the liability remains a trade payable is an accounting judgement for qualified review.
Freshness: check current disclosure requirements under the applicable framework; last reviewed 2026-12.
