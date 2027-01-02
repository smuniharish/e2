# Inventory Accuracy Investigation and Seasonal Stock Write-down

## 1. Why 96% overall accuracy is misleading

An aggregate accuracy figure hides where the errors are. If most SKUs sit quietly in reserve storage, they inflate the average while a small, fast-moving zone carries most of the operational damage. Before acting, define accuracy consistently:

- **Measure by location/SKU count, not value net of offsets.** Report the percentage of counted locations where the system quantity equals the physical quantity within a tolerance (for example 0 units for A items). Netting overs and unders by value hides the problem.
- **Segment it** by zone, ABC class, velocity, picker and shift. Expect the fast zone to be far below 96%.
- Also track **absolute unit variance** and the **count of negative-balance events** per week.

## 2. Diagnosing the repeated negative balances

A negative on-hand balance means the system let an issue (pick, consumption, transfer) post before it had the matching receipt or putaway. Repeated negatives in one zone point to process and timing causes more than to theft. Investigate:

| Hypothesis | Evidence to pull |
|---|---|
| Picks posted before putaway/replenishment is confirmed (replen moves done physically but scanned late or not at all) | Transaction timestamps: pick before replen-confirm on the same location |
| Picking from the wrong location or substitute SKU (look-alike items, adjacent slots) | Matching positive variances on neighbouring locations/SKUs |
| Unit-of-measure errors (case vs each) | Variance in multiples of the case pack |
| Receiving errors (short/over received, ASN accepted without scan) | Receipt vs PO vs supplier invoice |
| Returns/damages not recorded, or recorded to the wrong location | Returns log vs system |
| Batch/backflush timing or interface lag (WMS–ERP) | Interface queue delays at peak |
| System config allowing negative stock | WMS setting "allow negative inventory" |
| Shrinkage | Persistent unexplained net losses after the above are eliminated |

**Method:** take the last 4–8 weeks of negatives, reconstruct the transaction history for 20–30 SKU/locations (a root-cause sample), and classify each by cause. Go and watch the process on the floor during peak (a gemba walk): replenishment, picking and scanning discipline.

## 3. Corrective counting programme

- **Immediate:** do a wall-to-wall or zone-blind count of the fast zone with the zone frozen (or with cut-off controls), reconcile it, and post adjustments with approval.
- **Ongoing cycle counting:** use ABC/velocity-based frequency. Count A items in the fast zone weekly (or daily for the top movers), B items monthly, C items quarterly.
- **Trigger counts:** count automatically on a negative balance, a zero-pick, a short pick, a location emptied ("count at zero" confirmation), and variances above a threshold.
- **Blind counts:** counters don't see the system quantity. Recount any variance above tolerance, using a different counter.
- **Timing controls:** count during quiet periods, or lock the location for the duration of the count. Handle transactions that are in flight.

## 4. Preventive controls

- **Disallow negative inventory** in the WMS. Force an exception workflow (a short pick plus an immediate count) instead.
- Make replenishment moves **scan-confirmed** (source and destination) before the pick face becomes available.
- Require **location and item scan verification** at pick, and reslot look-alike SKUs apart.
- **Separate duties:** counters don't post their own adjustments. Set adjustment approval thresholds by value, and review adjustment reasons regularly.
- Use receiving scan and ASN matching, and UOM master-data validation.
- Report weekly KPIs: location accuracy by zone, number of negative events, adjustment value, and root-cause Pareto.
- Train staff and give per-shift feedback. Correlate errors with picker IDs for coaching, not blame.

## 5. Accounting treatment: seasonal stock with selling price below cost

Inventory is measured at the **lower of cost and net realisable value (NRV)** under IAS 2. Under US GAAP (ASC 330), for FIFO/average-cost inventory it is also the lower of cost and NRV. LIFO and retail-method inventory use lower of cost or market.

**Steps**
1. **Estimate NRV** = estimated selling price in the ordinary course of business − estimated costs of completion − estimated costs to sell (commissions, freight out, packaging, markdown promotions). Use evidence available at the reporting date, including post-period sales that confirm conditions existing at that date.
2. Compare item by item, or by groups of similar items. Don't offset against other profitable product lines.
3. **Write down** to NRV: Dr Cost of sales (or inventory write-down expense), Cr Inventory (or an inventory allowance). Recognise it in the period the decline occurs.
4. **Reversal:** under IFRS, reverse the write-down (limited to the original cost) if NRV recovers while the stock is still held. Under US GAAP, the written-down value becomes the new cost basis and **no reversal** is allowed.
5. **Disclosure:** disclose the write-down amount (and any reversal under IFRS) if material, along with the circumstances.

**Worked example:** 1,000 units at cost 20. Expected selling price after the market drop is 18, and selling costs are 1.5, so NRV = 16.50. Write-down = 1,000 × 3.50 = **3,500**.

**Considerations:**
- If the stock will be held for next season, use the expected selling price next season, less holding and selling costs, and document the basis.
- Factor in the obsolescence risk for seasonal items, and any supplier price protection or return rights, which may reduce the loss.
- Fix the count variances **before** valuation, so you value the correct quantity.
- Agree the estimate and methodology with finance/controllership and the auditors.

## 6. Commercial actions
Options include markdown or clearance, bundling, a channel shift (outlet, jobbers), a return to the vendor, or holding for next season if that is cheaper than the markdown. Compare the net cash recovery of each against holding costs.

## 7. Timeline
- Week 1: root-cause sample, fast-zone full count, disable negative stock, NRV assessment.
- Weeks 2–4: implement scan-confirmed replenishment, trigger counts, reslotting.
- Month 2 onward: monitor zone-level accuracy (target ≥ 98–99% for A locations) and the trend in negative events.
