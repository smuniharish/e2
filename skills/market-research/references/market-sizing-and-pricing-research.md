# Market sizing and pricing research

Implementation detail for the market-research sizing, pricing-research and competitor-analysis steps. All figures below are fictional and illustrative.

## 1. Sizing definitions and rules

- **Unit of count**: choose one (account, site, seat, household, transaction) and keep it through the model.
- **TAM**: every unit in the defined category, geography and period multiplied by a realistic annual spend per unit for the category - not your list price applied to everyone with the problem.
- **SAM**: the TAM units your offer can actually serve given product fit, language, regulation, channel reach and integration constraints.
- **SOM**: what you can win and keep in a stated period, limited by both demand (in-market share times win rate) and capacity (sales, onboarding, support, supply).
- Every assumption carries a source, a date and an evidence tag: measured (internal data, official statistics), sourced estimate (third-party with a known method), survey-derived (with interval), or assumption (team judgement, flagged for testing).

## 2. Worked bottom-up example

Fictional scheduling software for independent physiotherapy clinics in one country.

| Step | Assumption | Evidence tag | Result |
|---|---|---|---|
| Clinics in scope | 9,000 registered independent clinics | Measured (business register count) | 9,000 |
| Annual category spend per clinic | 2,400 per year | Survey-derived (median current spend) | TAM = 21.6 M per year |
| Product fit | 55 percent use workflows the product supports | Survey-derived | 4,950 clinics |
| Not locked in | 70 percent not on multi-year bundled contracts | Sourced estimate | SAM = 3,465 clinics = 8.316 M per year |
| In-market each year | 20 percent evaluate a new tool annually | Survey-derived | 693 evaluations per year |
| Win rate | 25 percent of evaluations where we compete | Assumption (pilot data pending) | 173 wins per year demand-limited |
| Sales capacity | 3 reps x 6 closes per month x 12 | Measured (current productivity) | 216 per year capacity-limited |

Binding constraint: demand (173 per year) is below capacity (216), so adding reps alone will not raise SOM; awareness, evaluation rate or win rate must move.

SOM over three years with churn (verified Python):

```python
wins_per_month = 3465 * 0.20 * 0.25 / 12   # demand-limited, about 14.4
churn = 0.015                               # monthly logo churn, assumption
customers = 0.0
for month in range(36):
    customers = customers * (1 - churn) + wins_per_month
arr = customers * 2400 * 0.90               # 10 percent average discount
print(round(customers), round(arr), round(customers / 3465, 3))
# 404 872413 0.117
```

About 404 customers after 36 months, roughly 0.87 M ARR, about 11.7 percent of SAM accounts. Present this as SOM with the assumptions, not as "we will capture 10 percent of the market".

## 3. Top-down triangulation and sensitivity

- Top-down: start from a published category spend for the region, narrow by segment share and the share attributable to small independent operators. Compare with the bottom-up TAM; if they differ by more than about a factor of two, look for definitional gaps (category boundary, inclusion of hardware or services, currency or year).
- Analogue: compare adoption in an adjacent category or a similar country where history is observable; adjust for price and structure differences.
- Sensitivity: vary each key driver across its plausible range and rank drivers by effect on SOM. In the example, evaluation rate and win rate each scale SOM proportionally, while the fit share moves SAM and SOM together. Show a low, base and high case; never show only the high case.

| Driver | Low | Base | High | SOM customers at 36 months (low / base / high) |
|---|---|---|---|---|
| Win rate | 15 percent | 25 percent | 35 percent | 242 / 404 / 565 |
| Evaluation rate | 10 percent | 20 percent | 30 percent | 202 / 404 / 606 |
| Monthly churn | 2.5 percent | 1.5 percent | 0.8 percent | 345 / 404 / 453 |

Each row was recomputed with the script above, varying one driver at a time; record outputs in the model rather than estimating by eye.

## 4. Pricing research methods

| Method | What it measures | Strengths | Limits | When to use |
|---|---|---|---|---|
| Revealed data (historical prices, discounts, pilots, pre-orders) | Actual behaviour at real prices | Highest validity | Needs existing sales or a live test | Always first where available |
| Price-sensitivity meter (four questions: too cheap, cheap, expensive, too expensive) | Acceptable price range perception | Quick, no product attributes needed | Stated, not choice-based; no demand curve; anchoring by category | Early range-finding for a new category |
| Price ladder (sequential purchase likelihood at descending or random prices) | Stated demand at a few price points | Simple demand curve | Strong hypothetical bias; order effects | Rough comparison of a few price points |
| Choice-based conjoint | Trade-offs between features, brand and price; willingness to pay per feature | Mimics choice; supports simulation | Needs careful design, adequate sample and analyst skill; still stated | Packaging and feature-price decisions |
| Best-worst scaling (MaxDiff) | Relative importance of many items | Discriminating, scale-free | No absolute willingness to pay | Prioritising features or benefits before conjoint |
| Live price tests | Conversion at different prices | Revealed | Fairness, legal and brand risk; must follow price-discrimination rules (jurisdiction-specific; confirm locally) | Mature digital funnels with approval |

Price-sensitivity meter outputs: plot cumulative curves and read four crossings. "Too cheap" against the reversed "cheap" curve marks the lower bound of the acceptable range; "too expensive" against the reversed "expensive" curve marks the upper bound; "too cheap" against "too expensive" and "cheap" against "expensive" give two reference points inside the range (conventions for these two vary; state the one used). Treat all of them as perception markers, not revenue-maximising prices.

Interpretation rules:
- Stated willingness to pay overstates actual payment; calibrate against any revealed data before using it in a forecast.
- Segment results: an average willingness to pay across segments hides the segment that drives revenue.
- Hand the evidence to `pricing-revenue-management` for the price decision, margin and governance.

## 5. Competitor and substitute matrix template

| Dimension | Competitor A | Competitor B | In-house spreadsheet | Do nothing |
|---|---|---|---|---|
| Segment served | | | | |
| Job addressed and outcome promised | | | | |
| Price and packaging (date checked) | | | | |
| Route to market | | | | |
| Switching cost for a customer | | | | |
| Proof of capability (customers, certifications) | | | | |
| Visible weaknesses (reviews, support, gaps) | | | | |
| Likely response to our entry | | | | |

Tag every cell: F verified fact (public filing, own trial, pricing page with date), C vendor claim, P customer perception (with interview count), A assumption. Refresh dated cells before reuse.

Lawful collection: public sources, product trials under normal terms, customer and partner interviews where you disclose who you are, trade shows, job posts and patent filings. Not acceptable: pretexting, misrepresenting identity, inducing anyone to breach confidentiality, accessing systems without authorisation, or using documents marked confidential. If such material arrives unsolicited, stop, do not circulate it and escalate to legal counsel.

## 6. Reporting template for a sizing claim

1. Claim in one sentence with unit, geography and year.
2. Method (bottom-up, top-down, analogue) and the reconciliation gap.
3. Assumption table with evidence tags and dates.
4. Low, base and high cases with the binding constraint named.
5. What would change the estimate and how it will be tested.
6. Freshness: market counts and prices drift; last reviewed date and next review trigger.
