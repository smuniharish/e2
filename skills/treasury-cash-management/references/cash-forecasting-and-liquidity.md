# Cash forecasting and liquidity

Depth for `treasury-cash-management`: model structure, tested code, accuracy measurement, scenarios, covenant and headroom tests, and working-capital levers.

## 1. 13-week direct forecast structure
Build per entity and currency, then consolidate at a stated rate.

| Line | Source | Method |
| --- | --- | --- |
| Opening cash | Reconciled bank balances | Available only; restricted and trapped cash shown separately |
| Customer receipts | AR aging, billing schedule, sales pipeline for later weeks | Customer-level payment behaviour (average days late), not due dates |
| Other receipts | Asset sales, grants, tax refunds, intercompany | Contractual dates, probability-weighted only if policy allows |
| Supplier payments | AP open items, payment-run calendar, committed POs | Run dates and terms actually used |
| Payroll and benefits | Payroll calendar | Net pay, employer contributions and withholdings on their own dates |
| Taxes | Tax calendar | Returns and instalments by due date |
| Debt service | Loan schedules | Interest and principal by date; floating rate at current fixing plus scenario |
| Capex and projects | Approved capex plan | Contracted milestones |
| Intercompany and dividends | Group treasury plan | Approved transfers only |
| Closing cash | Roll-forward | Opening + receipts - payments |
| Facilities | Facility agreements | Undrawn committed amounts, availability conditions |
| Headroom | Calculation | Closing cash + undrawn committed facilities - minimum operating balance |

Roll weekly: drop the past week, add week 13, record actuals against the prior forecast.

## 2. Tested roll-forward

```python
from dataclasses import dataclass


@dataclass
class Week:
    label: str
    receipts: float
    payments: float


def roll_forward(opening: float, weeks, minimum_buffer: float, undrawn_facility: float = 0.0):
    """Return closing cash per week and flag weeks below the buffer."""
    rows, cash = [], opening
    for w in weeks:
        cash = cash + w.receipts - w.payments
        rows.append((w.label, round(cash, 2), cash < minimum_buffer, cash + undrawn_facility < 0))
    return rows
```

Opening 250,000 with weekly receipts/payments of 420,000/380,000, 350,000/610,000, 400,000/300,000 and 300,000/520,000 produces closings 290,000, 30,000, 130,000 and -90,000. Against a 150,000 buffer, weeks 2 to 4 are flagged; the 200,000 undrawn facility keeps week 4 funded (the last flag stays False). Actions: plan a facility drawing or timing changes before week 2, not in it.

## 3. Forecast accuracy

```python
def accuracy(forecast, actual):
    """Weekly net-flow accuracy: absolute error relative to gross actual flows, and signed bias."""
    abs_err = sum(abs(f - a) for f, a in zip(forecast, actual))
    bias = sum(f - a for f, a in zip(forecast, actual))
    scale = sum(abs(a) for a in actual)
    return round(1 - abs_err / scale, 3), bias
```

Forecast net flows 40,000, -260,000, 100,000, -220,000 against actuals 25,000, -240,000, 90,000, -250,000: absolute error 75,000 on gross actual flows of 605,000 gives accuracy 0.876; bias +35,000 means the forecast was too optimistic. Track by category (receipts usually drive most error), over rolling periods; persistent bias in one direction is a model problem, not noise. Accuracy targets are set by policy.

## 4. Scenarios and stress tests
| Scenario | Example shock | Question |
| --- | --- | --- |
| Collections delay | Receipts shift 2 weeks later for 30% of customers | Does headroom stay above buffer? |
| Revenue fall | New sales receipts -20% from week 5 | When is the facility needed? |
| Key customer default | Largest customer pays nothing | Concentration impact |
| Facility unavailable | Undrawn facility removed (conditions not met) | Liquidity without committed funding |
| Rate rise | Floating rate +2 percentage points | Interest cost and cover |
| FX move | Main foreign currency moves 10% adversely | Payments and covenant impact |

Report the minimum headroom and the week it occurs for each scenario, and the management actions available with their lead time. A reverse stress test asks what combination of shocks would exhaust headroom.

## 5. Covenant and headroom calculations
Worked example (definitions in the agreement govern; adjustments to EBITDA and debt are often negotiated):

| Item | Value |
| --- | ---: |
| Gross debt | 48.0M |
| Cash | 6.0M |
| Net debt | 42.0M |
| EBITDA (last 12 months, as defined) | 15.0M |
| Net interest | 2.4M |
| Leverage = net debt / EBITDA | 2.8x (limit 3.0x) |
| Interest cover = EBITDA / net interest | 6.25x |
| EBITDA at which leverage hits 3.0x = 42.0 / 3.0 | 14.0M |
| EBITDA headroom | 1.0M (about 6.7%) |
| Net debt headroom at current EBITDA = 3.0 x 15.0 - 42.0 | 3.0M |

Map each term to its clause; test on actual and forecast dates; note equity-cure and reporting deadlines. Forecast a breach early and route communication with lenders through authorised people only.

## 6. Working-capital levers
Cash conversion cycle = DSO + DIO - DPO. Example: 45 + 38 - 41 = 42 days. Each day reduced releases roughly one day of the relevant flow (for example annual sales / 365 for DSO).

| Lever | Example | Watch-outs |
| --- | --- | --- |
| Faster collections | Electronic invoicing, dispute resolution, virtual accounts | Customer relationship |
| Early-payment discounts | Offer to customers | Cost: 2/10 net 30 equals about 37% simple annual rate |
| Inventory | Safety-stock review, slow-moving clearance | Service level |
| Supplier terms | Negotiated terms aligned to market | Supplier health; fair-payment rules (jurisdiction-specific; confirm locally) |
| Supplier finance | Funder pays suppliers early | Disclosure and possible debt classification; review with accounting |

## 7. Investment of surplus cash
Order of priorities: security, liquidity, yield. Policy defines approved instruments (for example bank deposits and money-market funds meeting criteria), maximum tenor, minimum counterparty rating and limit per counterparty. Report holdings by counterparty against limits; investments that do not meet the cash-equivalent definition are reported separately.

## 8. Reporting pack
Cash position by entity and bank; 13-week forecast and variance; headroom chart with buffer line; scenario table; covenant compliance; exposure and hedge summary; counterparty limits; exceptions and decisions required. Freshness: rates, ratings and facility terms change; refresh at each report.
