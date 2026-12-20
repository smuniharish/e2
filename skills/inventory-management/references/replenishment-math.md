# Replenishment math

Implementation detail for the `inventory-management` skill. All numbers below were recomputed with the Python snippet in section 8.

## 1. Notation

| Symbol | Meaning | Example |
|---|---|---|
| D | Annual demand (units) | 12,000 |
| d | Average demand per period (day) | 48 (12,000 / 250 working days) |
| sigma_d | Standard deviation of demand per period | 12 |
| L | Average lead time (periods) | 10 days |
| sigma_LT | Standard deviation of lead time (periods) | 2 days |
| S | Cost per order (purchasing, receiving, invoice handling) | 150 |
| c | Unit cost | 40 |
| i | Annual holding rate (capital, storage, insurance, obsolescence) | 25 percent |
| H | Holding cost per unit per year = c x i | 10 |
| z | Standard normal quantile for the cycle service level | 1.645 at 95 percent |

Use the same time unit for d, sigma_d, L and sigma_LT.

## 2. Economic order quantity

```text
EOQ = sqrt(2 x D x S / H) = sqrt(2 x 12,000 x 150 / 10) = 600 units
Orders per year = 12,000 / 600 = 20
Ordering cost = 20 x 150 = 3,000;  holding cost = 600 / 2 x 10 = 3,000;  total = 6,000
```

At the optimum, ordering and holding costs are equal. The curve is flat: ordering 400 costs 6,500 and ordering 800 costs 6,250, so rounding to a pallet or pack quantity near EOQ is cheap. Override EOQ for minimum order quantities, price breaks (compare total annual cost including purchase price at each break), shelf life (Q should not exceed demand over usable life), storage limits and supplier capacity.

## 3. Safety stock and reorder point (continuous review)

Demand over a random lead time has standard deviation:

```text
sigma_L = sqrt(L x sigma_d^2 + d^2 x sigma_LT^2)
        = sqrt(10 x 144 + 2,304 x 4) = sqrt(1,440 + 9,216) = 103.2
Safety stock = z x sigma_L = 1.645 x 103.2 = 169.8, about 170
Reorder point = d x L + SS = 480 + 170 = 650 (rounded)
```

Lead-time variability dominates here (9,216 of 10,656 in the variance). If only demand variability is used, sigma is sqrt(10) x 12 = 37.9 and safety stock is only about 62, which would cause frequent stock-outs whenever the supplier is late.

Assumptions: demand per period independent and roughly normal, lead times independent of demand. For slow or lumpy items (low mean, many zeros), the normal approximation fails; use a Poisson or empirical distribution, or bootstrap demand over lead time from history.

## 4. Service level table for the example

| Cycle service level | z | Safety stock | Change vs 95 percent |
|---|---|---|---|
| 90 percent | 1.282 | 132 | -22 percent |
| 95 percent | 1.645 | 170 | base |
| 98 percent | 2.054 | 212 | +25 percent |
| 99 percent | 2.326 | 240 | +41 percent |

## 5. Fill rate

Cycle service level counts cycles without a stock-out; fill rate counts units served from stock. For an (s, Q) policy with normal demand over lead time:

```text
Expected shortage per cycle ESC = sigma_L x G(z),  G(z) = phi(z) - z x (1 - Phi(z))
Fill rate = 1 - ESC / Q
```

At z = 1.645: G(z) = 0.0209, ESC = 103.2 x 0.0209 = 2.16 units, fill rate = 1 - 2.16 / 600 = 99.6 percent. A 95 percent cycle service level therefore already yields a fill rate near 99.6 percent with this order quantity. If a contract specifies fill rate, solve for the z that achieves it rather than equating the two measures. Smaller order quantities lower fill rate for the same z because there are more exposure cycles.

## 6. Periodic review (R, S)

Review every R periods and order up to S. The protection interval becomes R + L.

```text
sigma_RL = sqrt((R + L) x sigma_d^2 + d^2 x sigma_LT^2) = sqrt(15 x 144 + 2,304 x 4) = 106.7  (R = 5 days)
S = d x (R + L) + z x sigma_RL = 48 x 15 + 1.645 x 106.7 = 895 (rounded)
Order quantity at review = S - inventory position
```

## 7. Practical adjustments

- **Forecast-based demand**: when demand follows a forecast, use forecast error standard deviation (for example from 1.25 x MAD as an approximation for normal errors) instead of demand standard deviation.
- **Seasonality**: compute d and sigma for the upcoming period, not the annual average.
- **Supplier minimums**: if MOQ exceeds EOQ, order MOQ and recheck shelf life and holding cost.
- **Multi-echelon networks**: single-location formulas overstate total safety stock when upstream stock pools risk; see `supply-chain-management`.
- **New items**: no history; use analogues and review weekly until data exist.
- **Parameter refresh**: recompute when lead time, demand level or variability shifts materially, and at least quarterly for A items.

## 8. Verification snippet (Python standard library)

```python
from math import sqrt
from statistics import NormalDist

N = NormalDist()
D, S, c, i = 12000, 150, 40, 0.25
H = c * i
Q = sqrt(2 * D * S / H)                      # 600.0
d, sd, L, sL = D / 250, 12, 10, 2
sigma_L = sqrt(L * sd**2 + d**2 * sL**2)     # 103.23
z = N.inv_cdf(0.95)                          # 1.645
ss = z * sigma_L                             # 169.8
rop = d * L + ss                             # 649.8
G = N.pdf(z) - z * (1 - N.cdf(z))            # 0.0209
fill = 1 - sigma_L * G / Q                   # 0.9964
print(round(Q), round(sigma_L, 2), round(ss, 1), round(rop, 1), round(fill, 4))
```

Expected output: `600 103.23 169.8 649.8 0.9964`.
