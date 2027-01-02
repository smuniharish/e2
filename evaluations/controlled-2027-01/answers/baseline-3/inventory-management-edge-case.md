# Inventory accuracy investigation and seasonal stock valuation

## 1. Why 96% overall accuracy is misleading
A headline 96% record accuracy is an average. It hides the fact that errors concentrate where the volume and value are. Repeated **negative on-hand balances** are a hard signal that the system issued stock it did not know it had. Physically that is impossible, so a transaction is missing, late or mis-posted. Questions to answer first:

- How is accuracy measured: by location, by SKU or by units? Is there a tolerance, and is it weighted by value? A zone with low counts of many slow SKUs can inflate the average.
- What is the accuracy **in the fast-moving zone alone**, and what share of picks and value flows through it?
- Are negatives allowed by the system configuration? If they are, they are being accepted silently.

Recalculate accuracy by zone, by ABC class and by value, using a strict definition: location plus SKU plus quantity all match within tolerance. Then track "negative balance events per week" as a separate KPI.

## 2. Root-cause investigation (fast-moving zone)
Take a sample of the SKUs and locations that went negative and reconstruct the transaction history around each event. Typical causes to test:

| Hypothesis | Evidence to look for |
|---|---|
| **Timing / latency**: picks confirmed before receipts or replenishment moves are posted | Negatives that self-correct within hours; replenishment task confirmed late; batch interfaces |
| **Unrecorded replenishment**: stock moved from reserve to the pick face without a transfer scan | Reserve shows a surplus while the pick face shows a deficit for the same SKU |
| **Mis-picks / substitutions** of look-alike SKUs | Paired positive and negative variances on adjacent or similar SKUs |
| **Unit of measure errors** (case vs each) | Variances in multiples of pack size |
| **Receiving errors** (wrong quantity, received to the wrong location, ASN accepted blind) | Variance traced back to one receipt; supplier pattern |
| **Returns / damages / write-offs not posted** | Damaged bins, manual adjustments backlog |
| **Counting during activity** (cut-off errors) | Count variances that reverse on the next count |
| **Shrinkage / theft** | Persistent losses in high-value, portable SKUs; no offsetting positives |
| **Location master-data issues** (overflow, mixed-SKU bins) | SKUs in undefined locations |

Method: run a Pareto analysis of variance value by cause, go to the gemba (observe picking and replenishment on each shift), interview operators, and compare system timestamps with scan logs. Use 5-Whys on the top causes.

## 3. Corrective counting programme
- **Immediate**: run a wall-to-wall count of the fast-moving zone and its reserve locations with activity frozen or cut-off controlled. Use blind counts, recount any variance above tolerance with a second counter, and investigate before adjusting.
- **Ongoing cycle counting** with ABC frequency weighted by velocity and value:
  - A items / fast zone: weekly (or daily for the top 50 SKUs)
  - B: monthly; C: quarterly
- **Trigger counts**: whenever a balance goes to zero or negative, a picker reports a short pick, a location empties, or an adjustment exceeds threshold.
- **Control group**: count a fixed set of about 50 SKUs repeatedly for 4 to 6 weeks to separate process errors from counting errors. This is the classic control-group method.
- Counts are **blind** (the system quantity is hidden). Counters should not be the pickers for the same zone where practical.

## 4. Process and system controls
- **Block negative inventory** in the WMS/ERP. A short pick raises an exception and a trigger count instead of posting negative.
- Mandatory **scan-to-confirm** for replenishment moves, picks (location and item) and put-away. Replenishment is executed in the system before picking from the new stock.
- Keep real-time posting for the fast zone. Remove batch delays.
- Enforce unit-of-measure controls at item master level and validate pack quantities at receipt.
- **Segregation of duties**: whoever performs counts should not approve adjustments. Adjustments above a value threshold need supervisor or finance approval with a reason code.
- Standardise reason codes for adjustments, and review an adjustment report weekly by reason, SKU and user.
- Label and lay out look-alike SKUs so they are not adjacent. Fix slotting.
- Physical security for high-risk items (cages, CCTV) if shrinkage is indicated.
- **KPIs**: location accuracy by zone (target ≥ 98–99% for A), negative events per week (target 0), adjustment value as a % of throughput, and short picks.

## 5. Accounting treatment: seasonal stock below cost
Under **IFRS (IAS 2)** inventory is measured at the **lower of cost and net realisable value (NRV)**. Under **US GAAP (ASC 330)**, for FIFO or weighted-average cost, it is the **lower of cost and NRV**. LIFO and retail method use lower of cost or market.

**NRV** = estimated selling price in the ordinary course of business − estimated costs to complete − costs necessary to make the sale (commission, shipping, selling costs).

Steps:
1. Estimate the expected selling price using evidence after the reporting date that confirms conditions at the reporting date, such as markdown plans and actual post-period sales. Consider whether the stock will be sold this season, carried to next season, or liquidated.
2. Deduct the costs to sell.
3. Compare NRV with cost, **item by item** or by groups of similar items. Do not net against profitable unrelated lines.
4. **Write down** the shortfall to NRV and recognise it as an expense (cost of sales) in the period. Disclose material write-downs.
5. **Reversal**: IFRS requires reversing the write-down, limited to the original cost, if NRV later recovers. US GAAP **prohibits** reversal; the written-down amount becomes the new cost basis.
6. Tax: check local rules on whether write-downs are deductible now, and whether this creates a deferred tax asset.

Example: cost 20, expected price 17, selling costs 2, so NRV = 15. Write down 5 per unit. If the price recovers to 24 next quarter, IFRS reverses up to 5; US GAAP does not.

Also consider: whether **purchase commitments** for more seasonal stock at prices above the expected NRV create an onerous contract provision (IAS 37) or a loss on firm purchase commitment (US GAAP); whether the count variances themselves need adjusting before valuation, since quantities should be right before the price is applied; and whether to review obsolescence provisions.

## 6. Plan and ownership
- Week 1: zone recount, negative blocking, root-cause sampling (operations and inventory control).
- Weeks 2–4: process fixes, control group, KPI dashboard.
- Period end: NRV assessment documented with evidence and approved by the finance controller. Auditors reviewed the judgements.
