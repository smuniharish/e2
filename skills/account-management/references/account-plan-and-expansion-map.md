# Account plan and expansion map

## 1. Account plan template

| Section | Content | Evidence |
|---|---|---|
| Account summary | Industry, size, footprint, products bought, contract value, renewal and notice dates | Contract, finance records |
| Customer strategy | Top three stated priorities for the next 12 to 24 months | Annual report, sponsor interview |
| Objectives and metrics | What the customer expects from us, baseline and target values | Mutual success plan |
| Value delivered to date | Outcomes achieved against the original business case | Usage and outcome data, customer confirmation |
| Relationship map | See section 2 | Meeting history |
| Health and risks | Adoption, sentiment, incidents, commercial and competitive risks | Health data, support history |
| Whitespace and expansion hypotheses | See section 3 | Evidence per hypothesis |
| Commercial plan | Renewal approach, expansion timing, pricing constraints | Approved by sales leadership |
| Profitability | Revenue, cost-to-serve, margin trend | Finance |
| Action register | Actions, owners on both sides, dates, status | Updated at each review |

Keep the plan to what the team will maintain. Review quarterly for strategic accounts and after any major event (sponsor change, incident, acquisition).

## 2. Stakeholder and relationship map

| Name and role | Buying role | Influence (H/M/L) | Attitude (supporter, neutral, sceptic) | Priorities | Last meaningful contact | Our owner | Next action |
|---|---|---|---|---|---|---|---|
| Chief operating officer | Economic buyer | H | Neutral | Cost per transaction | 4 months ago | Regional VP | Executive review in Q2 |
| Head of finance operations | Sponsor | H | Supporter | Close speed | 2 weeks ago | Account manager | Joint metric review |
| IT architect | Technical owner | M | Sceptic | Integration effort | 6 weeks ago | Solutions engineer | Architecture session |
| Procurement lead | Commercial gatekeeper | M | Neutral | Savings target | At last renewal | Account manager | Early renewal timeline |

Flags: any high-influence role with no owner or no contact in the last quarter; only one supporter; sceptic with high influence and no plan.

Record only business-relevant information about people. Do not store personal opinions, sensitive characteristics or private-life details.

## 3. Whitespace and expansion map

Build a grid of the customer's business units (rows) against your offerings or use cases (columns). Mark each cell: owned (in use), whitespace with evidence, whitespace without evidence, not relevant, or competitor-held.

Then score each evidenced whitespace cell:

| Factor | Scale | Question |
|---|---|---|
| Need evidence | 0 to 3 | Has the customer described this problem, or does usage data show it? |
| Fit | 0 to 3 | Does the offering solve it without custom work? |
| Access | 0 to 3 | Do we have a relationship with the budget owner? |
| Value to customer | 0 to 3 | Is the expected outcome material and measurable? |
| Margin and capacity | 0 to 3 | Can we deliver profitably with current capacity? |

Priority = product of need, fit and access (any zero means "not now") multiplied by the average of value and margin. Pursue the top few; record why others wait.

Example (illustrative): Business unit "European distribution" x "Supplier portal": need 3 (unit head described manual onboarding of suppliers), fit 2 (standard module, one integration), access 1 (no relationship with the unit head yet), value 3, margin 2. Priority = 3 x 2 x 1 x 2.5 = 15. First action is access, not a proposal: ask the sponsor for an introduction.

## 4. Retention metrics worked example

Cohort: all customers with recurring revenue on 1 January; period: the calendar year. New customers acquired during the year are excluded.

| Component | Amount |
|---|---|
| Starting recurring revenue | 1,200,000 |
| Expansion (upsell, cross-sell, price increases on the cohort) | 180,000 |
| Contraction (downgrades, seat reductions) | 60,000 |
| Churn (customers lost) | 90,000 |

GRR = (1,200,000 - 60,000 - 90,000) / 1,200,000 = 1,050,000 / 1,200,000 = 87.5 percent.

NRR = (1,200,000 + 180,000 - 60,000 - 90,000) / 1,200,000 = 1,230,000 / 1,200,000 = 102.5 percent.

```python
start, expansion, contraction, churn = 1_200_000, 180_000, 60_000, 90_000
grr = (start - contraction - churn) / start
nrr = (start + expansion - contraction - churn) / start
print(f"GRR {grr:.1%}  NRR {nrr:.1%}")  # GRR 87.5%  NRR 102.5%
```

Interpretation: NRR above 100 percent with GRR of 87.5 percent means expansion in some accounts is masking material losses in others. Investigate churn and contraction drivers before celebrating growth. State whether price increases are included in expansion; separate them if the board or finance asks for volume-only retention. Definitions vary between organisations; use the one finance has approved and state it.

## 5. Renewal risk checklist

Start at least two quarters before the notice date for strategic accounts.

- [ ] Notice period and auto-renewal terms read from the signed contract.
- [ ] Usage versus entitlement trend reviewed; shelfware identified honestly.
- [ ] Outcomes against the mutual success plan summarised with customer-confirmed data.
- [ ] Sponsor and economic buyer still in role and engaged.
- [ ] Open incidents, escalations and disputes resolved or with an agreed plan.
- [ ] Competitive activity and budget changes known.
- [ ] Commercial options prepared (term, scope, price) with a negotiation worksheet and approvals.
- [ ] Decision timeline agreed with the customer, including procurement and legal steps.

Risk rating: green (all checked, sponsor engaged), amber (one or two gaps with a plan), red (sponsor gone, value unproven, or unresolved dispute). Red accounts get an executive sponsor and a weekly recovery review.

## 6. Business review agenda (60 to 90 minutes)

1. Customer's priorities and any changes since the last review (customer leads).
2. Metrics: baseline, target, actual; what moved and why.
3. Value delivered and evidence; what has not worked and the plan to fix it.
4. Service performance: incidents, support trends, service-level results.
5. Roadmap boundaries: what is generally available, what is planned (labelled forward-looking), what is not planned.
6. Joint priorities for the next period, including any expansion that the customer has asked to explore.
7. Agreed actions on both sides with owners and dates.

Send a written summary within two working days and update the action register.

## 7. KAM programme design checklist

- [ ] Documented key account selection criteria (current value, potential, strategic fit, willingness to collaborate) and annual review.
- [ ] Named key account coordinator with authority to convene cross-functional resources.
- [ ] Executive sponsor per key account with a defined contact cadence.
- [ ] Clear account team roles (sales, success, delivery, support, product, finance).
- [ ] Formalisation proportional to portfolio size: shared plan template, review cadence, escalation path.
- [ ] Programme metrics: retention, account profitability, customer outcomes, relationship coverage.

Freshness: retention metric definitions and contract terms are organisation-specific; confirm with finance and legal; last reviewed 2026-12.
