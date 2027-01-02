# Inventory accuracy: negative balances in the fast-pick zone, and how to value the seasonal stock

## 1. What the numbers are hiding
An overall inventory record accuracy (IRA) of 96 percent looks healthy, but the average is misleading:
- **The average dilutes the problem.** Slow C-class locations, which rarely move and so rarely go wrong, pull the figure up. The fast-moving zone is probably well below target. It may also hold a large share of the A items, whose tolerance should be **0 units** with a target IRA of 98 percent or more.
- **Net adjustments can look small while errors are large.** Gains in one location can offset losses in another.
- **A negative balance is not a count variance. It is a process failure.** Stock cannot physically be negative, so a transaction was posted in the wrong order, to the wrong location or in the wrong unit. Repeated negatives point to a systematic cause, not random miscounts.

**First step: re-cut the data.** Report IRA by zone, by ABC class and by root cause. Report both the absolute value of adjustments (gains plus losses) and the net value. Count how often negatives occur in each location-item and when in the shift they happen.

## 2. Investigating the negative balances
Work through the likely causes in this order, using the transaction history for the affected location-items:

| Hypothesis | Evidence to look for | Typical fix |
|---|---|---|
| **Transaction timing**: picks confirmed before replenishment or put-away is posted | A negative balance followed within minutes or hours by a replenishment into the same location that brings it back to zero or positive | Post put-away and replenishment on scan, in real time; stop batch uploads; block picks from unconfirmed quantities |
| **Put-away into the wrong location** | A matching positive variance on the same item in a neighbouring or overflow location | Confirm location by scan at put-away; check digits on location labels |
| **Pick from the wrong location or item** (a look-alike SKU) | Paired variances between similar SKUs | Scan to confirm item and location at pick; re-slot look-alike SKUs apart |
| **Unit-of-measure errors** (each vs inner vs case) | Variances that are multiples of the pack size | Enforce the UoM conversion table; scan-based UoM checks |
| **Backflush or auto-consumption** | Deductions with no physical pick behind them | Align the deduction point with the physical event |
| **Unrecorded returns, damage or scrap** | Variances that cluster after returns processing | Require reason-coded transactions before the stock is moved |
| **Theft or shrink** | Steady, one-directional losses on high-value or attractive items with no process explanation | Escalate to the designated authority; do not just adjust the balance |

**Investigation routine for each variance:**
1. Recount by a different counter.
2. Check open receipts, picks and transfers.
3. Check UoM.
4. Check neighbouring locations and other locations holding the same item.
5. Check recent adjustments.
6. Only then adjust, with a reason code and a root-cause category.

Trend the categories each month, fix the top cause first and measure whether the rate of negatives falls.

## 3. Corrective counting programme
- **Make counting risk-based and zone-aware:**
  - A items and fast-zone locations: count at least monthly. Count weekly for the worst 20 locations until they run clean for 8 consecutive weeks.
  - B items: quarterly.
  - C items: annually.
- **Add event-triggered counts:**
  - whenever a location hits zero or goes negative (a zero-balance check at pick time is a cheap way to do this);
  - whenever a picker reports a shortage;
  - after any large adjustment;
  - before and after re-slotting.
- **Count method:**
  - Count blind: the counter sees item and location but not the system quantity.
  - Freeze transactions on the location, or timestamp the count and reconcile in-flight movements. In a fast zone, count in low-activity windows.
  - If a variance is above tolerance, a second person recounts.
- **Tolerances:** A items exact (0 units), B within 2 percent, C within 5 percent. Set targets by class (A 98 percent, B 96 percent, C 94 percent) and report the fast zone separately.
- **Workload:** size the counting effort from your measured counting rate. For example, 56 counts per day at about 20 counts per hour is roughly 3 counter-hours per day. Add a buffer for event-triggered counts in the fast zone.

## 4. Preventive controls
- **Block negative balances in the system.** Without a block, the real error stays hidden. With it, a pick that would drive stock negative stops and triggers a count.
- Record every movement when it physically happens, confirmed by scan, with reason codes.
- **Segregation of duties:** adjustments above a value threshold must be approved by someone who neither counts nor controls the stock. Review adjustments by user and by reason code.
- Use status control so that damaged, held or returns-pending stock can never be picked or planned.
- Reconcile physical, warehouse-system and ledger quantities and values every period, and explain every reconciling item.
- Set up a KPI dashboard covering IRA by zone and class, the number of negatives per week, absolute adjustment value, and root-cause Pareto.

## 5. Accounting treatment for the seasonal stock
Under a lower-of-cost-and-net-realisable-value rule (for example IAS 2 under IFRS; confirm which framework applies locally), inventory is carried at **the lower of cost and NRV**:

```text
NRV = estimated selling price - costs to complete - costs to sell
Write-down per unit = max(0, cost - NRV)
```

- The selling price is now **below cost**. NRV is lower still once you deduct costs to sell (freight, commissions, markdown or promotion costs, and any repackaging or refurbishment). A write-down is therefore required.
- **Use current evidence for the estimate:** recent and post-period-end selling prices, committed orders, the planned markdown path and the expected disposal channel (outlet, jobber, liquidation). Estimates must reflect conditions at the reporting date. Events after period end count when they confirm those conditions.
- **Worked illustration (hypothetical figures):** unit cost 42, expected selling price 38, costs to sell 4. NRV is 34, so the write-down is 8 per unit. On 2,500 units that is 20,000.
- Assess items one by one, or in groups of similar items where the framework allows. Do not offset this loss against gains on unrelated profitable lines.
- **Recognise the write-down as an expense in the period** the value falls. Reassess every period. If the market recovers, IFRS permits a reversal, limited to the original write-down, whereas US GAAP does not allow a reversal once inventory is written down. This is a difference between frameworks, so confirm it.
- **Operational actions:**
  - Stop replenishment of the affected lines.
  - Decide how to clear the stock (promotion, return to the supplier if the contract allows, transfer to other channels, hold until next season if it will not become obsolete), and weigh the holding costs of any option.
  - Check that none of this stock is sitting in held or damaged status and being overlooked.

**Handoff to finance:** the inventory team supplies quantities by lot and location, ageing, cost layers and evidence for selling prices and costs to sell. Finance owns the NRV judgement, approves the provision and posts the journal. The inventory team does not post entries.

## 6. Next steps and success criteria
| Week | Action | Success measure |
|---|---|---|
| 1 | Re-cut IRA by zone and class; pull transaction logs for locations that went negative | Baseline and top 3 root causes identified |
| 2-4 | Negative-stock block, scan confirmation, weekly counts in the fast zone | Negatives per week falling |
| 4-8 | Fix the top root cause; review the adjustment approval control | Fast-zone A-item IRA of 98 percent or more |
| Month-end | NRV review approved by finance; clearance plan in place | Write-down posted with supporting evidence |

If adjustments show a pattern that processes cannot explain, escalate for a possible theft or fraud investigation.
