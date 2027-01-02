# Measurement and budgeting

Worked examples for the marketing-strategy workflow steps on segmentation, KPI trees, measurement design, economics and budget allocation. All numbers are fictional; response-curve parameters would come from a fitted and calibrated model in practice.

## 1. Segment scoring

Score each candidate segment 1-5 on agreed criteria, weight them, and keep the evidence for each score.

| Criterion | Weight | Segment A: small clinics | Segment B: hospital outpatient | Segment C: sports clubs |
|---|---|---|---|---|
| Size and growth | 0.20 | 4 | 3 | 2 |
| Margin and CLV | 0.20 | 3 | 5 | 2 |
| Fit with capabilities | 0.25 | 5 | 2 | 4 |
| Competitive intensity (5 = low) | 0.15 | 3 | 2 | 4 |
| Reachability with our channels | 0.20 | 4 | 2 | 3 |
| Weighted score | 1.00 | 3.90 | 2.80 | 3.00 |

Use the score to structure discussion, not as the decision. Check that segments differ in needs or response (otherwise they are descriptions, not segments) and that the top segment's economics work (section 5).

## 2. KPI tree template

```
Business outcome: new annual recurring revenue from target segment
|- Qualified pipeline created  = reach x engagement rate x qualification rate
|- Win rate                    = wins / qualified opportunities closed
|- Average first-year value
Retention outcome: net revenue retention in segment
Guardrails: CAC payback, complaint and unsubscribe rates, consent compliance,
            brand consideration among target buyers (tracked survey)
```

Each node: definition, data source, owner, baseline, target, review cadence, and whether its movement will be judged causally (experiment), by model (MMM) or descriptively (tracking only).

## 3. Geo experiment design

Steps:
1. Choose the decision (for example, keep or cut a paid social channel) and the outcome metric (revenue, sign-ups) measured by region.
2. Divide the market into non-overlapping regions with reliable outcome data and limited spill-over (people living in one region and buying in another).
3. Randomly assign regions to treatment (spend continues or increases) and control (spend paused or held), possibly after pairing or stratifying similar regions.
4. Use a pre-period to model the relationship between treatment and control outcomes; check the model predicts the pre-period well.
5. Run the test long enough to cover purchase cycles and lagged effects; freeze other changes where possible.
6. Estimate incremental outcome as observed treatment outcome minus its predicted counterfactual; compute iROAS = incremental revenue / incremental spend with an interval.
7. Use the result to decide and to calibrate the MMM.

Worked reading: incremental revenue 120,000 against incremental spend 50,000 gives iROAS 2.4. If the 90 percent interval is 0.8 to 4.0 and the hurdle is 1.5 (break-even after margin), the test does not yet show the channel clears the hurdle with confidence; extend or scale the test before a large reallocation. Use `statistical-analysis` for power and interval methods.

Threats: too few regions, spill-over, uneven external shocks (weather, local events), other campaigns changing mid-test, and ad platforms that cannot target precisely by region.

## 4. Adstock, saturation and marginal return

Geometric adstock carries part of each period's effect forward: a_t = x_t + lambda * a_(t-1). With lambda = 0.5, a single pulse of 100 produces 100, 50, 25, 12.5.

Hill saturation turns adstocked spend into response: R(x) = beta * x^s / (x^s + k^s), with beta the maximum response, k the half-saturation spend and s the shape.

Channel A example (beta = 500,000, k = 40,000, s = 1.5):

| Spend | Response | Marginal return per extra unit | Average return |
|---|---|---|---|
| 20,000 | 130,602 | 7.24 | 6.53 |
| 40,000 | 250,000 | 4.69 | 6.25 |
| 60,000 | 323,765 | 2.85 | 5.40 |
| 100,000 | 399,048 | 1.21 | 3.99 |

At 100,000 the average return still looks healthy (about 4.0) while the next unit earns only about 1.2: average return hides saturation.

## 5. Budget reallocation example

Channel B (beta = 300,000, k = 30,000, s = 1.0) currently receives 20,000 with marginal return 3.6. Total budget 120,000 is fixed.

