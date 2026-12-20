# Pricing approval matrix and configuration rules

Thresholds, roles and percentages here are illustrative. Replace them with the organisation's approved policy, sized from its own discount and margin data.

## 1. Example delegated-authority matrix

| Dimension | Seller | Sales manager | Regional sales leader plus deal desk | Finance leader | Executive (CFO or delegate) |
|---|---|---|---|---|---|
| Max line discount from list | up to 10% | over 10% to 20% | over 20% to 30% | over 30% to 40% | over 40% |
| Total concession value per deal (on- and off-invoice) | up to 25k | up to 100k | up to 250k | up to 500k | above 500k |
| Pocket margin vs segment floor | at or above floor | up to 3 points below | up to 6 points below | up to 10 points below | more than 10 points below |
| Payment terms | standard | up to +15 days | up to +30 days | longer, or instalments | extended financing |
| Free periods or ramps | none | none | up to 1 month | up to 3 months | longer |
| Price lock or renewal cap | standard | standard | up to 1 renewal | up to 2 renewals | longer |
| Non-standard legal terms | none | none | legal approval required in addition | legal plus finance | legal plus executive |

Rules:
- The highest level triggered by any dimension decides the route; additional functional approvals (legal, accounting, tax, delivery) run in parallel.
- Concessions aggregate per customer across quotes in a rolling window so a deal cannot be split to avoid a threshold.
- The opportunity owner never approves their own quote. Sales managers usually earn incentive on team deals, so concessions above an agreed level also need a reviewer outside the selling line (deal desk or finance).
- Any approval contains: approver identity and role, timestamp, rule version, reason code and free-text rationale.
- Revenue-recognition flags (see the quote-to-cash reference) add an accounting review step regardless of discount depth.

### Calibrating thresholds
1. Pull a year of approved quotes with discount depth, deal size, segment and win or loss.
2. Plot discount distribution by segment; set the seller threshold so that typical, policy-compliant deals do not need approval and unusual ones do.
3. Measure approval time per level; if a level approves almost everything with no changes, raise or remove that threshold or replace it with monitoring.
4. Re-check quarterly for drift (discount creep near thresholds is a sign of threshold anchoring).

## 2. Configuration rule catalogue

| Rule type | Example | Implementation note |
|---|---|---|
| Requires | Advanced analytics module requires Enterprise edition | Hard rule; block save |
| Excludes | Edition Standard excludes SSO add-on | Hard rule |
| Quantity min, max, step | Licences sold in packs of 10, minimum 20 | Validate on quantity change |
| Ratio | One premium support unit per 50 licences, rounded up | Auto-add or validate |
| Attribute compatibility | Hardware model X only with firmware 4 or later | Attribute-based rule, data-driven |
| Availability | Product available in region EU from a given date | Effective-dated availability table |
| Bundle composition | Bundle B contains items 1, 2, 3; item 3 optional | Bundle definition with optional flags |
| Sequencing | Implementation service must start before or with subscription | Date validation |
| Recommendation | Customers with more than 500 users usually add training | Guided-selling prompt with reason capture |

Store rules as data (tables or rule definitions) with version and effective date rather than hard-coding them in scripts. Each rule has an owner in product management.

### Testing configuration rules
- Positive and negative case for every requires and excludes rule.
- Boundary cases for quantity rules: minimum - 1 step, minimum, maximum, maximum + 1 step, non-multiples of the step.
- Pairwise combinations of options for each product family (all pairs, not all combinations) to catch interaction defects within a manageable test count.
- Effective-date tests: day before, day of and day after a rule or price change.
- Regression suite runs on every rule or price book release; results are retained as evidence.

## 3. Calculation order (example specification)

1. Resolve price book entry by product, currency, segment, channel and quote date.
2. Apply quantity and unit-of-measure conversion.
3. Apply contractual (customer-specific) price if one exists; otherwise list price.
4. Apply line discounts in documented order (contract, then volume, then promotional), each on the result of the previous step.
5. Compute term and proration: recurring price per period x number of periods, with proration for partial periods using the documented convention (calendar days or 30/360).
6. Apply ramps and free periods per period schedule.
7. Round at line level using the documented rule (for example half-up to 2 decimals per line, then sum), because rounding at total level yields different invoices.
8. Compute totals: one-time, recurring per period, total contract value, first-year value.
9. Compute off-invoice concessions and pocket price; compare with margin floor.
10. Taxes are determined by the tax engine at order or invoice, not estimated in quote totals presented as final.

### Proration example
```
annual subscription 12,000 per year; co-termed add-on starts with 146 days left in a 365-day term
calendar-day proration: 12,000 x 146 / 365 = 4,800.00
```

## 4. Price book change procedure

1. Product or pricing owner proposes changes with effective date, affected SKUs, currencies and rationale.
2. Finance validates margin impact; legal checks contractual price-protection commitments to existing customers.
3. CPQ administrator creates new price book entries with the effective date and end-dates the old entries; no in-place edits.
4. Regression tests run for affected products; sample quotes recalculated by a second person.
5. Decision recorded on open quotes: honour until expiry or re-quote.
6. Communication to sales with the date and talking points; deal desk monitors exceptions for one cycle.

## 5. Discount and leakage analytics

| Measure | Definition | Signal |
|---|---|---|
| Discount distribution by approver level | Count of quotes by discount band and approver | Clusters just below thresholds suggest anchoring |
| Pocket price band | Pocket price / list price distribution per SKU and segment | Wide bands signal inconsistent pricing |
| Off-invoice share | Off-invoice concessions / invoice price | Leakage outside the approval view |
| Approval cycle time | Submission to final approval, per level | Bottlenecks |
| Approval change rate | Approvals where approver changed price or terms / approvals | Near zero means the step adds little control value |
| Win rate by discount band | Wins / decided quotes per band | Tests whether deeper discounts actually win more |

Interpret win rate by discount band cautiously: deals receive deeper discounts because they are harder, so the relationship is confounded.
