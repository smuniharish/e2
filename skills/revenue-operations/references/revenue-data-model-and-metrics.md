# Revenue data model and metrics

Use this reference to define lifecycle data, write metric formulas that finance accepts and reconcile commercial data to billing and revenue. Inclusion policies shown are examples; each organisation must decide and document its own with finance.

## 1. Lifecycle object chain and keys

| Step | Object (system of record) | Created from | Carries keys | Typical defects |
|---|---|---|---|---|
| Interest | Lead (marketing automation or CRM) | Form, list, event | Campaign id, source | Duplicate leads, missing consent |
| Qualification | Contact and account (CRM) | Lead conversion | Lead id, account id | Duplicate accounts, wrong parent |
| Buying decision | Opportunity (CRM) | Account | Account id, owner, territory | Amount typed, not priced |
| Offer | Quote (CPQ) | Opportunity | Opportunity id, price book version | Multiple primary quotes |
| Commitment | Contract or order (CPQ, CLM or ERP) | Accepted quote | Quote id, contract id | Re-keyed terms |
| Entitlement | Subscription or performance obligations (billing or ERP) | Order | Contract id, line ids | Start dates differ from contract |
| Invoice | Invoice (billing or ERP) | Billing schedule | Subscription id, customer bill-to id | Wrong entity, currency or tax |
| Cash | Payment (ERP, bank) | Invoice | Invoice id | Unapplied cash |
| Renewal or expansion | Renewal opportunity (CRM) | Subscription end date | Subscription id | Created late or not at all |

Rules:
- Each downstream record stores the upstream key. A record without its upstream key is an orphan and appears on a weekly exception report.
- Customer identity: maintain a mapping between CRM account id, billing customer id and product tenant or workspace id. One owner maintains the mapping and merges.
- Never allow amounts to be re-entered downstream; quantities, prices, dates and terms flow by integration from the accepted quote.

## 2. Definition register entry (template)

```
metric:          Net revenue retention (NRR)
formula:         (start ARR of cohort + expansion - contraction - churn) / start ARR of cohort
cohort:          customers with ARR > 0 on the first day of the period
period:          trailing 12 months, measured monthly
inclusions:      recurring subscription fees net of recurring discounts; committed minimum usage
exclusions:      one-time services, uncommitted usage, taxes, credits for service failures (shown separately)
currency:        constant currency at budget rates; reported-currency version shown separately
source fields:   billing subscription lines (amount, start, end, currency); customer mapping table
owner:           finance (definition); RevOps (calculation)
version:         3, effective 2026-01-01, approved by CFO delegate
```

## 3. Metric formulas with worked numbers

### Recurring revenue movements (one month, thousands)
```
opening ARR                         50,000
+ new customers                      1,200
+ expansion                            900
- contraction                         -300
- churn                               -600
closing ARR                         51,200
```
Check: 50,000 + 1,200 + 900 - 300 - 600 = 51,200. The movement schedule must tie to the billing system's subscription changes for the month; unexplained differences are investigated before publication.

### Retention
```
cohort start ARR 10,000; expansion 1,500; contraction 400; churn 800
GRR = (10,000 - 400 - 800) / 10,000         = 0.88
NRR = (10,000 + 1,500 - 400 - 800) / 10,000 = 1.03
logo churn = customers lost / customers at start (report alongside value measures)
```

### Funnel conversion (cohort-based)
```
conversion(stage A -> B) = records that entered A in window and later reached B / records that entered A in window
```
Use entry-date cohorts with a fixed maturation window rather than dividing this month's B by this month's A, which mixes cohorts and misleads when volumes change.

### Bookings, billings, revenue reconciliation (single contract)
```
contract: 3 years, 120k per year, billed annually in advance
bookings (TCV)    360k at signature
billings          120k in month 1, 13 and 25
revenue           10k per month if accounting confirms a single over-time obligation
deferred revenue  110k after month 1; 0 after month 12 before next invoice
```

## 4. Revenue-recognition touchpoints to flag

Commercial teams do not decide accounting, but they create the facts. Flag these on the quote or order and route to accounting review before booking:

| Commercial feature | Why it matters | Data to capture |
|---|---|---|
| Bundles of licences, hardware, services, support | Separate performance obligations and price allocation | Line-level standalone list prices, discounts, delivery dates |
| Discounts concentrated on one item | Allocation of discount may not be proportional only with observable evidence | Rationale and evidence |
| Free months, ramps, holidays | Transaction price and timing | Schedule per period |
| Options to buy more at a deep discount or renew cheaply | Possible material right | Option price vs normal discount range |
| Usage, rebates, credits, penalties, refunds | Variable consideration | Formula and caps |
| Acceptance clauses, termination for convenience | Contract existence and term | Clause text and dates |
| Mid-term changes in scope or price | Contract modification treatment | Original and new terms, pricing of added items |
| Multiple contracts with one customer near the same time | Possible combination | Linked contract ids, negotiation context |

The applicable framework (for example IFRS 15 or ASC 606) and entity policy determine the treatment; RevOps ensures the data exists and the review happens.

## 5. Monthly reconciliation procedure

1. Extract closed-won opportunities for the month with booking amounts and contract ids.
2. Match to signed contracts in the contract system: count, amount and dates. List unmatched both ways.
3. Match contracts to billing subscriptions or schedules: line ids, quantities, prices, start and end dates.
4. Agree billing to the general ledger: billings, recognised revenue and change in deferred revenue (with accounting).
5. Recompute ARR movements from subscription changes and compare with the published movement schedule.
6. Log each difference with cause (timing, definition, data error, integration failure), owner and fix date; trend differences by cause.

## 6. Data quality controls specific to RevOps

| Control | Frequency | Pass condition |
|---|---|---|
| Orphan report (records missing upstream key) | Weekly | Zero orphans older than 5 business days |
| Customer mapping completeness | Monthly | Every active billing customer maps to one CRM account |
| Renewal opportunity creation | Weekly | Every subscription ending within the renewal window has an open renewal opportunity |
| Duplicate customer check | Monthly | Suspected duplicates reviewed by data steward |
| Integration failure queue | Daily | Failed messages triaged within agreed time |

Targets such as five business days are examples; set them from the business impact of delay.
