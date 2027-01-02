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

## 10. Strategy steps before setting prices

1. **Confirm billing capability** first: which charge units, tiers, proration, usage metering, credits and invoicing the billing system supports, and the cost of changing it.
2. **Score candidate charge units** (per user, per usage unit, per outcome, flat) 1-5 on: scales with value received, bill predictability for the buyer, meterability (measurable, auditable, disputable), and resistance to gaming (sharing logins, batching usage). Pick the highest total that billing can support.
3. **Trial, freemium or paid pilot:**

| Option | Fits when | Watch |
|---|---|---|
| Free trial (time-limited) | Value is visible within the trial period | Activation during the trial |
| Freemium | Large audience, low marginal cost, network or viral effects | Free tier cost and conversion; moving features out of free later is hard to reverse |
| Paid pilot | Complex, high-value sale needing set-up | Clear success criteria and conversion terms |

4. **Usage pricing structure:** a committed tier (included allowance at a predictable price) plus clearly priced overage; give customers usage visibility and alerts before overage.
5. **Discounts always trade for something** (term, volume, prepayment, reference) and **expire**; see section 5.
6. **Stagger changes:** change price or packaging one at a time, by segment or cohort, so effects can be separated.
7. **Revisit trigger:** name one metric (for example win rate against a competitor, gross margin or expansion rate) and the threshold that reopens the pricing decision.

## 11. Price changes and grandfathering

Price changes follow the notice, contract and legal rules in sections 7 and 9.

| Customer situation | Options |
|---|---|
| Contract with price protection | Honour it to term; apply the new price at renewal with the contractual notice |
| Long-standing, price-sensitive, low cost to serve | Time-boxed legacy plan, with an end date stated at the start |
| Strategic accounts | Negotiated transition with a give-get |
| New customers | New price from the effective date |

Notices are in plain language: old price, new price, effective date, reason, what the customer can do (including cancelling where applicable), and at most one retention offer.

## 12. Usage and outcome pricing for AI products

AI features often have variable inference cost per request.

1. **Model unit cost** per charge unit (cost per request, per task, per outcome) at median and high percentiles of usage, including retries and failed attempts.
2. **Guardrails:** minimum gross margin per unit at the high-cost percentile; included allowances and rate limits; overage priced above high-percentile cost; contractual rights to adjust price for material provider cost changes.
3. **Outcome pricing** needs an agreed, auditable definition of the outcome, attribution rules, a dispute process and a floor fee for cost recovery.
4. **Monitor** cost per unit and margin by customer monthly; alert when a customer's cost-to-revenue ratio crosses the threshold.
