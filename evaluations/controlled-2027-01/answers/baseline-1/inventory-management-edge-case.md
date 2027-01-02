# Inventory accuracy investigation, corrective counting and seasonal stock valuation

## 1. Why 96 percent overall accuracy is misleading

An aggregate record-accuracy figure can hide concentrated failures:
- It is usually measured by location or SKU **count**, not weighted by velocity or value. Slow movers count accurately, so they dilute the errors in a small, fast-moving zone where most transactions and stock-outs happen.
- The tolerance definition matters. A ±5 percent tolerance may pass records that are regularly wrong on high-volume SKUs.

Report accuracy **by zone, by ABC class (velocity and value), and by transaction type**. Also track the absolute units adjusted and the value of adjustments, not just the percentage of locations correct.

## 2. Diagnosing the repeated negative balances

A negative on-hand balance means the system recorded more issues than receipts plus opening stock. The physical stock was real, because someone picked it. Likely causes, roughly in order of frequency:

| Hypothesis | Evidence to check |
|---|---|
| Receipts not posted, or posted late (goods put away and picked before the GR is confirmed) | Time gap between the physical receipt or ASN and the system GR; negatives that clear when the GR posts |
| Put-away to the wrong location (stock physically in the fast zone, recorded elsewhere) | Matching positive variances in neighbouring or overflow locations for the same SKU |
| Picks confirmed from a different bin than the one directed, or substitution picking | Picker confirmation logs, scan compliance rate, manual overrides |
| Replenishment moves not scanned (forklift drops into pick faces) | Replenishment tasks vs actual pick-face quantities |
| Unit-of-measure or pack-size errors (case vs each) | Negatives in multiples of the case quantity |
| Backflush or auto-consumption, kit/BOM errors | Component negatives linked to assembly postings |
| System configuration allows negative stock | ERP/WMS setting; negatives should be blocked or at least alerted |
| Timing of the count itself (counting during active picking without freezing) | Counts taken while transactions in flight |
| Theft or damage not recorded | Persistent net loss with no offsetting variance |

**Method:**
- Pull the transaction history (receipts, moves, picks, adjustments) for the affected SKUs and locations over the last 60–90 days.
- Reconcile each negative event to the last known good count.
- Do a **root-cause analysis per adjustment**. Classify each adjustment by reason code and stop allowing a generic "count adjustment" code.
- Walk the process (gemba): watch receiving, put-away and replenishment in that zone across shifts.
- Check whether the negatives cluster by shift, by user, by handheld device or by time of day.

## 3. Corrective counting programme

- **Immediate:** do a wall-to-wall or zone-freeze count of the fast-moving zone and its replenishment and overflow locations. Block transactions during the count or use cut-off controls. Use blind counts, where counters do not see the system quantity. Recount any variance above threshold with a different counter before posting.
- **Ongoing cycle counting:**
  - use velocity- and value-based frequency: A items monthly or weekly, B quarterly, C twice a year
  - add **exception-triggered counts**: on a negative balance, a zero-pick or short pick, a location that reads empty but the system says it has stock, and counts at low points (count when the location is nearly empty, which is cheap and accurate)
  - track accuracy by zone with a tighter tolerance for A items (for example ±0 units or ±1 percent)
- **Control counts:** each week, recount a sample of posted adjustments to check the quality of the counting itself.

## 4. Process and system controls

- Block negative inventory in the WMS/ERP, or at minimum raise an alert and hold the pick for investigation.
- Enforce scan-to-confirm on put-away, replenishment and picks (location and item barcode). Track scan-compliance KPIs.
- Receipts must be posted before stock can be put away or picked. Use a receiving staging status.
- Keep segregation of duties: counters should not approve their own adjustments. Set value thresholds for adjustment approval, with supervisor and finance sign-off above the limit.
- Require mandatory reason codes. Review net adjustments weekly by SKU, zone and user.
- Train staff and set up feedback loops. Fix the root cause, not just the balance.
- KPIs to track:
  - inventory record accuracy weighted by velocity
  - number of negative events
  - adjustment value as a percentage of throughput
  - short picks

## 5. Accounting treatment of the seasonal stock (price below cost)

**Principle:** inventory is measured at the **lower of cost and net realisable value (NRV)**. This applies under IAS 2, and under US GAAP ASC 330 for FIFO and weighted-average costing (LIFO and retail method use lower of cost or market).

**Steps**
1. **Estimate NRV.** NRV = estimated selling price in the ordinary course of business, less estimated costs of completion and costs to sell (freight out, commissions, markdown-related selling costs). Use conditions at the reporting date. Use evidence from after the reporting date only where it confirms conditions that already existed.
2. **Compare item by item**, or by group of similar items. Do not offset the loss against profitable unrelated lines.
3. **Write down** to NRV where NRV is below cost. Record the loss as an expense in cost of sales in the period it occurs: Dr Cost of sales (inventory write-down), Cr Inventory, or a valuation allowance.
4. **Consider whether the stock will sell at all.** Seasonal goods may need a further write-down if they are likely to be unsold or obsolete by season end. You may decide to hold the stock for next season, with its carrying and storage costs and obsolescence risk. Before writing down, also check whether the stock will be used in a way that recovers cost, such as bundles or other channels.
5. **Reversals:**
   - IFRS requires the write-down to be reversed, up to the original cost, if NRV later recovers.
   - US GAAP (ASC 330) does **not** allow reversal within the fiscal year after year-end. A write-down creates a new cost basis. Interim-period write-downs can be recovered within the same fiscal year if the decline is temporary.
6. **Disclosure:**
   - the amount of write-downs, any reversals and the circumstances
   - the carrying amount of inventory held at NRV
7. **Tax:** check local rules on deductibility of the write-down. Deferred tax may arise.

Also confirm the **cost** is correct before comparing to NRV: unit costs must include freight-in and duties. Given the count problems, reconcile quantities first. A write-down applied to wrong quantities is wrong twice.

## 6. Priorities

1. Freeze-count the fast zone and fix the balances.
2. Run root-cause analysis on the negatives and implement scan and negative-stock controls.
3. Roll out the velocity-weighted cycle counting programme.
4. Perform the NRV assessment before the period close, documented with price evidence, and get finance and auditor sign-off.
