# Commission plan calculations

Worked examples of common incentive mechanics. Plan values are illustrative; the plan document of record always governs. Every figure was recomputed with the Python at the end of this file.

## 1. Core parameters

```
base salary          100,000
target incentive TI  100,000      -> OTE 200,000, pay mix 50:50
annual quota       1,000,000
naive BCR = TI / quota = 10%
```
For multi-measure plans, split TI by measure weight first (for example 70 percent new bookings, 30 percent renewals) and compute a BCR per measure from that measure's quota.

## 2. Tier calibration

A plan with a decelerator below 50 percent attainment at half the core rate does not pay TI at quota if the core rate is left at the naive BCR:

```
0-50% at 5%, 50-100% at 10%: 500,000 x 5% + 500,000 x 10% = 75,000 at 100% attainment  (target is 100,000)
```
Solve for the core rate r so that 100 percent attainment pays TI:
```
500,000 x r/2 + 500,000 x r = 100,000  ->  r = 13.333%,  r/2 = 6.667%
```

| Band (attainment) | Multiplier of r | Rate |
|---|---|---|
| 0% to 50% | 0.5 | 6.667% |
| 50% to 100% | 1.0 | 13.333% |
| 100% to 125% | 1.5 | 20.000% |
| above 125% | 2.0 | 26.667% |

## 3. Marginal vs retroactive tiers

Marginal: each band's rate applies only to credit inside the band. Retroactive: the rate of the band reached applies to all credit.

| Credited value | Attainment | Marginal payout | Retroactive payout |
|---|---|---|---|
| 400,000 | 40% | 26,666.67 | 26,666.67 |
| 999,999 | 99.9999% | 99,999.87 | 133,333.20 |
| 1,000,001 | 100.0001% | 100,000.20 | 200,000.20 |
| 1,250,000 | 125% | 150,000.00 | 333,333.33 |
| 1,300,000 | 130% | 163,333.33 | 346,666.67 |

Marginal at 130 percent: 500,000 x 6.667% + 500,000 x 13.333% + 250,000 x 20% + 50,000 x 26.667% = 33,333.33 + 66,666.67 + 50,000 + 13,333.33 = 163,333.33.

The retroactive plan pays 66,667 more for 2 more units of credit at the quota boundary. Such cliffs invite deal splitting, timing games and disputes; if a retroactive design is required, the band boundaries need explicit tie-breaking rules (is exactly 100 percent in the lower or upper band?) and monitoring of credit clustering.

## 4. Thresholds, caps and bonuses

- Threshold: no commission until attainment reaches, say, 25 percent; credit below the threshold may or may not be paid once it is crossed - the plan must say which.
- Cap: payout limited to, say, 2.5 x TI = 250,000. At 130 percent the marginal payout of 163,333 is below the cap. Model the attainment at which the cap binds; above it, the marginal reward for effort is zero.
- Quarterly pacing bonus: for example, a fixed amount paid if cumulative quarterly attainment is met, in addition to commission. Specify whether missed quarterly bonuses can be recovered by catching up later.
- Multipliers or modifiers (for example, for multi-year deals or strategic products) apply to credit or to rate; say which, and whether they count towards attainment.

## 5. Splits and overlays

```
deal 200,000 split 60:40 between two sellers on the same plan (rate 13.333% in band)
seller A credit 120,000 -> commission 16,000.00
seller B credit  80,000 -> commission 10,666.67
```
Rules to state: maximum total split (normally 100 percent), who approves splits, whether split credit counts fully to attainment, and how overlays are credited without inflating team totals.

## 6. Ramp and draws

Ramp quota: see the territory skill's worked example (first-year quota 900k vs 1,200k fully ramped). The BCR during ramp is usually computed from the full-year rate, not the ramp quota; state this.

Recoverable draw of 5,000 per month during ramp:

| Month | Earned | Paid | Deficit carried |
|---|---|---|---|
| 1 | 2,000 | 5,000 | 3,000 |
| 2 | 4,000 | 5,000 | 4,000 |
| 3 | 9,000 | 5,000 (9,000 - 4,000 deficit) | 0 |
| 4 | 7,000 | 7,000 | 0 |

A non-recoverable draw pays at least the draw with no carried deficit. Whether an unrecovered deficit can be recovered at termination is jurisdiction-specific; confirm locally, and do not deduct from pay without legal review.

## 7. Clawbacks

```
deal credited 120,000 at 13.333%  -> commission 16,000
customer cancels within the plan's clawback window (for example 90 days) -> full clawback 16,000
pro-rata variant: 12-month contract cancelled after 4 months, clawback of unearned 8/12 -> 10,666.67
```
Operational rules:
- Clawbacks are applied as negative credit in the period of cancellation, at the rate at which the deal was originally paid (store the paid rate per deal).
- Negative credit can move attainment back across a tier boundary; the plan must state whether prior-period tier rates are recomputed.
- Recovery method (offset against future commission, repayment request) and its legality are jurisdiction-specific; confirm locally.
- Report clawbacks to accounting for contract-cost impairment and accrual adjustments.

## 8. Python check

```python
TI, Q = 100_000, 1_000_000
r = TI / (0.5 * 0.5 * Q + 0.5 * Q)              # core rate after decelerator calibration
tiers = [(0.0, 0.5, 0.5 * r), (0.5, 1.0, r), (1.0, 1.25, 1.5 * r), (1.25, None, 2.0 * r)]

def marginal(credit):
    pay = 0.0
    for lo, hi, rate in tiers:
        top = hi * Q if hi is not None else float("inf")
        if credit > lo * Q:
            pay += (min(credit, top) - lo * Q) * rate
    return pay

def retroactive(credit):
    att = credit / Q
    for lo, hi, rate in tiers:
        if att >= lo and (hi is None or att < hi):
            return credit * rate

assert round(marginal(Q), 2) == TI               # pays TI at quota
for c in (400_000, 999_999, 1_000_001, 1_250_000, 1_300_000):
    print(c, round(marginal(c), 2), round(retroactive(c), 2))

draw, deficit = 5_000, 0
for earned in (2_000, 4_000, 9_000, 7_000):
    if earned - deficit >= draw:
        paid, deficit = earned - deficit, 0
    else:
        paid, deficit = draw, deficit + draw - earned
    print(earned, paid, deficit)
```

## 9. Test cases every engine should pass

| Case | Expected |
|---|---|
| Credit exactly at each band boundary | Matches the plan's tie-breaking rule |
| 100 percent attainment | Payout equals TI |
| Credit above cap attainment | Payout equals cap |
| Negative credit from clawback crossing a band | Matches the plan's recompute rule |
| Mid-period transfer with quota proration | Credit and quota split per plan dates |
| Leave of absence | Quota relief per plan, documented |
| Termination mid-period | Earned and unpaid commission per plan and local law |
| Currency conversion | Uses the plan's rate source and date |
| Duplicate booking id | Rejected |
