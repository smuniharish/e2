# Business model patterns

Use these patterns to generate alternatives in step 4 of the workflow. A pattern is only viable when its enabling conditions hold; test the enabling condition first, because it is usually the riskiest assumption.

| Pattern | How value is captured | Enabling conditions | Key metrics | Typical failure | First test |
|---|---|---|---|---|---|
| Transactional sale | Price per unit sold | Clear one-off value; margin covers acquisition per sale | CM per unit, conversion, repeat rate | Acquisition cost per sale exceeds CM | Paid pre-orders or deposits at target price |
| Subscription | Recurring fee for continuing access | Value is used repeatedly; switching cost or habit | Cohort retention, net revenue retention, payback | Churn erodes LTV; value used once | Pilot with real billing; measure month-2 and month-3 retention |
| Usage-based or metered | Fee per unit consumed | Consumption measurable and correlated with customer value; customers accept variable bills | Revenue per active account, usage growth, gross margin per usage unit | Bill shock; revenue volatility; cost scales faster than price | Shadow billing on current customers to compare invoices |
| Tiered and freemium | Free tier attracts users; paid tiers convert a share | Very low marginal cost; clear upgrade trigger (limit, feature, team size) | Free-to-paid conversion, time to convert, cost to serve free users | Free tier satisfies most users; cost of free users too high | Instrument upgrade trigger; run time-boxed limit change on a cohort |
| Marketplace or platform | Take rate or listing fee on transactions between two sides | Fragmented supply and demand; platform reduces search and trust cost; disintermediation is hard | Liquidity, take rate, repeat rate on both sides, disintermediation rate | Cold start; leakage off-platform; take rate exceeds value added | Manually matched pilot in one narrow market to prove liquidity |
| Licensing | Royalty or fee for rights to intellectual property | Defensible rights; licensees with distribution | Royalty base, compliance audit findings | Hard to enforce; licensee under-reporting | Signed letter of intent with royalty terms |
| Razor and blade | Low-margin base unit; high-margin consumables or services | Lock-in through compatibility; consumable repurchase | Attach rate, consumable repurchase cycle | Third-party compatible consumables; regulatory limits on tying | Measure attach rate in an existing installed base |
| Product as a service or leasing | Periodic fee for outcome or use; provider keeps ownership | Customer prefers operating to capital spend; provider can finance and maintain assets | Utilization, asset life, residual value, default rate | Balance sheet strain; maintenance cost higher than modelled | Small fleet pilot with full cost tracking |
| Advertising-funded | Third parties pay for attention of users | Large, engaged, targetable audience; data use lawful | Revenue per thousand impressions, engagement, fill rate | Audience too small; privacy restrictions on targeting | Audience size and engagement benchmark before ad sales |
| Bundling | Combined offer at one price | Products with uncorrelated willingness to pay; low incremental cost | Bundle take rate, revenue per customer, cannibalisation | Discounts given to customers who would pay full price | Price-test bundle versus separate offers |
| Open or community-led with paid services | Free core; paid hosting, support, certification or enterprise features | Strong community; paid features valued by organizations | Conversion of organizations, support margin | Cloud resellers capture value; community fork | Interview and pre-sell enterprise features to active adopters |

## Choosing between patterns
1. Start from the customer job: when and how often value is realised decides between one-off, recurring and metered capture.
2. Check who bears cost to serve: if cost scales with usage, pure flat subscription can turn heavy users into loss makers; add usage tiers or fair-use limits.
3. Check who controls the customer relationship: if a channel or platform owns it, expect value leakage and design direct retention mechanisms.
4. Check regulatory constraints on the mechanism: auto-renewal, cancellation, consumer credit, data monetisation, tying and exclusivity rules vary by jurisdiction; involve a qualified legal owner.
5. Check cash timing: prepayment patterns fund growth; deferred-payment patterns need financing.

## Assumption map template
| Assumption | Building block | Impact if wrong (1-5) | Evidence strength (1-5, 5 strong) | Priority = impact x (6 - evidence) | Test | Success threshold | Decision rule |
|---|---|---|---|---|---|---|---|
| SMB buyers will pay 50 per month | Revenue | 5 | 2 | 20 | Paid pilot with 30 accounts | 60 percent convert after free month | Below 40 percent: revisit segment or price |
| Monthly churn below 3 percent | Revenue | 5 | 1 | 25 | Track pilot cohort 3 months | Month-3 retention at least 91 percent | Below 85 percent: redesign onboarding before scaling |
| Partner will distribute | Channels | 4 | 3 | 12 | Signed referral agreement | Agreement within 8 weeks | If not, plan direct channel CAC |

Priority uses a simple product so that high-impact, weakly evidenced assumptions rise to the top. Agree the scale and thresholds before testing so results cannot be reinterpreted afterwards.

## Pivot types
- Segment pivot: same offer, different customer who values it more.
- Value capture pivot: same value, different revenue mechanism.
- Channel pivot: same offer, different route to market with different CAC.
- Zoom-in pivot: one feature becomes the whole product.
- Platform pivot: an internal capability becomes the offering for others.
Change one block at a time and rerun the unit economics; changing several at once makes it impossible to learn which change mattered.