| Allocation (A / B) | Response A | Response B | Total | Marginal A | Marginal B |
|---|---|---|---|---|---|
| 100,000 / 20,000 | 399,048 | 120,000 | 519,048 | 1.21 | 3.60 |
| 80,000 / 40,000 | 369,398 | 171,429 | 540,827 | 1.81 | 1.84 |

Moving 20,000 from A to B raises modelled response by about 21,800 (about 4 percent) with no extra spend. A grid search over the split finds 80,000 / 40,000 is the best allocation in 1,000 steps, where marginal returns are nearly equal - the allocation rule: move money until marginal returns equalise, subject to minimum spends for strategic reasons and the uncertainty in each curve.

```python
def hill(x, beta, k, s):
    return beta * x ** s / (x ** s + k ** s)

def marginal(x, beta, k, s, h=1.0):
    return (hill(x + h, beta, k, s) - hill(x - h, beta, k, s)) / (2 * h)

A, B = (500_000, 40_000, 1.5), (300_000, 30_000, 1.0)
best = max(range(0, 120_001, 1_000), key=lambda a: hill(a, *A) + hill(120_000 - a, *B))
print(best, round(hill(best, *A) + hill(120_000 - best, *B)))   # 80000 540827
print(round(marginal(best, *A), 2), round(marginal(120_000 - best, *B), 2))  # 1.81 1.84
```

Cautions: curves fitted on narrow historical spend ranges are unreliable outside them; move budgets in steps and verify with experiments; include lagged effects; keep strategic spend (brand building, new segments) that the model cannot value.

## 6. Customer economics

Lifetime value with constant margin per period m, retention probability r and discount rate d:
- Value from the next period onward: m * r / (1 + d - r). With m = 600, r = 0.8, d = 0.1: 1,600.
- Including the margin of the current period: m * (1 + d) / (1 + d - r) = 2,200.
- State which convention is used; mixing them overstates or understates CLV by one period's margin.

CAC payback months = CAC / (monthly revenue per customer x gross margin). With CAC 4,800, monthly revenue 250 and 80 percent gross margin: 24 months.

Checks:
- Use contribution margin, not revenue, in CLV.
- Compute CLV and CAC by segment and channel; blended averages hide unprofitable segments.
- CAC includes all acquisition costs (media, sales, tools, agencies, discounts), and attribution of CAC by channel inherits attribution bias - prefer incremental CAC from experiments for channel decisions.
- Retention should come from cohort data; early cohorts may not represent future ones.

## 7. Measurement plan template

| Decision | Question | Method | Owner | Timing | Calibration |
|---|---|---|---|---|---|
| Keep paid social | Does it drive incremental sign-ups? | Geo experiment | Marketing analytics | Q2, 6 weeks | Feeds MMM prior |
| Annual budget split | What is each channel's marginal return? | MMM with priors | Analytics | Quarterly refresh | Latest experiments |
| Creative choice | Which creative converts better? | Platform split test | Channel lead | Ongoing | None needed |
| Brand health | Is consideration rising in target segment? | Tracking survey | Brand | Monthly | Compare with search demand trends |

## 8. Role of organic social in the plan

State what organic social is for in the plan, with one outcome metric, before allocating effort (details in `digital-marketing`, [organic-social-strategy.md](../../digital-marketing/references/organic-social-strategy.md)):

- Choose the role: demand generation, audience ownership, recruitment, or care and retention. Give it one outcome metric in the KPI tree (section 2), with reach and engagement only as diagnostic inputs.
- Budget organic social in hours, not only money: production and daily engagement time compete with other channels for the same team.
- Measurement: tagged links and self-reported attribution capture part of the effect; organic social also lifts branded search and direct traffic, which only holdout or geo tests (section 3) or a marketing-mix model can estimate. Do not claim totals that the data cannot support.
- Review quarterly whether the number of networks still matches available effort.

Freshness: advertising platforms change targeting, measurement and privacy features frequently; confirm current capabilities before designing experiments; last reviewed 2026-12.
