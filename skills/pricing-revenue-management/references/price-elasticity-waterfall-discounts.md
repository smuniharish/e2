# Price elasticity, waterfall and discount governance

Working detail for the `pricing-revenue-management` skill. Figures are illustrative and reproduced by the script in section 4.

## 1. Midpoint (arc) elasticity

Elasticity = (dQ / average Q) / (dP / average P).

Example: price rises from 100 to 110 and monthly volume falls from 1,000 to 880.
- %dQ = -120 / 940 = -12.77%
- %dP = 10 / 105 = 9.52%
- Elasticity = -1.34 (elastic: absolute value above 1, so revenue falls; revenue went from 100,000 to 96,800).

Revenue falling does not mean profit falls. With a variable cost of 60 per unit, contribution goes from 40,000 (1,000 x 40) to 44,000 (880 x 50). Always judge on contribution, not revenue.

Sources of elasticity evidence, from strongest to weakest: randomised price tests; natural experiments (staggered regional changes) with controls; regression on history, controlling for promotions, seasonality and competitor moves; conjoint or willingness-to-pay surveys (stated, often overstate tolerance); expert judgement. Report a range, not a point.

## 2. Break-even volume change

Required volume change for unchanged total contribution = -dP / (CM + dP), with dP as a fraction of current price and CM the current contribution margin.

| Contribution margin | Price change | Volume change needed to break even |
|---|---|---|
| 40% | -10% | +33.3% |
| 40% | -5% | +14.3% |
| 40% | +5% | -11.1% (can lose up to this much) |
| 40% | +10% | -20.0% |
| 20% | -5% | +33.3% |
| 20% | -10% | +100.0% |
| 60% | -10% | +20.0% |

Use: compare the break-even figure with the plausible elasticity range. If a 10% cut at 40% margin needs +33% volume but evidence suggests +10-15%, the cut destroys contribution unless it has strategic value that is stated and approved. Include incremental fixed costs (capacity, support) when volume changes are large.

## 3. Price waterfall and pocket price

| Step | Per unit | Running price |
|---|---|---|
| List price | | 100.00 |
| Volume discount 10% | -10.00 | 90.00 |
| Promotional discount 5% | -4.50 | 85.50 (invoice price) |
| Annual rebate 3% of invoice | -2.57 | |
| Extended payment terms, 45 days at 10% cost of capital | -1.05 | |
| Freight absorbed | -2.00 | |
| Co-marketing allowance | -1.50 | |
| **Pocket price** | | **78.38** |

Leakage from list = 21.6%; off-invoice items alone cost 7.12 per unit, which invoice-level reporting would not show. Build the waterfall per transaction, then plot the pocket-price band (pocket price vs customer size). Investigate outliers: small customers with large concessions, legacy rebates, terms extended without approval.

## 4. Verification script

```python
def arc(q0,q1,p0,p1): return ((q1-q0)/((q0+q1)/2))/((p1-p0)/((p0+p1)/2))
print(round(arc(1000,880,100,110),2), 1000*100, 880*110, 1000*40, 880*50)
def be(cm,dp): return -dp/(cm+dp)
for cm,dp in [(.4,-.1),(.4,-.05),(.4,.05),(.4,.1),(.2,-.05),(.2,-.1),(.6,-.1)]:
    print(cm,dp,round(100*be(cm,dp),1))
inv=100*0.9*0.95
pocket=inv-inv*0.03-inv*0.10*45/365-2-1.5
print(round(inv,2),round(pocket,2),round(100-pocket,1))
```

Expected output: `-1.34 100000 96800 40000 44000`; then one line per table row ending in 33.3, 14.3, -11.1, -20.0, 33.3, 100.0 and 20.0; then `85.5 78.38 21.6`.

## 5. Discount approval matrix (template; set your own thresholds)

| Discount off list (pocket basis) | Deal size band | Approver | Required justification |
|---|---|---|---|
| Within guidance band | Any | Sales representative | Standard give-get recorded |
| Up to guidance + 5 points | Any | Sales manager | Competitive evidence or volume/term commitment |
| Up to guidance + 10 points | Below strategic threshold | Deal desk + finance | Margin check, payback, precedent risk |
| Above guidance + 10 points, or non-standard terms (rebates, extended payment, free periods, most-favoured-customer clauses) | Any | Pricing committee or delegated executive | Business case; finance revenue review; legal review if non-standard |

Rules: measure discount on pocket price, not invoice; approvals expire with the quote; every concession has a give-get (longer term, larger volume, prepayment, case study rights, reduced scope); quarter-end exceptions reported separately; segregate approval from the representative's own compensation interest.

## 6. Price experiment checklist

1. Hypothesis and primary metric (contribution per visitor or account, not just conversion).
2. Unit of randomisation (customer, account, region, time block) chosen to avoid contamination and unfair treatment of identical customers in the same context.
3. Sample size and duration computed in advance; include full purchase cycles; stop rules fixed.
4. Guardrail metrics: churn, complaints, refund rate, support contacts.
5. Legal and fairness review: consumer-protection rules, price-display rules, discrimination by protected characteristics prohibited, transparent terms.
6. Analysis plan: intention-to-treat, confidence intervals, no repeated peeking without correction.
7. Decision rule and rollout plan agreed before results are seen.

## 7. Price-increase playbook

- Segment customers by value received, price sensitivity, contract renewal date and strategic importance.
- Check contracts for notice periods, caps, index clauses and most-favoured-customer terms.
- Compute break-even volume loss per segment; set retention targets.
- Explain the reason (cost, added value), give the notice required by contract or law, and train sales on handling objections and approved concessions.
- Track realised increase vs list increase; concessions often erode half of it.

## 8. Revenue recognition touchpoints (confirm with finance)

- Rebates, refunds, credits, price concessions and performance bonuses are variable consideration: estimated (expected value or most-likely amount) and included only to the extent a significant reversal is highly probable not to occur.
- Bundles: transaction price allocated to each distinct good or service on relative standalone selling prices; a discount is allocated proportionally unless evidence shows it belongs to specific items.
- Options for future discounts beyond those normally offered may be a material right, deferring part of the revenue.
- Free periods and ramped pricing can spread revenue differently from billing.
- Contract modifications (mid-term price changes) need assessment of whether they are a separate contract.

## 9. Competition and consumer-law cautions (jurisdiction-specific; confirm locally)

- Never discuss or exchange current or future prices, discounts, margins or bidding intentions with competitors, including via trade associations, shared consultants or common algorithms.
- Resale price conditions imposed on distributors are restricted in many jurisdictions.
- Dominant firms face extra limits (predatory pricing, loyalty rebates, discrimination).
- Consumer pricing rules commonly require total price display including mandatory fees, truthful reference prices for "was" claims, and clear subscription renewal terms.
- Algorithmic or personalised pricing needs fairness, transparency and data-protection review.
