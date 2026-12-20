# Classification and cycle counting

Implementation detail for the `inventory-management` skill.

## 1. ABC classification by annual consumption value

Annual consumption value = annual usage x unit cost. Sort descending, compute cumulative share, then cut. Common cut-offs: A up to about 80 percent of value, B the next 15 percent, C the rest; adjust to the data, and override for critical items.

| Item | Annual value | Share | Cumulative | Class |
|---|---|---|---|---|
| P1 | 180,000 | 37.5 | 37.5 | A |
| P2 | 120,000 | 25.0 | 62.5 | A |
| P3 | 60,000 | 12.5 | 75.0 | A |
| P4 | 30,000 | 6.2 | 81.2 | B |
| P5 | 25,000 | 5.2 | 86.5 | B |
| P6 | 20,000 | 4.2 | 90.6 | B |
| P7 | 15,000 | 3.1 | 93.8 | B |
| P8 | 12,000 | 2.5 | 96.2 | C |
| P9 | 10,000 | 2.1 | 98.3 | C |
| P10 | 8,000 | 1.7 | 100.0 | C |

Total 480,000. Three items carry 75 percent of value. Here P4 crosses 80 percent cumulative; whether it is A or B is a judgement, so record the rule used. Also run an ABC by pick frequency for warehouse slotting and by margin for commercial review; they give different answers for different purposes.

## 2. XYZ classification by variability

Coefficient of variation CoV = standard deviation / mean of demand per period (use the same period length for all items, and enough periods, ideally 12 or more).

| Pattern | Example monthly demand | CoV | Class |
|---|---|---|---|
| Stable | 100, 96, 104, 98, 102, 100 | 0.03 | X |
| Variable | 40, 160, 70, 150, 30, 130 | 0.54 | Y |
| Lumpy or intermittent | 0, 300, 0, 0, 20, 280 | 1.35 | Z |

Typical cut-offs: X below 0.5, Y 0.5 to 1.0, Z above 1.0. The six-period samples above illustrate the arithmetic only; real classification needs a longer history. For intermittent items also record the average interval between demands; a high interval with a stable size calls for different methods than random sizes.

## 3. Cycle-count programme design

Goal: high record accuracy with the least counting effort, catching process errors early.

Frequency by class (example):

| Class | Items | Counts per year | Counts per year total |
|---|---|---|---|
| A | 400 | 12 | 4,800 |
| B | 1,200 | 4 | 4,800 |
| C | 4,400 | 1 | 4,400 |
| Total | 6,000 | | 14,000 |

At 250 counting days this is 56 location-item counts per day. At an assumed 20 counts per counter-hour including travel and recount, it needs about 2.8 counter-hours per day. Measure the actual counting rate before staffing.

Add event-triggered counts:
- Location reaches zero or goes negative in the system.
- Pick shortage or picker-reported discrepancy.
- Large adjustment or high-value movement.
- Before and after a physical relocation or system migration.

Design rules:
- Count blind: counters see location and item, not the system quantity.
- Freeze or cut off transactions for the location during the count, or record the transaction timestamp and reconcile in-flight movements.
- Recount variances above tolerance by a different person before adjusting.
- Separate duties: the person who approves adjustments above threshold does not count or control the stock.

## 4. Accuracy tolerances and measurement

| Class | Tolerance (example) | Target IRA |
|---|---|---|
| A | 0 units (exact) | 98 percent or more |
| B | within 2 percent | 96 percent or more |
| C | within 5 percent | 94 percent or more |

```text
IRA = location-item counts within tolerance / location-item counts performed
```

Example: 37 of 1,000 counts outside tolerance gives IRA 96.3 percent. Report IRA by class and by root cause; also report absolute value of adjustments (gains plus losses), because net adjustment can look small while errors are large.

## 5. Variance investigation sequence

1. Recount (different counter).
2. Check unprocessed transactions: open receipts, picks confirmed but not posted, transfers in transit.
3. Check unit-of-measure and pack-size errors (each vs case).
4. Check neighbouring locations and same item in other locations (put-away errors).
5. Check recent adjustments and returns.
6. Only then adjust, with reason code, and log the root cause category: receiving, put-away, picking, transaction timing, unit of measure, damage, theft suspected, system error.
7. Trend root causes monthly and fix the top process cause.

## 6. Excess and obsolete review

| Bucket | Typical rule (adapt) | Action |
|---|---|---|
| Active | Movement in last 6 months and cover under policy maximum | None |
| Excess | Cover beyond policy maximum (for example more than 12 months of forecast) | Stop ordering, return to supplier, transfer, promote |
| Slow-moving | No movement 6 to 12 months | Review demand, consider disposal options |
| Obsolete | No movement 12 months or more, superseded, expired or unsaleable | Dispose, rework or write down |

Write-down principle under a lower-of-cost-and-NRV framework:

```text
NRV = estimated selling price - estimated costs to complete - estimated costs to sell
Write-down per unit = max(0, cost - NRV)
```

Example: cost 42, expected selling price 50, cost to complete 6, cost to sell 4 gives NRV 40 and a write-down of 2 per unit; on 2,500 units the write-down is 5,000. Assess items individually or in groups of similar items as the framework allows; reassess each period. Finance owns the accounting judgement and posting; the inventory team provides quantities, ageing and price evidence.

## 7. Status model

| Status | Plannable | Pickable | Typical use |
|---|---|---|---|
| Available | Yes | Yes | Normal stock |
| Quality hold | No | No | Awaiting inspection |
| Quarantine | No | No | Suspected nonconformance or recall |
| Damaged | No | No | Awaiting disposition |
| Expired | No | No | Past usable date |
| Customer-owned or consignment | Per agreement | Per agreement | Not on own balance sheet unless the agreement says so |

Status changes out of hold or quarantine require an authorised quality decision recorded against the lot.
