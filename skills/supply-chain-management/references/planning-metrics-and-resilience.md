# Planning metrics and resilience

Implementation detail for the `supply-chain-management` skill.

## 1. Monthly S&OP cycle

| Week | Step | Inputs | Output | Owner |
|---|---|---|---|---|
| 1 | Data refresh | Last month actuals, inventory, open orders, capacity actuals | Clean baseline and KPI pack | Planning analyst |
| 1 to 2 | Demand review | Statistical baseline, sales and marketing intelligence, new products, promotions | Consensus unconstrained demand with ranges and named assumptions | Demand planner with commercial lead |
| 2 | Supply review | Demand plan, capacity, material constraints, supplier commitments, maintenance plan | Constrained supply plan, gaps and options with cost | Supply planner with operations and procurement |
| 3 | Financial reconciliation | Demand and supply plans, prices, costs | Revenue, margin, inventory and cash projection vs budget | Finance |
| 3 | Pre-meeting | All of the above | Decision paper: options for each unresolved gap | Process owner |
| 4 | Executive decision meeting | Decision paper | Decisions, owners, changes to targets or resources | Executive sponsor |

Rules: aggregate to product families and monthly buckets over 18 to 24 months; publish one set of numbers; every gap reaches the executive meeting with at least two options and their effect on service, cost and inventory.

## 2. Forecast error worked example

Convention: error e = forecast minus actual.

| Month | Actual | Forecast | Error | Absolute error | Absolute percent error |
|---|---|---|---|---|---|
| 1 | 120 | 110 | -10 | 10 | 8.3 |
| 2 | 95 | 100 | 5 | 5 | 5.3 |
| 3 | 140 | 120 | -20 | 20 | 14.3 |
| 4 | 80 | 95 | 15 | 15 | 18.8 |
| 5 | 160 | 140 | -20 | 20 | 12.5 |
| 6 | 105 | 110 | 5 | 5 | 4.8 |

- MAPE = mean of the last column = 10.6 percent.
- WMAPE = 75 / 700 = 10.7 percent. Preferred for aggregating across items, because it weights by volume and tolerates small actuals better.
- Bias = -25 / 700 = -3.6 percent (under-forecast).
- MAD = 12.5; tracking signal = -25 / 12.5 = -2.0. Common control limits are about plus or minus 4; outside them, investigate the model or override process.

Guidance:
- Measure at the lag that matters: the forecast frozen at the supply lead time, not the latest revision.
- Measure at the level that drives decisions (item-location for replenishment, family for capacity).
- For intermittent demand, avoid MAPE; use WMAPE, scaled errors or service outcomes.
- Track forecast value added: compare each manual step with the statistical baseline and a naive forecast.

## 3. KPI definitions

| KPI | Definition | Pitfalls |
|---|---|---|
| OTIF (customer) | Order lines delivered complete within the promised window / lines due | Using requested vs promised date inconsistently; excluding partials silently |
| Perfect order | Orders delivered complete, on time, undamaged and with correct documentation / orders | Multiplying component rates assumes independence; measure orders directly where possible (component rates of 97, 98.5, 99 and 99.5 percent multiply to about 94.1 percent) |
| Fill rate | Units shipped from stock on first attempt / units ordered | Differs from cycle service level |
| Inventory days (DIO) | Average inventory value / cost of goods sold x 365 | Mixing cost and selling price |
| Cash-to-cash | DIO + DSO - DPO; example 45 + 52 - 60 = 37 days | Extending DPO by squeezing fragile suppliers |
| Forecast accuracy | 100 - WMAPE at the agreed lag and level | Reporting the best-looking lag |
| Supply-chain cost to serve | Planning, sourcing, production overhead, warehousing and freight per order or per revenue unit | Allocations hiding cross-subsidies |

## 4. Resilience: time to survive vs time to recover

For each critical node (supplier site, plant, warehouse, port or lane):

```text
TTS = (usable inventory downstream + in-transit + capacity available from alternates within the period) / demand rate
TTR = estimated time to restore full output after a credible disruption (from supplier input, history, engineering judgement)
Exposure flag when TTR > TTS; revenue at risk ~ (TTR - TTS) x weekly revenue dependent on the node
```

Worked example: 6,000 units on hand plus 2,500 in transit against 1,400 units per week gives TTS of about 6.1 weeks. If the only qualified supplier's TTR after a fire is 12 weeks and no alternate can supply within that time, nearly 6 weeks of demand is exposed. Options: qualify a second source (reduces TTR effectively), raise strategic buffer (raises TTS at holding cost), redesign to a common part (removes the node).

Assessment table:

| Node | Products affected | Weekly revenue | TTS (weeks) | TTR (weeks) | Gap | Mitigation | Owner | Review date |
|---|---|---|---|---|---|---|---|---|

Evidence quality matters: label TTR estimates as supplier-stated, historical or engineering estimate.

## 5. Bullwhip diagnosis

```text
Bullwhip ratio = variance of orders a tier places / variance of demand it receives
```

Example: demand of 110, 120, 100, 130, 95, 125 and orders placed of 100, 150, 80, 160, 70, 140 give a ratio of about 7.5, a strong amplification. Causes to check: order batching (minimum order quantities, full-truck rules), each tier forecasting from orders rather than consumption, promotions and forward buying, rationing games during shortages, long and variable lead times. Remedies: share consumption data, vendor-managed or collaborative replenishment, smaller frequent orders, everyday pricing, allocation by past sales rather than by current orders.

## 6. Scenario stress-test template

| Scenario | Trigger assumption | Duration | Nodes hit | Service impact (OTIF, backorders) | Cost impact | Cash impact | Contingency and trigger point | Decision owner |
|---|---|---|---|---|---|---|---|---|
| Demand spike | +30 percent for 8 weeks on family A | 8 weeks | Plant 1, DC 2 | | | | | |
| Supplier failure | Tier-1 site offline | TTR estimate | Components X, Y | | | | | |
| Port closure | Main port closed | 3 weeks | Inbound lane | | | | | |
| Quality hold | Lot quarantine | 2 weeks | Finished goods | | | | | |

Run each scenario through the same planning model used for S&OP so the results are comparable. Record which contingency actions are pre-approved and which need an executive decision.

## 7. Traceability test (mock recall)

1. Pick a finished-goods lot and a raw-material lot at random.
2. Trace forward to customers and backward to suppliers using identifiers and event records only.
3. Measure time taken and completeness (percent of quantity accounted for).
4. Record gaps (missing events, manual records, mixed lots) and assign fixes.
