# Launch tiers and readiness

Templates and worked examples for the go-to-market workflow steps on tiering, forecasting, readiness, staged release and review. Numbers are fictional.

## 1. Tier scoring

Score each factor 0-2 and sum; adjust with judgement and record why.

| Factor | 0 | 1 | 2 |
|---|---|---|---|
| Market change | Existing customers, existing segment | New segment or use case | New market, geography or category |
| Revenue or strategic impact | Minor | Meaningful for a product line | Material for the company |
| Customer change required | None | New workflow for some users | Migration, new contract or price change |
| Risk (legal, safety, reputation, operations) | Low | Moderate | High or regulated |
| Functions involved | Product only | Product plus one or two | All customer-facing functions |

Example mapping: 7-10 tier 1; 4-6 tier 2; 0-3 tier 3. These cut-offs are a house convention to make tiering consistent; calibrate them to your organisation.

## 2. Readiness gates

| Function | Blocking criteria (examples) | Owner |
|---|---|---|
| Product and engineering | No open severity-1 or -2 defects; performance and accessibility acceptance passed; rollback tested; monitoring and alerts live | Engineering lead |
| Documentation | User and admin documentation, release notes, known limitations published | Product |
| Support | Playbooks, escalation path, staffing for forecast volume, trained agents | Support lead |
| Onboarding and success | Onboarding flow or service ready; success plans for pilot customers | Customer success |
| Sales and partners | Training completed and certified; pitch, demo, battlecards, pricing approved; CRM fields and routing live | Sales enablement |
| Pricing and billing | Price book, quotes, invoices, taxes and payments tested end to end | Finance or revenue operations |
| Legal and compliance | Terms, privacy notices, claims, export and sector approvals for each market | Legal |
| Marketing | Messaging approved, assets and campaigns ready, claims register checked | Product marketing |
| Operations and security | Capacity, incident response, security review, data residency confirmed | Operations, security |

Rules: blocking criteria must be met before go; non-blocking items can launch with a dated owner. Exceptions are recorded with risk acceptance by the accountable executive.

## 3. Staged release exit criteria

| Stage | Who | Exit criteria (examples) |
|---|---|---|
| Internal | Staff | Core journeys work end to end; instrumentation verified |
| Private pilot | Small number of selected customers under pilot terms | Activation and task success at target; support load manageable; at least some referenceable customers with permission |
| Public pilot | Open sign-up, labelled as pilot | Conversion and retention trends at or above plan; incident rate within budget; feedback themes addressed |
| General availability | All target customers | All blocking gates met; pricing live; full enablement complete |

Keep pilot terms clear: what is supported, data handling, how feedback is used, and what happens at pilot end.

## 4. Bottom-up funnel forecast

```
Target accounts in ICP:                     6,000
Reached by campaigns in quarter:            40 percent  -> 2,400
Engage (trial or meeting):                  10 percent  -> 240
Qualified opportunities:                    50 percent  -> 120
Win rate:                                   25 percent  -> 30 wins per quarter
Average first-year value:                   12,000      -> 360,000 per quarter
```

Every rate is an assumption until measured; tag each with its evidence (pilot data, comparable launch, research). Check capacity: 120 qualified opportunities per quarter at the sales team's realistic opportunity load, 30 onboarding starts per quarter at onboarding capacity, support tickets per new customer times wins.

## 5. Diffusion forecast (new category)

Cumulative adoption share F(t) = (1 - e^-(p+q)t) / (1 + (q/p) e^-(p+q)t), adopters to date = M * F(t). p reflects independent adoption, q imitation, M market potential (from sizing, not total population).

```python
import math

def cumulative(t, p, q):
    e = math.exp(-(p + q) * t)
    return (1 - e) / (1 + (q / p) * e)

def peak_time(p, q):
    return math.log(q / p) / (p + q)

M = 3000
for p, q in [(0.01, 0.20), (0.02, 0.35), (0.03, 0.50)]:
    print(p, q, round(peak_time(p, q), 2),
          [round(M * cumulative(t, p, q)) for t in (4, 8, 12)])
# 0.01 0.2  14.27 [177, 516, 1057]
# 0.02 0.35 7.74  [465, 1492, 2457]
# 0.03 0.5  5.31  [880, 2384, 2911]
```

