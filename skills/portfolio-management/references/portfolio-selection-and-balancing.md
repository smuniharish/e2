# Portfolio selection and balancing

Methods and worked examples for steps 4 to 10 of the portfolio-management workflow. Figures are illustrative.

## 1. Scoring model for screening
| Criterion | Weight | Scale anchors (0 / 5 / 10) |
|---|---|---|
| Contribution to objective 1 (for example customer retention) | 0.30 | None / measurable but minor / primary driver of target |
| Contribution to objective 2 (for example cost to serve) | 0.20 | None / minor / primary driver |
| Risk reduction or compliance | 0.15 | None / reduces a medium risk / removes a high risk or obligation gap |
| Confidence in delivery | 0.15 | Novel, unproven / partly proven / proven approach and team |
| Enabling value for other work | 0.10 | None / enables one item / prerequisite for several |
| Time criticality | 0.10 | Can wait a year / value decays within months / fixed external deadline |

Rules: anchors written before scoring; each score requires a one-line evidence note; scores reviewed in a challenge session; weights sum to 1. Use scores to screen and to group items into bands, then rank within bands using value per constraint or cost of delay. Weighted scores look precise but rarely justify ranking differences of less than about a point on a ten-point scale; treat close scores as ties and decide on constraints or dependencies.

## 2. Value per unit of the binding constraint
Data (currency millions; value is risk-adjusted net present value; budget 10):

| Item | Value | Cost | Value / cost |
|---|---|---|---|
| A | 4.0 | 3.0 | 1.33 |
| B | 5.5 | 5.0 | 1.10 |
| C | 3.0 | 2.0 | 1.50 |
| D | 6.0 | 6.0 | 1.00 |
| E | 2.0 | 1.5 | 1.33 |
| F | 3.5 | 4.0 | 0.88 |

- Greedy by ratio selects C, A, E (cost 6.5, value 9.0); B (5.0) no longer fits the remaining 3.5 and nothing else useful does.
- Exhaustive search finds A, B, C (cost 10.0, value 12.5): 39 percent more value from the same budget.
- If items are divisible or numerous and small relative to the budget, the greedy result is close to optimal; with a few large items, always check.

Verification script (Python 3 standard library; exhaustive search is fine up to about 20 items, beyond that use an integer programming solver):

```python
from itertools import combinations

items = {"A": (4.0, 3.0), "B": (5.5, 5.0), "C": (3.0, 2.0),
         "D": (6.0, 6.0), "E": (2.0, 1.5), "F": (3.5, 4.0)}  # value, cost
budget = 10.0

order = sorted(items, key=lambda k: items[k][0] / items[k][1], reverse=True)
chosen, spent, value = [], 0.0, 0.0
for k in order:
    if spent + items[k][1] <= budget:
        chosen.append(k); spent += items[k][1]; value += items[k][0]
print("greedy", chosen, spent, value)

best = (0.0, (), 0.0)
for r in range(len(items) + 1):
    for combo in combinations(items, r):
        cost = sum(items[k][1] for k in combo)
        val = sum(items[k][0] for k in combo)
        if cost <= budget and val > best[0]:
            best = (val, combo, cost)
print("exact", best)
```

Expected output: greedy ['C', 'A', 'E'] 6.5 9.0; exact (12.5, ('A', 'B', 'C'), 10.0).

Multiple constraints: add a cost tuple per item (budget year 1, budget year 2, scarce-skill months, change load on a group) and require every dimension to fit. Mandatory items are fixed in first and the remaining capacity is optimised.

## 3. Sequencing by cost of delay
When items share one delivery team and deliver value only when complete, order by cost of delay divided by duration (CD3).

| Item | Cost of delay per week | Duration (weeks) | CD3 |
|---|---|---|---|
| P1 | 10 | 4 | 2.5 |
| P2 | 6 | 1 | 6.0 |
| P3 | 20 | 10 | 2.0 |

Total delay cost for each order (each item's cost of delay times its completion week, summed):
- P2, P1, P3 (CD3 order): 6 x 1 + 10 x 5 + 20 x 15 = 356 (lowest)
- P1, P2, P3: 370
- P3, P1, P2 (largest cost of delay first): 430

Highest cost of delay first is not optimal; short, valuable items should go first. Exhaustive check over all six orders confirms 356 is the minimum.

Relative variant (weighted shortest job first): score business value, time criticality and risk reduction or opportunity enablement on a relative scale (for example modified Fibonacci 1, 2, 3, 5, 8, 13, 20), sum them as relative cost of delay and divide by relative job size.

| Feature | Value | Time criticality | Risk/opportunity | Cost of delay | Size | Score |
|---|---|---|---|---|---|---|
| F1 | 8 | 5 | 3 | 16 | 5 | 3.20 |
| F2 | 3 | 2 | 8 | 13 | 2 | 6.50 |
| F3 | 5 | 8 | 2 | 15 | 8 | 1.88 |
| F4 | 2 | 1 | 1 | 4 | 1 | 4.00 |

Order: F2, F4, F1, F3. Relative scores are judgement; calibrate by discussing the top and bottom items, and do not compare scores across different teams' scales.

## 4. Balance views
- Category mix: share of spend in mandatory, sustain, grow and transform against targets (for example a deliberate floor for transform).
- Risk-value bubble chart: x = probability of success, y = risk-adjusted value, bubble size = cost; look for too many low-probability low-value items and for an absence of high-value bets.
- Horizon and time to value: spend by expected year of first benefit; avoid a portfolio where all benefits arrive in a single late year.
- Constraint load: demand by scarce skill and by affected group per quarter against capacity; any period above 100 percent is infeasible, not ambitious.
- Concentration: largest single item and largest supplier as shares of total; correlation of risks (several items depending on one platform or one market assumption).

Scenario tests: budget reduced by 20 percent (which items drop, what benefits are lost); key skill capacity reduced (which items stall); strategic re-weighting (how the ranking changes). A robust portfolio keeps most of its top items across scenarios.

## 5. Stop and continue test
For an in-flight item, at each review:
1. Remaining value: risk-adjusted value still achievable from now.
2. Remaining cost: cost to complete from now (ignore money already spent).
3. Continue only if remaining value exceeds remaining cost and the item's remaining value per unit of the binding constraint beats the best unfunded alternative.

Example: spent 4.0; remaining cost 3.0; remaining value now 2.5 after a market change. Remaining value is less than remaining cost, so stop or reshape, despite the 4.0 already spent. If remaining value were 3.6 but the best unfunded item offered 1.5 per unit cost against this item's 1.2, the resources are still better moved.

## 6. Portfolio dashboard
| Measure | Definition |
|---|---|
| Strategic coverage | Share of objective targets with funded initiatives expected to close the gap |
| Forecast value | Sum of risk-adjusted value of authorised items; change since last review |
| Spend versus envelope | Actual and committed spend by year versus approved envelope |
| Capacity load | Demand versus capacity for each constrained skill and affected group |
| Work in progress | Active items versus limit; median age of active items |
| Delivery health | Items outside cost, schedule or scope tolerance |
| Benefits realised | Measured benefits versus forecast for completed items |
| Flow | Median time from intake to decision and from decision to first value |
| Forecast accuracy | Actual versus approved cost and benefits for closed items |

Report exceptions, not every item; decisions at each review are recorded with what changed and why.
