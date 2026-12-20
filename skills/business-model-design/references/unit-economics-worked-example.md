# Unit economics worked example

Unit economics test whether one unit of the business (a unit sold, an order, a customer, a contract) creates more value than it costs. Work them before building a full financial model; if a unit loses money, scale makes the loss bigger.

## 1. Definitions and formulas
| Metric | Formula | Notes |
|---|---|---|
| Contribution margin (CM) per unit | price - variable cost per unit | Variable cost includes materials, delivery, payment fees, usage-driven hosting and support that scales with units |
| CM ratio | CM / price | Use for break-even in revenue terms |
| Break-even volume | fixed costs / CM per unit | Per period; fixed costs for the same period |
| Break-even revenue | fixed costs / CM ratio | |
| Margin of safety | (planned volume - break-even volume) / planned volume | Share of volume that can be lost before losses start |
| Degree of operating leverage | total CM / operating profit | Percentage change in profit for a 1 percent change in volume, at the current volume |
| CAC | fully loaded acquisition spend / new customers, per channel and period | Include salaries, tools, agencies, incentives, onboarding subsidies |
| Gross margin per customer per period (m) | revenue per customer x gross margin percent | Use margin, not revenue |
| Undiscounted LTV | m / churn | Constant periodic churn; expected lifetime = 1 / churn periods |
| Discounted LTV | m / (churn + d) | d = periodic discount rate; first margin received at end of period 1 |
| Simple payback | CAC / m | Ignores churn; optimistic |
| Cohort payback | first period in which cumulative surviving margin of the cohort per acquired customer reaches CAC | Accounts for churn |
| Cash conversion cycle | days inventory outstanding + days sales outstanding - days payables outstanding | Days of working capital the business must finance |

Derivation of discounted LTV under constant churn c and discount rate d: the expected margin in period t is m (1 - c)^(t-1), discounted by (1 + d)^t. The geometric series sums to m / (c + d). Payback is only reachable if total undiscounted lifetime margin m / c exceeds CAC, which means churn must be below m / CAC.

## 2. Worked subscription case
Inputs (monthly): price 50; gross margin 80 percent; churn 3 percent; CAC 600; discount rate 1 percent; fixed costs 200,000.

| Output | Value |
|---|---|
| m | 40 |
| Expected lifetime | 33.3 months |
| Undiscounted LTV | 1,333 (LTV / CAC 2.22) |
| Discounted LTV | 1,000 (LTV / CAC 1.67) |
| Simple payback | 15 months |
| Cohort payback | 20 months |
| Break-even customers | 5,000 |
| Maximum churn at which CAC is ever recovered | 6.67 percent per month |

Sensitivity (one variable at a time, discounted ratio and cohort payback):

| Case | Discounted LTV / CAC | Cohort payback (months) |
|---|---|---|
| Base | 1.67 | 20 |
| Price 45 | 1.50 | 23 |
| Price 55 | 1.83 | 18 |
| Churn 2 percent | 2.22 | 18 |
| Churn 5 percent | 1.11 | 28 |
| CAC 480 | 2.08 | 15 |
| CAC 720 | 1.39 | 26 |

Reading:
- Churn is the dominant lever: a one-point reduction in churn improves the discounted ratio more than a 10 percent price rise.
- The model is viable only if the organization can fund about 20 months of payback per customer. Multiply the planned monthly new customers by CAC and by the payback months to estimate the working capital that growth consumes.
- Before scaling paid acquisition, confirm the 3 percent churn with at least two matured cohorts.

## 3. Marketplace variant
Per order: gross merchandise value 80; take rate 15 percent; payment cost assumed 3 percent of order value; support cost 1.0.

CM per order = 80 x 0.15 - 80 x 0.03 - 1.0 = 8.60.

If a buyer places four orders in the first year and buyer CAC is 40, first-year CM per buyer is 34.40, so the buyer is not paid back within the first year. Levers: raise order frequency, reduce payment and support cost, or acquire the supply side first so that organic buyer acquisition rises. Track both sides: liquidity (share of listings that sell, share of searches that convert) is the enabling condition.

## 4. Cash conversion cycle variant
A product business with 45 days of inventory, 30 days of receivables and 40 days of payables has a 35-day cash conversion cycle: each extra unit of daily sales ties up 35 days of cost in working capital. Annual prepayment, deposits, or shorter inventory cycles shorten it; extended customer terms lengthen it. Model this before claiming that growth is self-funding.

## 5. Verification script
Python 3 standard library only. Output must match the tables above.

```python
def ltv(margin, churn, d=0.0):
    return margin / (churn + d)

def cohort_payback(cac, margin, churn, max_months=600):
    cum, month = 0.0, 0
    while cum < cac and month < max_months:
        month += 1
        cum += margin * (1 - churn) ** (month - 1)
    return month if cum >= cac else None

price, gm, churn, cac, d, fixed = 50.0, 0.80, 0.03, 600.0, 0.01, 200_000.0
m = price * gm
print("margin", m, "LTV", round(ltv(m, churn), 1), "dLTV", round(ltv(m, churn, d), 1))
print("simple payback", cac / m, "cohort payback", cohort_payback(cac, m, churn))
print("break-even customers", fixed / m)
for p, c, k in [(45, 0.03, 600), (55, 0.03, 600), (50, 0.02, 600),
                (50, 0.05, 600), (50, 0.03, 480), (50, 0.03, 720)]:
    mm = p * gm
    print(p, c, k, round(ltv(mm, c, d) / k, 2), cohort_payback(k, mm, c))
print("max churn for payback", round(m / cac, 4))
gmv, take, pay, support = 80.0, 0.15, 0.03, 1.0
cm_order = gmv * take - gmv * pay - support
print("marketplace CM/order", round(cm_order, 2), "first-year CM/buyer", round(4 * cm_order, 2))
dio, dso, dpo = 45, 30, 40
print("CCC", dio + dso - dpo)
```

## 6. Data quality checks before trusting the numbers
- Churn definition stated (logo churn versus revenue churn; voluntary versus involuntary) and consistent with the margin used.
- Net revenue retention (expansion minus contraction and churn) reported separately; do not blend expansion into a lower churn figure without saying so.
- Cohorts large enough that one large customer does not dominate; report medians as well as means.
- Acquisition spend and new customers measured over the same window, with a lag where sales cycles are long.
- Gross margin includes the cost of delivering the service (hosting, onboarding, support), not just product cost.
- Seasonality and promotions flagged; promotional cohorts often churn faster.