Reading the scenarios (periods are quarters in this example):
- Base case (p = 0.02, q = 0.35): adoption peaks near quarter 8 at roughly 290 new adopters per quarter; about half the potential has adopted at the peak.
- Slow case: peak delayed to about quarter 14; by quarter 12 only about a third of potential has adopted. Plan capacity and cash for this case.
- Fast case: peak by about quarter 5; capacity, not demand, becomes the constraint.

Practical rules:
- The coefficients here are illustrative; do not present them as typical for any industry. Use analogous products with care, and fit p, q and M to actual adoption data as soon as several periods are available.
- Diffusion models suit genuinely new categories with word-of-mouth effects; for replacement products in established categories, the funnel forecast is usually better.
- Present scenarios, not a single line, and show which assumptions drive the difference.

## 6. RACI template (tier 1 excerpt)

| Activity | Responsible | Accountable | Consulted | Informed |
|---|---|---|---|---|
| Launch plan and gates | Product marketing | Launch owner | All function leads | Executive team |
| Messaging and claims | Product marketing | Marketing head | Legal, product | Sales, support |
| Pricing and billing | Revenue operations | Finance head | Product, sales | Support |
| Enablement | Sales enablement | Sales head | Product marketing | Partners |
| Support readiness | Support lead | Support head | Product | Sales |
| Release | Engineering | Engineering head | Operations, security | All |
| Legal approvals | Legal | General counsel | Product marketing | Launch owner |

Exactly one accountable person per activity.

## 7. Launch dashboard and review

| Metric type | Examples | Review |
|---|---|---|
| Leading | Reach, trials, meetings, pipeline created, activation rate, pilot satisfaction | Daily in first two weeks, then weekly |
| Lagging | Wins, revenue, win rate by segment and competitor, retention | Monthly |
| Health | Defects, incidents, support tickets per customer, refunds, complaints | Daily during launch window |

Post-launch review at fixed points (for example 30, 90 and 180 days):
1. Objectives versus actuals, with reasons.
2. What worked and what did not across functions.
3. Forecast accuracy and updated assumptions.
4. Decision: scale, adjust (segment, message, motion, price) or withdraw.
5. Lessons for the launch playbook, with owners.

## 8. From positioning to motion plans

Take the positioning statement from `product-marketing` (target customer, category, key benefit, alternative, proof) and turn it into a plan per motion.

### Initial segment (beachhead) scoring

Score candidate segments 1-5 on each criterion, weight and rank. Weights are examples; set your own.

| Criterion | Weight | What a 5 looks like |
|---|---|---|
| Acute, urgent problem with budget | 25% | Buyers already spend money or effort on workarounds |
| Reachability: membership can be listed | 15% | You can name most organisations or people in the segment |
| Word-of-mouth density | 15% | Members talk to each other (associations, communities, events) |
| Fit with current product without major gaps | 20% | Pilot evidence shows core jobs done today |
| Deal size fits the motion you can afford | 15% | See the fit check below |
| Proof transferable to the next segment | 10% | References and case studies are credible to adjacent segments |

### Deal-size-to-motion fit

| Typical first-year value | Motion that the economics usually support |
|---|---|
| Very small | Self-serve, product-led, no sales contact |
| Small to mid | Inside sales or sales-assisted self-serve |
| Large | Field or enterprise sales with solution support |

Check: customer acquisition cost from the planned motion divided by gross margin per customer per month gives payback in months; compare with your target.

### Reconcile share with capacity

The obtainable share from the bottom-up forecast (section 4) must fit weekly funnel capacity: leads the channels can generate, meetings or trials sales and onboarding can handle, and deals that can close within the cycle length. Use the smaller figure.

### Kill or pivot thresholds

