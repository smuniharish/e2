# Tax provision and compliance workpapers

Depth for `tax-compliance`. Templates and worked numbers support preparation and review; rates, thresholds, deadlines and treatments are jurisdiction-specific; confirm locally with qualified advisers. Freshness: tax rates and rules change frequently; last reviewed 2026-12.

## 1. Obligation register fields
| Field | Example content |
| --- | --- |
| Entity and jurisdiction | Legal entity, country and sub-national level where relevant |
| Tax type | Corporate income, VAT/GST, sales and use, withholding, employment, customs, excise, digital services, property |
| Registration | Number, effective date, scheme (for example cash or accrual accounting for indirect tax) |
| Obligation | Return, payment, instalment, information return, e-invoice reporting, statutory documentation |
| Frequency and due date | Rule and next date; extension status |
| Internal deadline | Preparation, review and approval dates before the statutory date |
| Owners | Preparer, reviewer, signatory, external adviser |
| Data sources | Ledger accounts, subledgers, payroll, customs declarations |
| Evidence | Submission and payment confirmations, retention period |
| Status and risks | Open issues, notices, audits |

Registration triggers to review monthly: sales into new jurisdictions, remote-sales or marketplace thresholds, employees or dependent agents working abroad, new warehouses or servers, new legal entities, acquisitions.

## 2. Indirect-tax return reconciliation
1. Extract all transactions with a tax code for the period and entity; reconcile the extract total to the ledger tax accounts.
2. Map tax codes to return boxes; confirm that the mapping table is approved and change-controlled.
3. Reconcile each box: ledger output tax vs return output tax; ledger input tax vs return input tax; net payable vs tax control account movement.
4. Explain timing differences (tax point vs posting date, cash-accounting schemes, late invoices) and permanent differences (non-recoverable input tax, partial exemption adjustments).
5. Exception tests: business-to-business sales without customer registration numbers; zero-rated or exempt sales without supporting evidence; reverse-charge purchases missing the self-assessed output tax; input tax claimed without a valid tax invoice; tax rate inconsistent with product code; credit notes without reference to originals.
6. Package: reconciliation, exception resolutions, prior-return comparison, reviewer sign-off.

Illustrative tie-out (single standard rate of 20%, purely an example):

| Item | Ledger | Return |
| --- | ---: | ---: |
| Taxable sales (net) | 2,000,000 | 2,000,000 |
| Output tax | 400,000 | 400,000 |
| Input tax recoverable | 250,000 | 250,000 |
| Net payable | 150,000 | 150,000 |
| Tax control account movement | 150,000 | - |

## 3. Provision workpaper structure
1. **Book profit** before tax by entity, from the trial balance.
2. **Permanent differences**: non-deductible expenses, exempt income.
3. **Temporary differences**: schedule of carrying amounts vs tax bases for each asset and liability with a difference.
4. **Taxable profit and current tax**: book profit +/- adjustments, losses used, credits; at enacted (or substantively enacted) rates.
5. **Deferred tax**: temporary differences x rate expected to apply when they reverse; deferred tax asset recognition assessment (forecast taxable profits, reversing liabilities, time limits on losses).
6. **Uncertain positions**: listed with qualified assessment; measurement per framework.
7. **Roll-forward**: opening tax balances + expense - payments +/- other movements (equity, acquisitions, FX) = closing; agree to the balance sheet.
8. **ETR reconciliation** and disclosure support.

Tested helper:

```python
from decimal import Decimal as D


def deferred_tax(items, rate: D):
    """items: (name, carrying_amount, tax_base, kind) with kind 'asset' or 'liability'.
    Returns (name, temporary difference, deferred tax) where positive = deferred tax liability."""
    out = []
    for name, carrying, base, kind in items:
        diff = carrying - base if kind == "asset" else base - carrying
        out.append((name, diff, (diff * rate).quantize(D("1"))))
    return out
```

With equipment carrying 700,000 vs tax base 550,000 and a warranty provision of 80,000 with a tax base of nil, at 25%: deferred tax liability 37,500, deferred tax asset 20,000 (shown as -20,000), net liability 17,500, before any recognition test on the asset. Offsetting assets and liabilities in the balance sheet has its own conditions under the applicable framework.

## 4. ETR reconciliation template
| Line | Amount | Rate effect |
| --- | ---: | ---: |
| Profit before tax | 1,000,000 | |
| Tax at statutory rate 25% | 250,000 | 25.0% |
| Non-deductible expenses | 10,000 | 1.0% |
| Exempt income | -5,000 | -0.5% |
| Prior-year adjustment | 3,000 | 0.3% |
| Tax expense | 258,000 | 25.8% |

Further typical lines: foreign rate differences, unrecognised losses, rate changes, credits and incentives, uncertain positions, minimum-tax top-ups. Each line ties to a computation; an unexplained residual line is a review flag. Global minimum-tax regimes add separate computations and data needs (jurisdiction-specific; confirm locally).

## 5. Transfer-pricing evidence checklist
- Intercompany transaction inventory: parties, nature (goods, services, royalties, financing, cost sharing), volumes and amounts.
- Signed agreements in force, matching actual conduct.
- Functional analysis inputs: functions performed, assets used, risks assumed and controlled by each party.
- Method selection rationale and benchmarking studies from qualified advisers; refresh cycle.
- Year-end true-up calculations and approvals; invoices issued; consistency with customs values and indirect-tax treatment.
- Intercompany balances reconciled between counterparties and settled per agreement.
- Documentation files required by each jurisdiction and their deadlines.

## 6. Notice and audit handling
| Step | Action |
| --- | --- |
| Intake | Single log entry with date received, authority, entity, tax, period, deadline |
| Triage | Owner, adviser, materiality, preliminary exposure estimate |
| Response | Documents assembled from controlled sources; response drafted and approved by authorised people |
| Tracking | Follow-ups, extensions, meetings, information provided |
| Closure | Outcome, payment or refund, accounting impact, root cause and process fixes |

Never send documents or statements to a tax authority without authorised approval; keep a copy of everything provided.

## 7. Withholding process controls
- Withholding rules configured by payment type, payee residence and treaty status; documentation (residency certificates, forms) collected before reduced rates are applied.
- Withheld amounts reconcile to remittances and to certificates issued to payees.
- Rate and documentation reviews at least annually and when rules change.
