# FP&A models and analysis

Depth for `financial-planning-analysis`: model standards, tested calculations, variance bridges, scenarios, unit economics and forecast accuracy.

## 1. Model standards
| Area | Standard |
| --- | --- |
| Structure | Separate inputs, calculations, outputs and checks; one flow direction (left to right, top to bottom) |
| Inputs | Each in one place, labelled with unit, source, owner and date; distinct formatting |
| Formulas | Consistent across a row; no hard-coded numbers inside formulas; short and readable; avoid volatile and hidden logic |
| Time | One timeline per sheet; consistent period lengths; flags for period types |
| Signs | Documented convention (for example costs negative) applied everywhere |
| Checks | Balance sheet balances, cash ties to cash-flow statement, totals cross-foot, scenario switch resets; one master check cell |
| Versions | Version, date, author and change log; scenarios selected by a switch, not by copying files |
| Review | Independent review of logic and a sample of formulas before decision use |
| Access | Confidential models restricted to named people |

## 2. Driver tree example
Revenue = active customers x average revenue per customer. Active customers = opening + new - churned; new = leads x conversion rate; churned = opening x churn rate. Costs: variable cost per unit x units; headcount x fully loaded cost; fixed costs by contract. Owners hold the drivers (sales owns conversion, product owns churn); finance owns the structure and checks.

## 3. Price-volume-mix bridge (tested)

```python
def price_volume_mix(budget, actual):
    """budget/actual: {product: (units, unit_price)}. Returns price, mix, volume variances.
    Positive = favourable for revenue. The three components sum to actual - budget."""
    bq = sum(u for u, _ in budget.values())
    aq = sum(u for u, _ in actual.values())
    price = sum((actual[k][1] - budget[k][1]) * actual[k][0] for k in budget)
    mix = sum((actual[k][0] - aq * budget[k][0] / bq) * budget[k][1] for k in budget)
    volume = sum((aq * budget[k][0] / bq - budget[k][0]) * budget[k][1] for k in budget)
    return round(price, 2), round(mix, 2), round(volume, 2)
```

| Effect | Amount | Meaning |
| --- | ---: | --- |
| Budget revenue | 90,000 | A 1,000 x 50 + B 500 x 80 |
| Volume | +6,000 | Total units 1,600 vs 1,500 at budget mix and prices |
| Mix | +5,000 | Shift toward the higher-priced product B |
| Price | +400 | A +2 x 900, B -2 x 700 |
| Actual revenue | 101,400 | Components sum exactly to +11,400 |

Conventions differ (some apply price at budget volumes, or compute mix at the product level); pick one, document it and use it consistently. For margin bridges, use unit margins instead of prices and add cost effects.

## 4. Investment appraisal (tested)

```python
def npv(rate: float, flows) -> float:
    """flows[0] occurs now; flows[t] at the end of period t."""
    return sum(cf / (1 + rate) ** t for t, cf in enumerate(flows))


def irr(flows, lo: float = -0.99, hi: float = 10.0, tol: float = 1e-7) -> float:
    """Bisection; assumes one sign change in flows so NPV crosses zero once."""
    f_lo = npv(lo, flows)
    for _ in range(200):
        mid = (lo + hi) / 2
        f_mid = npv(mid, flows)
        if abs(f_mid) < tol:
            break
        if (f_mid > 0) == (f_lo > 0):
            lo, f_lo = mid, f_mid
        else:
            hi = mid
    return mid
```

Investment 100,000 now and 30,000 a year for 5 years: NPV at 10% = 13,723.60; IRR = 15.24%; simple payback = 100,000 / 30,000 = 3.3 years. Rules:
- Use incremental after-tax cash flows; ignore sunk costs and unchanged allocated overheads; include working capital, maintenance capex and residual value explicitly.
- Use the discount rate approved by finance leadership; match real or nominal rates to cash flows.
- When NPV and IRR rank mutually exclusive projects differently, NPV governs; IRR can be multiple or misleading when cash flows change sign more than once (the bisection helper assumes one sign change).
- Show sensitivity of NPV to the 3-5 most uncertain drivers and the break-even value of each.

## 5. Variance commentary template
| Section | Content |
| --- | --- |
| Headline | One sentence: result vs plan and forecast, and the main reason |
| Bridge | Largest drivers to the materiality threshold, each quantified |
| One-offs | Non-recurring items separated |
| Outlook | Impact on the full-year forecast; risks and opportunities with size and likelihood |
| Actions | Decisions requested, owners and dates |

Example headline: "Revenue was 11.4k (12.7%) above budget, mainly from higher volume (+6.0k) and a shift to product B (+5.0k); price contributed +0.4k." Every number in the commentary must trace to the bridge.

## 6. Scenarios and sensitivities
- Base, downside and upside scenarios change coherent sets of assumptions (for example downside: lower volume, higher churn, slower collections) rather than one variable at a time.
- Sensitivity tables vary one driver at a time to show which matter most; tornado charts rank them.
- Define trigger indicators that would signal a move toward the downside, and pre-agreed actions.
- Do not attach probabilities without a basis; ranges with triggers are more honest than false precision.
- Link scenarios to cash, covenants and funding via `treasury-cash-management`.

## 7. Unit economics example
Average revenue per customer 100 a month, gross margin 80%, monthly churn 2%, customer acquisition cost 1,200:
- Contribution per month = 80; simple lifetime value = 80 / 0.02 = 4,000.
- Lifetime value to acquisition cost = 4,000 / 1,200 = 3.3.
- Acquisition payback = 1,200 / 80 = 15 months.

The simple formula assumes constant churn and margin and no discounting; state these assumptions and test cohort data before relying on it. Keep metric definitions in a dictionary so teams compute them the same way.

## 8. Forecast accuracy and bias
- Accuracy per line = 1 - |forecast - actual| / |actual|, aggregated with weights by size; bias = sum of (forecast - actual).
- Track by forecast horizon (1, 3, 6 months ahead) and by owner; persistent bias in one direction indicates sandbagging or optimism.
- Review the drivers causing most error each cycle and improve their method or data.

## 9. Budget process calendar
1. Strategy and targets set by leadership.
2. Assumptions and driver guidance issued by FP&A (rates, inflation, FX, headcount costs).
3. Owners submit drivers and plans with evidence.
4. FP&A consolidates, challenges and runs checks and scenarios.
5. Iterations to close gaps against targets with explicit actions.
6. Approval by the authorised body; budget locked as a version.
7. Communication of approved budgets and spending authority; rolling forecast begins.