For each channel and motion, record the metric, the threshold, the review date (after the channel's normal ramp time, for example after enough cycles for paid search learning or a full sales cycle for outbound) and the decision the threshold triggers (stop, change segment, change message, change motion). A threshold without a named decision is not a threshold.

### Founder-led selling and new-market entry

- In the earliest phase, founders sell directly to learn objections, buying process and pricing before hiring sales; document the repeatable process before handing it over.
- When entering a new market or segment, audit each proof point (references, case studies, certifications, integrations) for transferability: does the new buyer find it relevant, and may it be used there? Replace proof that does not transfer.

## 9. Launch-day execution and follow-through

All blocking gates in section 2 still apply; nothing here relaxes them.

1. **One date owner.** A single named person can move the launch date. Inside the final two weeks, any date change triggers a re-plan of dependent assets and notifications the same day.
2. **One-sentence launch message** approved first; every asset derives from it.
3. **Asset freeze** about a week before launch: changes after the freeze need the date owner's approval.
4. **End-to-end test** of the path a new customer takes (page, sign-up or purchase, payment, onboarding email, first use) on production before go.
5. **Day-of runbook** by hour: who publishes what, in which order and channel (staggered rather than all at once so issues can be fixed between waves), who monitors metrics and errors, who replies on which channels on a rotation, and a pre-drafted holding statement for an outage or serious issue.
6. **Honest copy:** state at least one real limitation or the intended audience, and avoid claims beyond the claims register.
7. **Community norms:** follow each community's self-promotion rules, disclose affiliation, and never solicit votes, reviews or upvotes in ways the platform prohibits.
8. **Follow-through week:** a second send to non-openers with a different subject, follow-up posts with early customer stories (with permission), repurposing of launch material, and answers to common questions added to documentation.
9. **Post-launch review** at the dates set in section 7, comparing results with the forecast and recording decisions.

## 10. Product-qualified leads and sales assistance

A product-qualified lead (PQL) is an account or user whose product behaviour shows they have experienced value and fit the profile that tends to buy.

1. **Define signals** from data: activation events, depth of use (key features, frequency), breadth (users invited, teams), limits reached, and fit attributes (company size, industry). Find which signals precede paid conversion in historical cohorts rather than guessing.
2. **Set thresholds** per signal combination with the conversion rate observed above and below each, and review them quarterly.
3. **Add sales assistance when** the expected deal value justifies human cost, accounts show buying complexity (multiple users, procurement, security review), or usage stalls just before a value moment that a person can unblock. Keep self-serve available; sales assistance should help, not block.
4. **Test it:** compare assisted and unassisted PQLs with a holdout, measuring conversion, revenue and cost per conversion.

**Growth equations** that link the stages:

```
New paying accounts = sign-ups x activation rate x conversion rate of activated accounts
Net revenue retention = (starting revenue + expansion - contraction - churn) / starting revenue
Revenue next period = existing revenue x net revenue retention + new paying accounts x average starting revenue
```

Use the equations to find which stage limits growth before spending on the others.

## 11. AI product go-to-market

- **Describe the autonomy level** the product operates at, in the buyer's terms:

| Level | What the AI does | Human role |
|---|---|---|
| Assist | Suggests; user decides and acts | Full control |
| Act with approval | Prepares actions; user approves each | Approver |
| Act with oversight | Acts within set limits; user reviews samples and exceptions | Supervisor |
| Autonomous within scope | Acts within a defined scope with monitoring and stop controls | Owner of scope and controls |

- **Handle operational-ownership objections** directly: who is accountable when the AI is wrong; how errors are detected, corrected and reported; what the controls, logs, evaluation results and escalation paths are; how the customer's operations team keeps control (limits, approvals, stop switch). Involve the operations team that will run it, not only the buyer, in evaluation and pilots.
- **Evidence:** use the customer's own pilot measurements and published evaluation methods; do not present anecdotal statistics or single-customer results as general rules.
- **Pricing** for variable inference cost: see `pricing-revenue-management` (usage and outcome pricing guardrails).
