# Inventory accuracy investigation and seasonal stock valuation

## 1. What the numbers are telling us
The 96% overall record accuracy (IRA) is a **blended average, and it hides the problem**. Most counted location-items are slow C-class lines that rarely change, so they pass easily. Repeated negative balances in the fast-moving zone are a process signal, not noise: the system issued stock it did not think it had. That happens when goods are physically picked before the system has received or put them away, or when movements are posted against the wrong location, item or unit of measure.

Restate the measurement before acting:
- Report IRA **by class and by zone**, with class tolerances: A exact (0 units), B ±2%, C ±5%. Targets: A ≥98%, B ≥96%, C ≥94%.
- Report the **absolute** value of adjustments (gains + losses), not the net. A fast zone can show near-zero net adjustment while hundreds of units swing in both directions.
- Count negative-balance events per location-item per week as a separate KPI.

Illustration: 1,000 counts with 40 misses gives 96.0%. If 30 of those misses sit in 150 fast-zone counts, the fast zone's IRA is **80%**.

## 2. Investigation (root cause before adjustment)
Pull 8–12 weeks of transaction history for the affected location-items and classify every negative event.

| Hypothesis | Evidence to check | Typical fix |
|---|---|---|
| Transaction timing: picks confirmed before receipt or put-away posted; replenishment moves not confirmed | Timestamps: issue before receipt/transfer-in on the same item-location | Enforce put-away confirmation before the stock is pickable; real-time RF scanning |
| Put-away to the wrong location, or overflow not recorded | The same item shows a positive variance in neighbouring or overflow locations | Scan-to-location, restrict overflow to system-directed locations |
| Picking the wrong item or location (look-alike SKUs) | Paired +/- variances on similar SKUs | Scan-to-pick, re-slot look-alikes apart |
| Unit-of-measure / pack errors (each vs case) | Variances in multiples of the pack size | UoM conversion validation, pack-level barcodes |
| Unrecorded returns, damages, scrap | Positive then negative swings; damage bins not in system | Reason-coded returns/damage transactions at the point of event |
| Backflush or system-allocated issues | Negatives created by batch jobs | Fix sequence; backflush only from a validated location |
| Theft or shrink | Persistent one-directional losses on high-value items | Escalate to the designated authority; do not self-investigate suspected individuals |

Follow this order for each variance: **recount by a different person**, check open or in-flight transactions, UoM, neighbouring and alternate locations, and recent adjustments. Only then adjust, with a reason code and a root-cause category. Trend the root causes monthly and fix the top cause.

## 3. Corrective counting programme
**Immediate (weeks 1–2):**
- Wall-to-wall **blind count of the fast-moving zone**, with transactions frozen per location (or timestamp cut-off and reconciliation of in-flight moves).
- Two-person recount above tolerance. Adjustments above a value threshold are approved by someone independent of counting and stock custody.

**Ongoing, risk-based:**
- Class A and fast-zone items: at least monthly. Consider weekly for the worst 50 location-items until their IRA holds at ≥98% for 8 weeks.
- B quarterly, C annually (example: 400 A × 12 + 1,200 B × 4 + 4,400 C × 1 ≈ 14,000 counts a year, or about 56 a day). Measure your actual counting rate before staffing.
- **Event-triggered counts:** any location going to zero or negative, pick shortages, large adjustments, and before and after relocation.
- Counts are blind. Counters never see the system quantity.

## 4. Preventive controls
- **Block negative balances** in the system. Shortages should stop the pick and trigger a count, not be posted.
- Record every movement at the point it happens (receipt, put-away, replenishment, pick, return, scrap) with reason codes.
- Status-controlled availability: stock in quality hold or damaged status is not pickable.
- Master-data controls over UoM and pack sizes, with approval and an audit trail.
- Separation of duties between counter, custodian and adjustment approver.
- Monthly three-way reconciliation of physical, warehouse system and ledger quantities and values, with reconciling items explained.
- Review the KPI dashboard weekly: IRA by class/zone, absolute adjustment value, negative events, and top root causes.

## 5. Seasonal stock: accounting treatment
**Principle (IFRS, IAS 2):** carry inventory at the **lower of cost and net realisable value (NRV)**.

```text
NRV = estimated selling price - costs to complete - costs to sell
Write-down per unit = max(0, cost - NRV)
```

Because the selling price is already below cost, NRV is lower still once selling costs are deducted (commissions, freight out, markdown promotions, and any repacking). The write-down is therefore **larger than the simple price-minus-cost gap**.

Illustration: cost 30, expected selling price 27, selling and distribution costs 2 → NRV 25 → write-down 5/unit. On 4,000 units that is **20,000**, expensed in the current period (cost of sales).

Evidence and judgement points:
- Use the price **expected to be realised** at the reporting date: current market quotes, markdown plan, sell-through rates, and the channel (clearance vs full price). Include events after the reporting date that confirm conditions at that date.
- If part of the batch will sell after the season, or only through clearance, model each tranche separately. Consider holding costs and further price decay for carry-over stock.
- Assess item by item, or in groups of similar items. Do not offset against other profitable lines.
- **Reassess each period.** Under IAS 2, if NRV later recovers, the write-down is reversed, but only up to the original cost.
- **Other frameworks differ.** Under US GAAP (ASC 330), FIFO and average-cost items use lower of cost and NRV, but a write-down sets a new cost basis and is **not reversed**. LIFO and retail-method items follow different rules. Confirm the framework and cost formula with a qualified accountant.
- Also check for **onerous purchase commitments** on further seasonal stock, and for supplier price protection or return rights that could reduce the loss.

**Operational actions:** stop replenishment, consider return-to-vendor, transfer to higher-price channels or stores, bundle, or plan clearance. Tag the stock in the aged-stock report, and include it in the excess and obsolete review.

## 6. Handoffs and limitations
- **Finance** owns the NRV judgement and posting of the write-down. Inventory provides quantities, ageing, the price evidence and costs to sell.
- Suspected theft goes to the designated authority.
- The figures above are illustrative. Actual IRA by zone and NRV inputs must come from your system and market data. No counts or calculations on real data have been performed yet.
