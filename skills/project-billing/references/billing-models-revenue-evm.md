# Billing models, revenue and earned value

Working detail for the `project-billing` skill. Figures are illustrative and reproduced by the script in section 6. Revenue treatment must be confirmed by finance for each contract.

## 1. Capped time and materials

Rate card and approved hours for the period:

| Role | Hours | Rate | Value |
|---|---|---|---|
| Senior consultant | 200 | 150 | 30,000 |
| Consultant | 240 | 120 | 28,800 |
| Analyst | 80 | 90 | 7,200 |
| **Total T&M value** | | | **66,000** |

Contract cap (not-to-exceed) 60,000 cumulative; already billed 10,000. Billable this period = min(66,000, 60,000 - 10,000) = 50,000. Overrun of 16,000 is not billable without a signed change order.

Actions: stop-bill flag on the project; notify the project manager and account owner; prepare a change-order request with evidence of scope change; finance assesses whether the overrun is a cost of the existing obligation (margin erosion) or supports variable consideration once approved. Alert thresholds at 75% and 90% of cap prevent surprises.

## 2. Fixed fee with milestones

| Milestone | Fee share | Billing trigger | Typical revenue view |
|---|---|---|---|
| Mobilisation | 10% | Contract signature | Often a contract liability until work is performed |
| Design accepted | 30% | Written acceptance | Revenue may already have been recognised over time; contract asset until acceptance |
| Build complete | 40% | Acceptance test passed | As above |
| Go-live + 30 days | 20% (incl. 10% retention) | Warranty period ends | Retention is commonly a contract asset until the condition lapses |

Billing on acceptance does not decide revenue timing; if over-time criteria are met, revenue follows progress, and the gap is a contract asset or liability.

## 3. Cost-to-cost progress and contract balances

Contract price 600,000; estimated total cost 450,000 (expected margin 25%).

| Period | Cost to date | Estimated total cost | Progress | Cumulative revenue | Period revenue | Cumulative billing | Contract balance |
|---|---|---|---|---|---|---|---|
| 1 | 180,000 | 450,000 | 40% | 240,000 | 240,000 | 300,000 | Contract liability 60,000 |
| 2 | 300,000 | 500,000 | 60% | 360,000 | 120,000 | 330,000 | Contract asset 30,000 |

In period 2 the estimate rose by 50,000, so the expected margin falls to 16.7% and the cumulative catch-up reduces period revenue. If the estimate rose above 600,000 (for example to 650,000), the contract would be loss-making by 50,000; escalate to finance for loss recognition.

Input measures should exclude costs that do not depict progress (for example wasted materials, uninstalled items bought from third parties, inefficiency not priced in); finance decides adjustments.

## 4. Earned value

Budget at completion (BAC) 500,000; at the status date PV 250,000, EV 220,000, AC 260,000.

| Measure | Formula | Value | Reading |
|---|---|---|---|
| Cost variance | EV - AC | -40,000 | Over cost |
| Schedule variance | EV - PV | -30,000 | Behind schedule |
| CPI | EV / AC | 0.846 | 0.85 of value per unit cost |
| SPI | EV / PV | 0.880 | 88% of planned progress |
| EAC | BAC / CPI | 590,909 | If current efficiency persists |
| ETC | EAC - AC | 330,909 | Remaining spend |
| VAC | BAC - EAC | -90,909 | Expected overrun |
| TCPI (to BAC) | (BAC - EV) / (BAC - AC) | 1.167 | Efficiency needed to finish on budget; above about 1.1 is rarely achieved |

Use EVM to trigger change orders and estimate updates, and to explain billing vs progress. Other EAC formulas (for example AC + (BAC - EV), or adding schedule effects) suit different assumptions; state which is used.

## 5. Unbilled / WIP reconciliation template

| Line | Amount |
|---|---|
| Opening contract asset (unbilled) | |
| + Revenue recognised in period | |
| - Amounts invoiced in period that relate to opening or current revenue | |
| +/- Estimate changes (cumulative catch-up) | |
| - Write-downs approved | |
| = Closing contract asset | |
| Opening contract liability (deferred) | |
| + Billings / cash received ahead of performance | |
| - Revenue recognised from opening liability | |
| = Closing contract liability | |

Checks: closing balances agree to the ledger; ageing of unbilled over 60 and 90 days investigated; each balance traceable to contracts; no netting across different contracts unless policy permits.

## 6. Verification script

```python
hours={'senior':(200,150),'consultant':(240,120),'analyst':(80,90)}
tm=sum(h*r for h,r in hours.values()); cap,prior=60000,10000
bill=min(tm,cap-prior); print(tm,bill,tm-bill)
price=600000
for cost,est,billed in [(180000,450000,300000),(300000,500000,330000)]:
    prog=cost/est; rev=prog*price; print(round(prog*100),round(rev),round(rev-billed))
bac,pv,ev,ac=500000,250000,220000,260000
cpi,spi=ev/ac,ev/pv; eac=bac/cpi
print(round(cpi,3),round(spi,3),round(eac),round(eac-ac),round(bac-eac),round((bac-ev)/(bac-ac),3))
print(round(128/160*100),round(17280/(128*150)*100))
```

Expected output: `66000 50000 16000`; `40 240000 -60000` (negative = contract liability); `60 360000 30000` (positive = contract asset); `0.846 0.88 590909 330909 -90909 1.167`; `80 90`.

The last line computes utilisation (128 billable of 160 available hours = 80%) and realisation (17,280 billed against a standard value of 128 x 150 = 19,200, i.e. 90%).

## 7. Pre-bill review checklist

- Correct contract, purchase order, billing address and tax identifiers.
- Only approved time and expenses within the period; cut-off checked.
- Rates match the effective-dated rate card; roles mapped correctly.
- Caps, milestones, retainers, holdbacks and discounts applied.
- Non-billable and out-of-scope items excluded; write-downs justified and approved.
- Expenses meet the contract's reimbursement rules and limits; receipts attached where required.
- Narratives describe work clearly without disclosing other clients' or personal data beyond need.
- Arithmetic and totals verified; currency and tax correct.

## 8. Invoice support pack

Invoice; summary by role and task; detailed time listing if contracted; expense listing with receipts; milestone acceptance evidence; change-order references; cap consumption statement; prior-invoice reconciliation. Share personal data (names, hours) only as the contract requires.
