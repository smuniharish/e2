# Inventory accuracy problem and seasonal stock valuation

## 1. What 96 percent hides
A single 96 percent figure is an average across all counts. It says nothing about *where* the errors are or how large they are. Repeated negative balances in one fast-moving zone show a systematic **process or transaction-timing fault**, not random counting noise. Three points matter:
- Fast movers are usually A items by value or pick frequency. Their tolerance should be **zero units** with an IRA target of 98 percent or better. Because the measure is a count of hits, many accurate C-item counts can mask a poor A-zone.
- A negative system balance means more was issued than the system thinks was received or put away. Allowing negatives hides the real sequencing error.
- Net adjustments can look small while gross errors are large. Gains in one location can offset losses in another.

**First step:** recut the IRA by zone, by ABC class and by location-item. Report gross (absolute) adjustment value as well as net, and list the negative-balance events with timestamps.

## 2. Investigating the fast-moving zone
Work through the variance sequence before adjusting anything:
1. **Recount** each negative or variance location blind, using a different counter.
2. **Transaction timing.** Compare pick-confirm times with receipt and put-away posting times. A common pattern in fast zones is stock replenished physically from reserve but the transfer posted late (or batched). Picks then drive the system balance negative until the transfer posts. Also check backflush, wave releases and RF scans that are queued offline.
3. **Unit of measure and pack size.** Are receipts booked in cases and picks in each units, or has a pack-size change not been reflected in the conversion table?
4. **Put-away and slotting errors.** Check neighbouring locations and other locations for the same SKU. Look for look-alike SKUs placed side by side, which gives paired gain/loss variances.
5. **Picking practice.** Look for short-pick handling, pick-from-wrong-location overrides and "pick and fix later" habits under pressure.
6. **Returns, damage and scrap** that are handled physically but not recorded.
7. **Shrinkage.** If losses are one-directional, concentrated and unexplained after the checks above, escalate privately to the designated loss-prevention or audit authority. Do not state it in team reports.

Tag each finding with a root-cause category: receiving, put-away, picking, transaction timing, UoM, damage, suspected theft or system. Trend these monthly and fix the top cause, rather than adjusting and moving on.

## 3. Corrective counting programme
| Element | Design |
|---|---|
| Stratification | ABC by value **and** by pick frequency; the fast zone is counted as A even if some SKUs are B by value |
| Frequency | Fast-zone A: weekly or bi-weekly for the next 8-12 weeks, then monthly once IRA ≥98% for three consecutive periods. B quarterly, C annually |
| Event-triggered counts | Any location reaching zero or going negative; pick shortages; picker-reported discrepancies; large adjustments; before and after slot moves |
| Method | Blind counts; freeze the location or record a count timestamp and reconcile in-flight moves |
| Tolerances | A: 0 units. B: ±2%. C: ±5% |
| Recount | Above tolerance → independent recount before any adjustment |
| Approval | Adjustments above a value threshold approved by someone who neither counts nor controls the stock |
| Reporting | IRA by zone and class, gross and net adjustment value, root-cause Pareto, number of negative-balance events |

Size the workload from the measured counts per hour before committing labour. The zero-balance trigger counts are cheap, because the location is nearly empty.

## 4. Preventive controls
- **Block negative balances** in the WMS/ERP. A pick that would go negative stops and raises a discrepancy task instead of posting.
- Require **real-time confirmation of replenishment moves** (scan at pick-from-reserve and at drop) before the forward location can be picked. Retire batch posting.
- Use scan-based picking with location *and* item verification, and capture short-picks with reason codes.
- Lock UoM conversion tables, and put pack-size changes through master-data approval with an audit trail.
- Separate duties for adjustments, with a monthly review of adjustments by user.
- Reconcile WMS, ERP and ledger quantities and values every period, and explain every reconciling item.

**Acceptance:** zero negative-balance events for four consecutive weeks, fast-zone IRA ≥98%, and the top root cause closed with evidence.

## 5. Accounting for the seasonal stock
Under IFRS (IAS 2), inventory is carried at the **lower of cost and net realisable value (NRV)**:

`NRV = estimated selling price − costs to complete − costs to sell`

A selling price below cost means a write-down is needed. The write-down is usually **larger than the simple price gap**, because selling costs also come off. Worked illustration with assumed figures:

| | Per unit |
|---|---|
| Cost (FIFO or weighted average, including freight-in and conversion) | 30.00 |
| Expected selling price after the market drop | 27.00 |
| Costs to sell (commission, freight-out, markdown handling) | 2.00 |
| NRV | 25.00 |
| Write-down | 5.00 |

With 4,000 units, the write-down is **20,000**, expensed in the current period, usually in cost of sales.

Points to get right:
- **Use evidence at the reporting date**, such as current price lists, achieved prices and committed sale orders. Events after the period that confirm conditions at the reporting date are considered. Stock under firm sales contracts uses the contract price.
- **Measure item by item**, or by groups of similar items. Do not offset the loss against profitable unrelated lines or a whole category.
- **Include all costs to sell**, plus any clearance markdowns that must be offered to sell the stock before season end. If the stock will be held until next season, include holding costs, the risk of further decline and the ageing of the product.
- **Reversal.** Under IFRS, if the price recovers in a later period, the write-down is reversed up to the original cost. Other frameworks may differ (for example, US GAAP lower-of-cost-or-NRV does not permit reversal), so confirm the applicable framework locally.
- **Disclosure** of the write-down amount and any reversals.

**Operational actions for the seasonal batch:** stop further purchasing and cancel open orders if possible. Compare clearance now, return to supplier, holding for next season, and transfer to channels with better prices, using expected net recovery for each option. Record status and ageing so the stock is not hidden in active codes.

## 6. Handoffs and limitations
- Finance owns the NRV judgement and the journal. Inventory provides quantities, cost layers, ageing and price evidence.
- Suspected theft goes to the designated authority.
- The figures above are illustrative. Actual cost, price and selling-cost data are needed, and the approach should be confirmed with a qualified accountant under the entity's framework.
