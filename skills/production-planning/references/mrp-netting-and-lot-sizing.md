# MRP netting and lot sizing

Implementation detail for the `production-planning` skill. Numbers are verified by calculation.

## 1. Record logic

For each period t:

```text
Available before receipts = POH(t-1) + scheduled receipt(t) - gross requirement(t)
If available < safety stock: planned receipt(t) = quantity by lot rule covering at least (safety stock - available)
POH(t) = available + planned receipt(t)
Planned order release(t - lead time) = planned receipt(t)
```

Scheduled receipts are open orders already released; planned receipts are system proposals. Process levels top-down: an end item's planned releases, multiplied by BOM quantity per (and divided by yield), become the gross requirements of its components in the same period.

## 2. Worked example inputs

| Parameter | Value |
|---|---|
| Gross requirements, weeks 1 to 8 | 0, 120, 0, 150, 80, 0, 200, 100 |
| On hand at start | 180 |
| Scheduled receipt | 50 in week 2 |
| Safety stock | 20 |
| Lead time | 2 weeks |
| Setup (ordering) cost | 100 per order |
| Holding cost | 0.5 per unit per week, on ending projected on hand |

## 3. Lot-for-lot

| Week | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| Gross requirement | 0 | 120 | 0 | 150 | 80 | 0 | 200 | 100 |
| Scheduled receipt | | 50 | | | | | | |
| Planned receipt | | | | 60 | 80 | | 200 | 100 |
| Projected on hand (180) | 180 | 110 | 110 | 20 | 20 | 20 | 20 | 20 |
| Planned release | | 60 | 80 | | 200 | 100 | | |

Cost: 4 setups x 100 = 400; holding = 0.5 x (180+110+110+20+20+20+20+20) = 0.5 x 500 = 250; total 650.

## 4. Fixed order quantity 250

| Week | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| Planned receipt | | | | 250 | | | 250 | |
| Projected on hand | 180 | 110 | 110 | 210 | 130 | 130 | 180 | 80 |
| Planned release | | 250 | | | 250 | | | |

Cost: 2 x 100 = 200; holding 0.5 x 1,130 = 565; total 765. Fewer setups, but large leftovers carried for weeks.

## 5. Periodic order quantity (3 periods)

Each order covers the net requirements of the period in which it is needed and the next two.

| Week | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| Planned receipt | | | | 140 | | | 300 | |
| Projected on hand | 180 | 110 | 110 | 100 | 20 | 20 | 120 | 20 |
| Planned release | | 140 | | | 300 | | | |

Week 4 order = 150 + 80 + 0 + 20 safety - 110 available = 140. Week 7 order = 200 + 100 (horizon ends at week 8). Cost: 200 + 0.5 x 680 = 540; total 540, the lowest of the three here.

The ranking depends on the ratio of setup to holding cost and on demand pattern; recompute for each item family rather than adopting one rule everywhere. An approximate periodic interval is EOQ / average demand per period.

## 6. Lot-sizing rules summary

| Rule | Logic | Strength | Weakness |
|---|---|---|---|
| Lot-for-lot | Order exactly net requirement | Minimum inventory, simple | Many setups |
| Fixed order quantity | Order a set quantity (or multiples) | Matches pack sizes, setup economics | Leftover stock, lumpiness downstream |
| Economic order quantity | Fixed quantity from setup and holding costs | Good for steady demand | Assumes constant demand |
| Periodic order quantity | Cover a fixed number of periods | Adapts quantity to demand | Choice of period count |
| Dynamic methods (least unit cost, part-period balancing, optimal dynamic programming) | Search combinations of periods | Lower cost on lumpy demand | More nervous when demand changes |

Apply order modifiers (minimum, maximum, multiple, scrap and yield factors) after the core rule.

## 7. Time fences

| Zone | Typical horizon | Change rule |
|---|---|---|
| Frozen | Within cumulative lead time of final assembly or the shortest firm commitment | Changes only with senior approval and cost recorded |
| Slushy (trading) | Beyond frozen, within material lead time | Trade-offs: add one order only by moving another |
| Free | Beyond cumulative lead time | Planning system may change freely |

Track plan stability (share of MPS quantities changed within each zone) as a measure of discipline.

## 8. Pegging and exception messages

- **Pegging** links each component requirement to the parent orders that caused it; use it to see which customer orders a shortage affects.
- **Firm planned orders** stop the system rescheduling an order automatically; use sparingly and review regularly.
- Typical action messages:
  - Release: planned order's release date is today or past.
  - Expedite (reschedule in): an open order is needed earlier than its due date.
  - De-expedite (reschedule out): an open order is due earlier than needed.
  - Cancel: an open order is no longer needed.
  - Past due: release or due date earlier than today.

Process messages by exception, highest value and nearest date first. Dampen small reschedule messages (tolerance days or quantities) to reduce nervousness.

## 9. Data accuracy checks before trusting MRP

- BOM: sample assemblies against the physical build or engineering release; quantity per, units of measure, effectivity dates.
- Routing: setup and run times compared with recorded actuals.
- Lead times: planned vs actual distribution for purchased and made items.
- Inventory: record accuracy by cycle counting (see `inventory-management`).
- Open orders: stale or completed orders not closed inflate supply.
