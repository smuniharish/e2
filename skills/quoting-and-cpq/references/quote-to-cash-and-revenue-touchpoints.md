# Quote-to-cash and revenue touchpoints

This reference defines what an accepted quote must carry downstream and which commercial facts must be routed to accounting. Accounting outcomes depend on the applicable framework (for example IFRS 15 or ASC 606), entity policy and facts; the examples show the data needed, not conclusions.

## 1. Quote-to-order field mapping

| Quote field | Order or contract field | Billing field | Revenue accounting use |
|---|---|---|---|
| Quote id, version | Source quote reference | Source order reference | Audit trail |
| Sold-to legal entity, bill-to, ship-to | Customer and addresses | Bill-to account | Customer identity |
| Selling entity | Contracting entity | Invoicing entity | Entity for revenue |
| Currency | Contract currency | Invoice currency | Functional currency translation |
| Line SKU, quantity, unit of measure | Order lines | Charge lines | Identify goods and services promised |
| List price, discounts, net price per line | Line pricing | Charge amounts | Price allocation input |
| Start, end, term, billing frequency | Service dates | Billing schedule | Timing of transfer |
| Ramps, free periods | Period schedule | Billing schedule | Transaction price and timing |
| Usage rates, minimums, overage | Usage terms | Rating rules | Variable consideration |
| Options (renewal price caps, future purchase discounts) | Option terms | n/a until exercised | Possible material right |
| Non-standard terms (acceptance, termination, service credits) | Structured clauses | Credit rules | Contract existence, variable consideration |
| Approval record and flags | Attached | n/a | Evidence of review |

Rule: every field is copied by integration from the accepted quote version. If a field must change after acceptance, raise an amendment quote, not an order edit.

## 2. Revenue-recognition flags

| Flag | Trigger on the quote | Why accounting needs to see it |
|---|---|---|
| Multi-element bundle | More than one product type (for example licence, hardware, services, support) | Distinct performance obligations and allocation |
| Concentrated discount | Discount on one line much deeper than on others in the bundle | Discount allocation may differ from proportional only with observable evidence |
| Free or reduced periods | Price zero or reduced for some periods | Transaction price spread and timing |
| Future discount option | Renewal or additional-purchase price below the normal discount range for that customer class | Possible material right that defers revenue |
| Variable fees | Usage, success fees, rebates, penalties, service credits | Estimate and constraint of variable consideration |
| Acceptance or trial clause | Customer acceptance condition, trial, termination for convenience | Contract existence and term |
| Amendment to live contract | Quote linked to an existing contract | Contract modification treatment |
| Related contracts | Several quotes for one customer negotiated together | Possible contract combination |
| Payment terms beyond policy | Long deferral or prepayment | Possible significant financing component |
| Bill-and-hold, consignment, principal vs agent | Delivery or third-party product arrangements | Control transfer and gross vs net |

## 3. Worked examples (illustrative, accounting to confirm)

### A. Bundle allocation on relative standalone selling price
```
item             SSP       share     allocated (bundle price 80,000)
licence          60,000    60%       48,000
implementation   30,000    30%       24,000
support          10,000    10%        8,000
total           100,000   100%       80,000
```
CPQ contribution: capture SSP or the list price evidence for each line, the line-level discounts and delivery dates. Without line data, allocation must be reconstructed later at higher risk.

### B. Amendment that adds distinct items at standalone price
```
original: 100 seats for 12 months at 120 per seat per year
month 6: customer adds 20 seats for the remaining 6 months at 60 per seat (the prorated standalone price)
```
Added seats are distinct and priced at standalone selling price, so this modification may be treated as a separate contract. Record: added items, their pricing basis and the standalone price evidence.

### C. Amendment at a discount to standalone price
```
same as B, but the 20 seats are priced at 40 per seat for the remaining term to win the add-on
```
Pricing no longer reflects standalone price; the modification may need to be combined with the remaining original contract. Record the discount reason and route to accounting before booking.

### D. Renewal option below normal discount range
```
year-1 price 100,000 with a contractual right to renew at 50,000 when renewals in this class are normally discounted 0-10%
```
The option may give the customer a material right, deferring part of year-1 revenue. Record option terms and the evidence of the normal discount range for the customer class.

## 4. Order acceptance checks (order management)

1. Signed document matches accepted quote version (automated comparison where possible).
2. All revenue-recognition flags have a recorded accounting review outcome.
3. Customer master data complete: legal entity, addresses, tax identifiers where required, billing contact.
4. Credit check outcome within policy or approved.
5. Provisioning and delivery owners assigned; dates feasible.
6. Billing schedule generated from order; first invoice previewed and compared with the quote's first-period amount.

Reject with a reason code if any check fails; track rejection reasons to fix upstream causes.

## 5. Reconciliation checks

| Check | Frequency | Tolerance |
|---|---|---|
| Accepted quotes vs orders created (count and value) | Daily | Zero unexplained differences |
| Order lines vs billing charges (quantity, price, dates) | Weekly | Zero |
| First invoice vs quote first-period amount (pre-tax) | Per order | Rounding only |
| Bookings vs signed contracts | Monthly | Explained differences only |
| Amendment quotes vs contract modifications logged in revenue system | Monthly | Zero unlogged amendments |

## 6. Controls summary

| Risk | Control | Evidence |
|---|---|---|
| Unapproved discount | System-enforced approval routing, no override without logged exception | Approval log |
| Self-approval | Role-based rule preventing owner approval | Access configuration review |
| Side letters or verbal promises | Policy, template locks, attestation at booking, periodic review of correspondence for high-value deals | Attestation, review notes |
| Price book tampering | Restricted admin role, change tickets, peer review | Change log |
| Re-keyed orders | Integration from accepted quote; reconciliation | Reconciliation reports |
| Missed accounting review | Mandatory flag-driven step before booking | Review record |

Report control exceptions monthly to finance and sales leadership; repeated exceptions indicate a design problem, not only a compliance one.
