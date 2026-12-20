# Bank and payment controls

Depth for `treasury-cash-management`: bank account governance, payment control matrix, structured message types, bank reconciliation and fraud response.

## 1. Bank account governance
- Keep a single inventory: entity, bank, account identifier (masked in reports), currency, purpose, connectivity, signatories and mandate limits, portal users, opening date, last review.
- Open, close or change mandates only with the approval defined in the authority matrix (often board or delegated committee); file the resolution with the bank documents.
- Review quarterly: signatories and portal users vs current employees and roles; dormant accounts; fees vs agreed tariff.
- Remove leavers from mandates and portals as part of offboarding, with confirmation from the bank.
- Prefer fewer accounts: each account adds fraud surface, reconciliation work and fees.

## 2. Payment control matrix
| ID | Risk | Control |
| --- | --- | --- |
| PY-01 | Unauthorised payment | Payments originate from approved AP, payroll or treasury systems; two authorised users release within mandate limits |
| PY-02 | File tampering between system and bank | Direct, secured connectivity; files not stored in editable shared folders; integrity check (signature or hash) and control totals compared at release |
| PY-03 | Bank detail fraud | Changes verified out of band; cooling-off period; new-payee reports reviewed before release |
| PY-04 | Business email compromise | Policy that no payment is made on email instruction alone; urgent or secret requests trigger verification |
| PY-05 | Sanctions breach | Payee and bank screening before release; hit disposition by compliance |
| PY-06 | Excess portal privileges | Role-based access; no single user can create and release; quarterly review |
| PY-07 | Duplicate payment | Unique file IDs; status messages checked before resending |
| PY-08 | Manual or urgent payments | Restricted users, higher approval, after-the-fact review of all manual payments |
| PY-09 | Unreconciled cash | Daily statement import; reconciliation with aged reconciling items |

## 3. Structured message types
Most banks support an international financial-messaging standard with XML message definitions. Commonly used customer-bank messages:

| Purpose | Message | Use |
| --- | --- | --- |
| Credit transfer initiation | pain.001 (customer credit transfer initiation) | Supplier, payroll and treasury payments |
| Payment status | pain.002 (customer payment status report) | Acceptance, rejection and reasons per file or transaction |
| Direct debit initiation | pain.008 (customer direct debit initiation) | Collecting from customers under mandates |
| Intraday account report | camt.052 (bank-to-customer account report) | Intraday balances and movements |
| End-of-day statement | camt.053 (bank-to-customer statement) | Reconciliation and cash application |
| Debit/credit notification | camt.054 (bank-to-customer debit credit notification) | Individual entries, often with remittance detail |
| Remittance advice | remt.001 | Separately sent remittance information |

Each message has numbered versions (for example pain.001.001.13 at last review); banks and payment schemes support specific versions and usage guidelines, so confirm with each bank and test in its environment. Benefits: structured remittance data improves automatic cash application; status reports make rejections visible; consistent statements simplify reconciliation. Freshness: message versions and scheme migration deadlines change; last reviewed 2026-12.

## 4. Bank reconciliation example
| Book side | Amount | Bank side | Amount |
| --- | ---: | --- | ---: |
| Ledger balance | 152,400 | Statement balance | 158,915 |
| Less bank charges not yet booked | -85 | Less outstanding payments | -9,060 |
| Add interest not yet booked | +40 | Add deposits in transit | +2,500 |
| Adjusted book balance | 152,355 | Adjusted bank balance | 152,355 |

Book the charges and interest; check that outstanding payments clear in the next statement; investigate any item older than the policy limit (stale payments, unidentified receipts). A difference left in a suspense account is not a reconciliation.

## 5. Fraud response for a suspected fraudulent payment
1. Contact the sending bank immediately through the known channel and request recall; time is critical.
2. Notify the treasurer, fraud owner and security team; preserve emails, files, logs and approvals.
3. Block the beneficiary details in all systems; check for other payments to the same details.
4. Report to authorities as required (jurisdiction-specific; confirm locally) and inform insurers per policy.
5. Root-cause the control failure and remediate before closing the case.

## 6. Payment-run release checklist
- Control total and count match the approved proposal.
- New or changed payees reviewed and verified.
- Screening complete with hits dispositioned.
- Value date and funding confirmed; no account goes below its limit.
- Two releasers, neither the preparer.
- Status report reviewed after transmission; rejections handled without re-sending blindly.
