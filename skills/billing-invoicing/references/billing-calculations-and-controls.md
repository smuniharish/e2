# Billing calculations and controls

Depth for `billing-invoicing`: tested rating code, worked examples, credit-note procedure, invoice data checklist, e-invoicing notes and KPIs. Use exact decimal arithmetic for money; never binary floating point.

## 1. Tiered pricing and proration (tested)

```python
from decimal import Decimal, ROUND_HALF_UP

CENT = Decimal("0.01")
TIERS = [(Decimal(1000), Decimal("0.10")), (Decimal(10000), Decimal("0.08")), (None, Decimal("0.05"))]


def graduated(units: Decimal) -> Decimal:
    """Each tier's rate applies only to the units inside that tier."""
    total, floor = Decimal(0), Decimal(0)
    for ceiling, rate in TIERS:
        top = units if ceiling is None else min(units, ceiling)
        if top > floor:
            total += (top - floor) * rate
        if ceiling is None or units <= ceiling:
            break
        floor = ceiling
    return total.quantize(CENT, ROUND_HALF_UP)


def volume(units: Decimal) -> Decimal:
    """The rate of the tier reached applies to all units."""
    for ceiling, rate in TIERS:
        if ceiling is None or units <= ceiling:
            return (units * rate).quantize(CENT, ROUND_HALF_UP)


def prorate(monthly_fee: Decimal, days_used: int, days_in_period: int) -> Decimal:
    return (monthly_fee * days_used / days_in_period).quantize(CENT, ROUND_HALF_UP)
```

Results for the tier table above (0-1,000 at 0.10; 1,001-10,000 at 0.08; above 10,000 at 0.05):

| Units | Graduated | Volume |
| ---: | ---: | ---: |
| 800 | 80.00 | 80.00 |
| 1,000 | 100.00 | 100.00 |
| 5,000 | 420.00 | 400.00 |
| 12,500 | 945.00 | 625.00 |

Volume pricing creates cliffs: 10,000 units cost 800.00 but 10,001 cost 500.05. Contracts using volume pricing sometimes accept this deliberately; confirm before "fixing" it. Test every tier boundary (exactly at the ceiling and one unit above) whenever tiers change.

Proration: moving from a 100 to a 250 monthly plan with 19 of 30 days left gives credit `prorate(100, 19, 30)` = 63.33, charge `prorate(250, 19, 30)` = 158.33, net 95.00. Rounding per line, half up; document whether the period basis is calendar days in the month, a fixed 30 days or seconds.

## 2. Relative stand-alone selling price allocation (tested)

```python
from decimal import Decimal, ROUND_HALF_UP

CENT = Decimal("0.01")


def allocate(price: Decimal, ssp: dict) -> dict:
    """Allocate a bundle price by relative stand-alone selling price; the last line absorbs rounding."""
    total_ssp = sum(ssp.values())
    keys = list(ssp)
    out, running = {}, Decimal(0)
    for k in keys[:-1]:
        out[k] = (price * ssp[k] / total_ssp).quantize(CENT, ROUND_HALF_UP)
        running += out[k]
    out[keys[-1]] = price - running
    return out
```

A 1,200 bundle with stand-alone selling prices 800 / 400 / 200 allocates 685.71 / 342.86 / 171.43. This supports the revenue team; the identification of performance obligations, estimation of stand-alone selling prices and treatment of discounts and variable consideration are accounting judgements for qualified review.

## 3. Invoice data checklist
Legal content varies by jurisdiction (jurisdiction-specific; confirm locally); a typical superset:

| Group | Fields |
| --- | --- |
| Identification | Unique sequential invoice number, issue date, supply or service period, document type (invoice, credit note) |
| Seller | Legal name, address, tax registration number, company registration where required |
| Buyer | Legal name, address, tax registration number (for business-to-business and reverse charge) |
| Reference | Contract, order, buyer PO, original invoice for credit notes |
| Lines | Description, quantity, unit, unit price, discount, net amount, tax category and rate per line |
| Totals | Net total, tax by rate, gross total, currency; tax amount in local currency where required |
| Tax notes | Exemption or reverse-charge wording where applicable |
| Payment | Due date, terms, payment reference, bank details (from master data, never free text) |

Bank details printed on invoices come from the controlled master and are protected from editing in templates; customers should be told how bank-detail changes are communicated, to reduce invoice-redirection fraud.

## 4. Credit note and rebill procedure
1. Raise a credit request with reason code (price, quantity, duplicate, tax, goodwill, contract change) and evidence.
2. Approve within authority limits; the requester cannot be the approver; goodwill credits need commercial approval.
3. Issue the credit note referencing the original invoice number and date; amounts and tax mirror the original lines being reversed.
4. Issue a corrected invoice where needed, referencing the credit note.
5. Inform `accounts-receivable` to apply the credit to the original item, not to unrelated invoices.
6. Flag to the revenue team when the credit changes transaction price or relates to a prior period.
7. Review credit notes monthly by reason, customer and requester; spikes indicate configuration errors or misuse.

## 5. Pre-bill review checks
- Run total vs prior run and vs expected contract value; explain variances above an agreed threshold.
- Count of invoices vs active billable subscriptions and accepted milestones.
- Invoices with zero, negative or unusually large amounts.
- Customers missing tax registration where business-to-business treatment is applied.
- Usage spikes or drops beyond a factor agreed with the product owner.
- Currency and exchange-rate source for foreign-currency invoices.
- Duplicate check: same customer, period and charge already billed.

## 6. E-invoicing notes
- Structured e-invoices carry the same legal content as paper ones in a defined syntax; validation rules reject missing or inconsistent fields.
- Models: post-audit exchange (buyer and seller exchange directly or via a network, the tax authority audits later) and clearance (the platform validates or registers the invoice before it is legally valid). Some regimes also require real-time reporting of invoice data.
- Example (jurisdiction-specific; confirm locally): in the EU a European standard defines the semantic data model of the core elements of an electronic invoice, with permitted syntaxes, and public bodies must be able to receive invoices conforming to it. A revised part 1 of that standard was published in 2026 while the earlier version remains usable during migration. Freshness: e-invoicing mandates, formats and timelines change frequently; last reviewed 2026-12.
- Store issued e-invoices in original format for the legal retention period; keep validation and acknowledgement responses.

## 7. Revenue handoff and reconciliation
Each close, reconcile:

| From | To | Check |
| --- | --- | --- |
| Billing run totals | AR postings | Equal by currency and entity |
| Contracts and orders | Billing schedule | Every active contract has a schedule; none billed after end |
| Billings | Revenue + change in contract liabilities - change in contract assets | Explains the difference between billed and recognised amounts |
| Usage source | Rated lines | Record counts and totals agree within the agreed tolerance |

## 8. KPIs
| KPI | Formula |
| --- | --- |
| On-time billing rate | Invoices issued by scheduled date / invoices due to be issued |
| Invoice accuracy | 1 - (invoices credited or disputed for billing error / invoices issued) |
| Credit-note rate | Credit-note value / billed value |
| Dispute rate | Disputed invoices / invoices issued |
| Unbilled revenue aging | Delivered but unbilled value by age bucket |
| E-invoice rejection rate | Rejected / submitted |
