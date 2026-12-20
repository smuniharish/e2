# Slotting, picking and labour

Implementation detail for the `warehouse-operations` skill.

## 1. Activity profile

Extract at least 3 months of order lines (12 months if seasonal) and compute:

| Measure | Why it matters |
|---|---|
| Orders, lines and units per day and per peak hour | Labour and wave sizing |
| Lines per order distribution | Discrete vs batch choice (many single-line orders favour batching) |
| Picks per SKU (not units) | Slotting by travel, since each pick is a visit |
| Units per pick and cube per pick | Location size and replenishment frequency |
| SKU affinity (pairs often ordered together) | Place related SKUs close |
| Inbound pallets and cartons per day and hour | Dock doors, receiving labour, staging |
| Peak-to-average ratios (day, hour) | Capacity buffers |

Pick concentration is usually highly skewed: a small share of SKUs generates most picks. Measure it rather than assume it.

## 2. Cube-per-order index worked ranking

COI = storage space allocated to the SKU / picks per day. Lower COI means more picks per unit of space, so it earns a location closer to the pick start.

| SKU | Space required (cubic feet) | Picks per day | COI | Rank (1 = closest) |
|---|---|---|---|---|
| S4 | 5 | 50 | 0.10 | 1 |
| S2 | 10 | 80 | 0.125 | 2 |
| S1 | 40 | 120 | 0.333 | 3 |
| S3 | 60 | 30 | 2.0 | 4 |
| S5 | 30 | 10 | 3.0 | 5 |

Note that S1 has the most picks but ranks third because it uses much more space; placing it first would push two small, frequently picked SKUs further away. COI ranking is optimal under simplifying assumptions (dedicated storage, travel proportional to distance from a single point); adjust for weight (heavy low), ergonomics (fast movers in the golden zone), hazard segregation, temperature and product affinity.

## 3. Pick-path comparison

Layout: 10 parallel aisles, each 30 m long, aisle centres 3 m apart, depot at the front of aisle 1. An order has picks in aisles 2, 3, 7 and 9 at depths 8, 25, 6 and 12 m.

```text
Horizontal travel (both policies) = 2 x distance to farthest aisle = 2 x (9 - 1) x 3 = 48 m
Traversal: 4 aisles walked fully (even count, so you end at the front) = 4 x 30 = 120 m; total 168 m
Return:    2 x (8 + 25 + 6 + 12) = 102 m;                                        total 150 m
```

With an odd number of aisles to visit, traversal adds a return walk in the last aisle. Return routing wins here because most picks are shallow; with picks deep in most aisles, traversal wins. Fast movers slotted near the aisle front favour return routing; fast movers spread along aisles favour traversal. Test the policy on a sample of real orders rather than one order.

## 4. Forward-pick area sizing logic

For each candidate SKU estimate:
- Saving per pick from the forward area compared with reserve (seconds of travel and search).
- Replenishments per period = units picked per period / units held in the forward slot.
- Cost per replenishment (seconds per trip).

Net benefit = picks x saving per pick - replenishments x cost per replenishment. Rank SKUs by benefit per unit of forward space and add them until space runs out or marginal benefit turns negative. Allocating more space to a SKU reduces its replenishments with diminishing returns; a practical heuristic is to size slots so each fast mover is replenished no more than once per shift.

## 5. Labour planning

```text
Required picker-hours per day = lines per day / lines per picker-hour
Picker-shifts = required hours / productive hours per shift
Planned headcount = picker-shifts x peak factor / (1 - absence and leave allowance)
```

Example: 18,000 lines, 120 lines per picker-hour, 7 productive hours gives 150 hours and 21.4 picker-shifts (round up to 22). With a peak-day factor of 1.3 and 10 percent absence the planned number is 22 x 1.3 / 0.9, about 32 for peak days. Productivity rates must come from time studies or WMS history for the same process, not from vendor brochures. Include indirect work (replenishment, counts, housekeeping, training).

## 6. Dock and staging

Little's law: average units in a stage = arrival rate x average time in the stage.

Example: 40 pallets per hour arriving, average dock-to-stock 3 hours, gives 120 pallets in the receiving area on average. If staging holds 80 pallets, either cut dock-to-stock to 2 hours (80 pallets) or spread arrivals through appointment scheduling. Size for peak hours with variability, not only for the average.

Doors: doors needed = trucks per peak hour x average door occupancy hours, plus a buffer for late arrivals.

## 7. KPI definitions

| KPI | Definition |
|---|---|
| Order accuracy | Orders shipped with correct items, quantities and documents / orders shipped (measured by audits and customer claims) |
| Pick accuracy | Lines picked correctly / lines picked |
| Dock-to-stock time | Median and 90th percentile from arrival to pickable |
| On-time dispatch | Shipments loaded before carrier cut-off / shipments due |
| Lines per labour-hour | Picked lines / direct picking hours |
| Location accuracy | Counted locations matching system / counted locations |
| Damage rate | Units damaged in handling / units handled |
| Safety | Incidents, near misses reported, inspections completed and actions closed |

Avoid rewarding speed alone; pair productivity with accuracy and safety in every review.

## 8. WMS outage fallback checklist

- Printed or offline pick lists for orders already released, refreshed at set intervals while the system is up.
- Pre-printed location and item labels; manual receiving log with time, PO, item, quantity, lot.
- Rules for what can and cannot ship without the system (for example no lot-controlled or hazardous shipments without verified lot capture).
- Reconciliation procedure after recovery: enter or upload transactions in time order, recount affected locations, compare with carrier manifests.
- Roles: who declares the outage, who authorises fallback, who leads reconciliation.
- Rehearse at least annually and after major system changes.

## 9. Receiving checks

- Match against advance ship notice or PO: item, quantity, unit of measure.
- Condition: damage, temperature record where needed, seal numbers.
- Identification: barcodes readable, lot and expiry captured, serial numbers where required.
- Discrepancy handling: record, photograph, notify purchasing and supplier, hold or accept per rules.
- Release: quality hold where inspection is required; otherwise directed put-away immediately to keep dock-to-stock short.
