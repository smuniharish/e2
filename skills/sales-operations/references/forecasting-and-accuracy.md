# Forecasting and accuracy

This reference covers forecast categories, methods, accuracy and bias measurement, coverage and slippage analysis. Worked numbers were recomputed independently; replace them with organisation data.

## 1. Forecast categories

| Category | Meaning | Who sets it | Typical inspection question |
|---|---|---|---|
| Closed | Booked and validated by order management | System | Does it reconcile to finance bookings? |
| Commit | Owner expects to close in period with high confidence and evidence | Seller, confirmed by manager | Which exit evidence supports it? What could stop it? |
| Best case | Could close in period if named conditions are met | Seller | What specifically must happen, by when? |
| Pipeline | Qualified, in period, not yet best case | Derived | Is the close date realistic given stage age? |
| Omitted | Excluded from forecast | Seller or manager | Why still open? |

The submitted number for a period is usually closed + commit, with best case shown as upside. Record each submission as an immutable dated row so later accuracy can be measured at a fixed lag.

## 2. Methods

| Method | Calculation | Strengths | Weaknesses |
|---|---|---|---|
| Judgement roll-up | Sum of commit by owner, adjusted by managers | Uses deal knowledge | Prone to optimism and sandbagging |
| Weighted pipeline | Sum of amount x calibrated stage probability for in-period opportunities | Transparent, mechanical | Ignores deal-specific evidence and close-date realism |
| Historical conversion (time-aware) | Pipeline at week w of the period x historical share of such pipeline that closed in period, plus historical share of in-period-created pipeline | Accounts for timing and late creation | Needs several periods of snapshots |
| Run-rate / time-series | Trend and seasonality on bookings history (naive, seasonal naive, exponential smoothing) | Good for high-volume, stable motions | Misses step changes (new product, price change) |
| Driver-based | Pipeline creation x conversion x average deal size, lagged by cycle time | Links to capacity and marketing plans | Many assumptions; error compounds |

Triangulate: present at least two methods side by side and explain material gaps rather than averaging them blindly.

## 3. Accuracy and bias

Definitions use forecast error e_t = actual_t - forecast_t, so a negative mean error means the forecast was too high.

| Measure | Formula | Use | Caution |
|---|---|---|---|
| Mean error (bias) | mean(e_t) | Direction of systematic error | Positive and negative errors cancel; always pair with an absolute measure |
| MAE | mean(abs(e_t)) | Error in currency units | Scale-dependent; cannot compare segments of different size |
| RMSE | sqrt(mean(e_t^2)) | Penalises large misses | Harder to explain |
| MAPE | mean(abs(e_t) / actual_t) x 100 | Unit-free comparison | Undefined at zero actuals, extreme near zero, penalises over-forecasts more |
| WAPE | sum(abs(e_t)) / sum(actual_t) x 100 | Unit-free and stable when actuals vary | Dominated by large periods or segments |
| MASE | MAE / in-sample MAE of the naive one-step forecast | Compares with a naive benchmark; below 1 beats naive | Requires a history window for the scale |
| Tracking signal | sum(e_t) / MAE | Detects drifting bias over time | Choose control limits deliberately; a common convention is about plus or minus 4 |

### Worked example (quarterly, thousands)

```
quarter   Q1    Q2    Q3    Q4    Q5    Q6
forecast  4200  4500  4800  5000  5300  5600
actual    4000  4650  4300  5200  4900  5000
error     -200   150  -500   200  -400  -600

mean error (bias) = -1350 / 6          = -225
bias % of actual  = -1350 / 28050      = -4.8%
MAE               = 2050 / 6           = 341.7
RMSE              = sqrt(872500 / 6)   = 381.3
MAPE              = 7.31%
WAPE              = 2050 / 28050       = 7.31%
tracking signal   = -1350 / 341.7      = -3.95
```
Naive scale: the eight quarters of actuals before Q1 were 3600, 3800, 3700, 4100, 3900, 4200, 4000, 4400. Mean absolute quarter-to-quarter change = 1800 / 7 = 257.1, so MASE = 341.7 / 257.1 = 1.33. The forecast process is worse than simply carrying last quarter forward, and it over-forecasts consistently. Action: inspect commit evidence and stage probabilities for optimism before adding modelling complexity.

### Python check

```python
import math
fc  = [4200, 4500, 4800, 5000, 5300, 5600]
act = [4000, 4650, 4300, 5200, 4900, 5000]
hist = [3600, 3800, 3700, 4100, 3900, 4200, 4000, 4400]
e = [a - f for a, f in zip(act, fc)]
mae = sum(abs(x) for x in e) / len(e)
scale = sum(abs(hist[i] - hist[i - 1]) for i in range(1, len(hist))) / (len(hist) - 1)
print("bias", sum(e) / len(e))
print("WAPE %", round(100 * sum(abs(x) for x in e) / sum(act), 2))
print("RMSE", round(math.sqrt(sum(x * x for x in e) / len(e)), 1))
print("MASE", round(mae / scale, 2))
print("tracking", round(sum(e) / mae, 2))
```

### Measurement rules

- Fix the lag: compare actuals to the forecast submitted at the same point in every period (for example, end of week 3 and end of week 9 of a quarter). Report each lag separately.
- Measure at the level decisions are made (company, segment, manager) and aggregate errors with WAPE, not by averaging percentages.
- Report bias per manager; persistent sign indicates sandbagging (positive) or optimism (negative).
- Keep the definition of actual identical to the forecast definition (same booking rule, currency conversion rate and treatment of multi-year deals).

## 4. Coverage

```
remaining target          = 2,000k
historical in-period win rate of qualified pipeline at this point in the quarter = 25%
pipeline needed           = 2,000 / 0.25 = 8,000k
required coverage         = 1 / 0.25      = 4.0x
```
Compute win rate as value won in period / value of qualified in-period pipeline at the same week of past periods. Track coverage for the current and next two periods; a gap next period needs pipeline creation now because of cycle time.

## 5. Slippage and ageing analysis

| View | Definition | Use |
|---|---|---|
| Slip rate | value of opportunities whose close date moved out of period / value forecast in period at lag | Separates timing risk from loss risk |
| Push count | number of close-date changes per opportunity | Two or more pushes warrants inspection |
| Stage age | days in current stage vs p80 of won deals for the stage and segment | Stale-deal triggers |
| Pipeline waterfall | start pipeline + created - won - lost - slipped out + pulled in = end pipeline | Explains movement between snapshots |

The waterfall must balance exactly between two snapshots; if it does not, there are untracked edits (deleted opportunities, amount changes) that need their own line.

## 6. Review cadence

| Meeting | Frequency | Inputs | Output |
|---|---|---|---|
| Deal review | Weekly per team | Top opportunities by value and risk, exit evidence, stage age | Actions, help requests, category changes |
| Forecast call | Weekly | Submissions by category, method triangulation, waterfall | Recorded commit and upside, risks |
| Performance review | Monthly | Conversion, cycle time, win rate, coverage, data-quality scorecard | Process fixes, coaching themes |
| Calibration review | Quarterly | Accuracy and bias by lag and manager, probability refresh | Updated probabilities and definitions |

Keep minutes short: decision, owner, due date. A meeting that does not change a decision or an action should be removed.
