# Unit economics before scale

## A. Principle definition

**Definition:** Before committing resources to grow a product, channel, market or operating model, establish - from observed data where possible - what one more customer, order, transaction, request or unit contributes after all variable costs to acquire, serve and retain it, how long it takes to recover the cash invested, and which assumptions the result depends on.

**Requires:** A unit of analysis appropriate to the decision; contribution margin per unit including variable delivery, support, payment and fulfillment costs; acquisition cost and payback by channel; retention or repeat behavior by cohort; working-capital and cash timing; sensitivity to the key drivers; and an explicit statement of which figures are observed and which are forecast.

**Prohibits or discourages:** Scaling acquisition spend, headcount or capacity on the assumption that volume will fix negative contribution; treating blended averages as unit economics; omitting cost to serve, refunds, fraud, discounts or infrastructure that scales with usage; and presenting forecast lifetime value as if it were realized.

**Boundaries:** The principle governs decisions to scale something that already exists in a small form. It does not require immediate profitability, prohibit deliberate investment phases, or replace full financial planning, valuation or strategic choice.

**Does not mean:** Every unit must be profitable on day one, network effects and learning curves are ignored, fixed-cost leverage is irrelevant, or a single ratio such as LTV/CAC settles the question. It means the path to positive economics is explicit, evidenced as far as possible and monitored.

## B. Rationale and foundations

Growth multiplies whatever the economics of a unit already are. If each additional customer contributes positively after variable costs, more customers move the business toward covering fixed costs; if each contributes negatively, growth deepens losses and consumes cash faster. Volume can dilute fixed costs, but it cannot turn a negative contribution margin positive unless something about price, variable cost or mix actually changes with scale - and that "something" is an assumption to be tested, not a hope.

Managerial accounting provides the foundation: contribution margin, cost behavior and break-even analysis show how profit responds to volume and where the break-even point lies (source: openstax-managerial-accounting). Business model research separates creating value for customers from capturing enough of it to sustain the business, and warns that value can leak to imitators, partners or channels (source: teece-2010-business-models). Cloud financial management practice treats unit metrics - cost per transaction, per customer, per request - as the bridge between technology spend and business value, to be defined, validated and reviewed on a cadence (source: finops-framework). Retention modeling shows that customer survival curves differ by cohort and that naive constant-rate extrapolation misstates lifetime value (source: fader-hardie-retention). Management accounting principles stress that analysis must be relevant to the decision and trustworthy in its assumptions (source: cgma-management-accounting-principles).

**Short-term risks of ignoring it:** acquisition spend that never pays back, cash shortfalls as growth outpaces collections, infrastructure bills that grow faster than revenue, and pricing locked in before costs are understood.

**Long-term risks of ignoring it:** a business that is larger but less viable, forced down-rounds or restructuring, layoffs after over-hiring, customer harm when a service is withdrawn abruptly, and strategic options closed because capital was spent proving the wrong model at scale.

## C. Scope and applicability

**Applies:** New products, channels and markets before scale-up; subscription, marketplace, usage-based and transactional models; AI and cloud services where inference or compute cost scales with use; logistics and field-service expansion; lending and payments products with credit and fraud losses; and internal shared services deciding whether to extend to more users.

**Does not apply:** One-off strategic investments not driven by per-unit volume (for example a headquarters lease), mandated public services where the decision is how to deliver at lowest cost rather than whether to scale, and pure research spending explicitly funded as exploration.

**High-risk contexts:** Venture-funded growth where capital availability can disappear; consumer credit, insurance and payments where loss rates emerge with delay; regulated pricing; usage-based AI services with volatile model costs; and businesses where scaling commits long contracts or capacity that cannot be unwound quickly.

**Requires qualified human judgment:** Revenue recognition and cost capitalization choices that change reported margins; credit-loss and fraud provisioning; pricing that may raise competition or consumer-protection issues; investor communications about unit metrics; and any decision to accept negative contribution for a defined period.

## D. Preconditions and required context

- A clear unit of analysis matched to the decision (customer, order, transaction, request, seat, delivery route) and agreement on which costs vary with it.
- Cost data broken into variable, semi-variable and fixed, including support, payment fees, refunds, fraud, fulfillment, infrastructure and third-party usage charges.
- Acquisition spend and new-customer counts by channel and period, so acquisition cost is not blended across channels with different economics.
- Retention, repeat-purchase or usage data by cohort, with enough history or an honest statement that it is missing.
- Cash timing: when customers pay, when suppliers are paid, inventory or prepaid capacity, and available runway.
- The scaling decision under review, its size and reversibility, and who is authorized to approve it.

## E. Decision framework

1. State the scaling decision precisely (for example "triple paid acquisition in channel X over two quarters" or "open three new delivery regions").
2. Define the unit and list every cost that varies with it; reconcile totals to the ledger so nothing material is missing.
3. Compute contribution margin per unit from observed data for the most recent cohorts; mark any forecast input clearly.
4. Compute acquisition cost by channel and cohort payback (accounting for churn), and compare payback with expected customer life and available runway.
5. Run sensitivity on price, churn, acquisition cost, conversion and variable cost; find the switching value at which the decision turns negative.
6. Identify which drivers are expected to improve with scale (volume discounts, utilization, learning) and what evidence supports each.
7. Apply the table below, and choose the smallest scaling step that would test the most uncertain driver.
8. Set monitoring thresholds and a stop or slow-down trigger before scaling begins.

| Contribution per unit | Payback vs runway and customer life | Evidence quality | Decision |
|---|---|---|---|
| Positive | Comfortably shorter | Observed cohorts | Scale in steps, monitor thresholds |
| Positive | Longer than runway | Observed | Fix cash timing (prepayment, terms) or slow growth before scaling |
| Positive | Unknown | Forecast only | Run a bounded test to observe cohorts first |
| Negative | Any | Any | Do not scale acquisition; fix price, cost or mix and retest |
| Negative by design | Defined path to positive | Assumptions explicit and tested | Scale only within an approved investment envelope with kill criteria |

**Escalate when:** contribution is negative and a scale-up is still proposed; payback exceeds runway; the model depends on an unproven scale effect; key cost data cannot be reconciled; or unit metrics are about to be used in investor, lender or public statements.

**Record:** unit definition, cost mapping and reconciliation, cohort data used, calculations, sensitivity results and switching values, scale-effect assumptions with evidence, the decision, the approver and the monitoring triggers.

## F. Implementation and execution guidance

- **Responsibilities:** The business owner of the product or channel owns the scaling decision; finance or FP&A owns the unit-economics model and its reconciliation; operations and engineering supply cost-to-serve data; the investment committee or budget holder approves any planned period of negative contribution.
- **Documentation:** Keep a versioned unit-economics model with formulas visible, data sources, cohort tables and a change log. Every scaling proposal attaches the current model and states which inputs are observed versus assumed.
- **Review and approval:** Scaling steps above a defined spend or commitment threshold need finance review of the model and explicit sign-off on assumptions. Negative-contribution periods need an approved envelope, duration and exit criteria.
- **Monitoring:** Track contribution, acquisition cost, payback and retention by cohort and channel monthly; watch infrastructure and third-party cost per unit as volume grows; compare each new cohort with the model's assumptions and trigger review when they diverge beyond a set tolerance.
- **Data hygiene:** Allocate shared costs consistently, tag cloud and vendor costs to products, and avoid mixing bookings, billings and revenue in the same ratio.

## G. Real-world examples

**Correct application:** A meal-kit company planning national expansion measured contribution per order in its pilot region including packaging, spoilage, delivery and refunds, then tracked cohort reorder rates for six months. Contribution was positive but payback exceeded a year in one channel, so it expanded only through the channel with short payback and renegotiated courier rates before adding regions.

**Incorrect application:** A business-to-business software startup raised funds and tripled its sales team on a blended LTV/CAC of 4. The ratio used undiscounted lifetime value from three months of churn data and excluded onboarding engineers' time. When annual renewals arrived, churn in the newest segment was double the early rate, payback stretched beyond 30 months, and the company had to cut staff it had just hired.

**Borderline situation:** A consumer marketplace subsidizes the supply side in a new city, accepting negative contribution for six months to reach liquidity. This can be rational if prior cities show contribution turning positive at a known density. Without that evidence, the subsidy is an untested bet; the team approves a capped envelope and a density milestone that triggers withdrawal if missed.

**High-risk situation:** A fintech lender grows loan originations fivefold after early cohorts show low defaults. Those cohorts are young, and losses on consumer credit typically appear later. Scaling before loss curves mature risks capital and customers' financial wellbeing. The correct step is to cap growth, model losses on seasoned cohorts or external benchmarks, and get risk and credit sign-off.

**Conflicting principles:** A customer-success team proposes high-touch onboarding for all small accounts, which improves activation. [Customer outcomes over activity](customer-outcomes-over-activity.md) supports it; unit economics show it makes small accounts negative over their expected life. The resolution is a digital onboarding path with targeted human help where activation stalls, tested for both outcome and cost.

**Harmful mechanical application:** An AI product team blocked a free tier for a developer tool because each free user had negative contribution. The free tier was the main acquisition channel and converted to paid at a known rate; evaluated per free user it failed, but evaluated as acquisition cost per paying customer it was cheaper than paid ads. Choosing the wrong unit led to the wrong decision.

## H. Trade-offs and limitations

**Benefits:** Scaling decisions rest on observed economics; cash crises from unrecovered acquisition spend are anticipated; pricing and cost-to-serve problems surface while they are cheap to fix; and investors, lenders and boards receive more credible numbers.

**Costs:** Cohort data takes time to accumulate, which can delay growth in markets where speed matters; cost allocation requires effort and judgment; and early unit economics are noisy, so decisions still carry uncertainty.

**Overapplication:** Refusing any investment phase with negative contribution even when scale effects are well evidenced; choosing a unit that hides strategic value (such as free users who drive acquisition); and over-allocating fixed costs to units so that every marginal decision looks negative.

**Justified exceptions:** Approved investment phases with a credible, tested path to positive contribution; strategic or regulatory commitments where scale is mandated; and platform or network businesses where value per unit depends on density, provided density thresholds are set and monitored.

**Exception approval and record:** The budget holder and finance jointly approve any scale-up with negative or unproven contribution, recording the envelope, the assumptions that must hold, the evidence for them, the review dates and the kill criteria.

## I. Failure modes

### Failure mode: Blended-average blindness

- **Description:** Aggregate metrics hide a channel, segment or product line with negative economics.
- **Root cause:** Unit economics computed only at company level.
- **Warning signs:** Healthy blended ratios with rising losses in one region or channel; acquisition shifting toward cheaper-looking but low-retention sources.
- **Consequences:** Growth concentrates in the worst segment while the average still looks acceptable.
- **Prevention:** Report contribution, acquisition cost and payback by channel, segment and cohort.
- **Detection:** Decompose changes in blended metrics into mix and rate effects.
- **Recovery:** Cut or reprice the negative segment and restate the model.

### Failure mode: Forecast lifetime value treated as fact

- **Description:** Projected lifetime value from early data is used as if realized.
- **Root cause:** Constant churn extrapolation from young cohorts and optimistic expansion assumptions.
- **Warning signs:** LTV figures with no cohort age stated; payback quoted without churn.
- **Consequences:** Overspending on acquisition and unpleasant surprises at renewal.
- **Prevention:** Use cohort payback, discounting and heterogeneity-aware retention models; label projections.
- **Detection:** Compare each cohort's actual cumulative margin with the forecast.
- **Recovery:** Re-forecast with observed curves and adjust acquisition budgets.

### Failure mode: Hidden cost to serve

- **Description:** Support, onboarding, infrastructure, refunds or fraud costs are excluded from unit cost.
- **Root cause:** These costs sit in shared budgets and are not tagged to products or customers.
- **Warning signs:** Gross margin falling as volume grows; support headcount rising faster than customers.
- **Consequences:** Apparently profitable growth that worsens operating losses.
- **Prevention:** Tag and allocate variable shared costs; reconcile unit model totals to the ledger.
- **Detection:** Track cost-to-serve per unit over time and by segment.
- **Recovery:** Re-cost, reprice or redesign service levels for affected segments.

### Failure mode: Scale effects assumed, not tested

- **Description:** The plan relies on unit costs falling with volume without evidence.
- **Root cause:** Optimism and supplier or utilization assumptions taken from pitches rather than contracts or data.
- **Warning signs:** Model shows improvement only beyond a volume never yet reached.
- **Consequences:** Losses grow with scale; commitments made on capacity that stays underused.
- **Prevention:** Require contracts, quotes or pilot data for each scale assumption; scale in steps that test them.
- **Detection:** Compare unit cost at each volume step with the modeled curve.
- **Recovery:** Pause scaling, renegotiate or redesign the cost base, and reset the plan.

## J. Verification and acceptance

- Is the unit of analysis appropriate to the decision, and does the cost mapping reconcile to the ledger?
- Is contribution per unit computed from observed cohorts, with forecast inputs labelled?
- Are acquisition cost and payback shown by channel and cohort, accounting for churn and discounting?
- Have sensitivity and switching values been computed for the key drivers?
- Are scale-effect assumptions backed by contracts, quotes or pilot data?
- Are monitoring thresholds and stop triggers set before scaling?

**Evidence required:** The versioned model, cohort tables, ledger reconciliation, sensitivity results, evidence for scale assumptions, and the approval record including any exception.

**Accept when:**
- Contribution is positive on observed data, or an approved investment envelope with tested assumptions and kill criteria exists.
- Payback fits within runway and expected customer life under plausible downside cases.
- Metrics are segmented and reconciled.

**Reject when:**
- Scale is justified by blended or undiscounted ratios alone.
- Material variable costs are missing or unreconciled.
- The case depends on an untested scale effect without a staged test.

## K. Metrics and indicators

- **Contribution margin per unit:** (revenue per unit - variable costs per unit), by segment and cohort. **Misuse risk:** the variable/fixed boundary can be drawn to flatter the result; document the cost mapping.
- **Cohort payback period:** months until cumulative contribution from a cohort recovers its acquisition cost, including churn. **Misuse risk:** young cohorts give unstable estimates; show the cohort age and confidence.
- **Cost to serve per unit:** support, onboarding, infrastructure and fulfillment cost divided by active units. **Misuse risk:** allocation methods for shared costs can shift cost between products; keep the method stable and disclosed.
- **Discounted lifetime value to acquisition cost:** discounted cohort margin over expected life divided by acquisition cost, by channel. **Misuse risk:** easily inflated by constant-churn extrapolation; never use it alone.

**Limitations:** Unit metrics depend on cost allocation choices, cohort maturity and stable definitions; they describe the past and must be re-validated as the mix of customers and channels changes. They do not capture strategic value, option value or network effects without explicit modeling.

## L. Relationships with other principles

- [Strategy requires tradeoffs](strategy-requires-tradeoffs.md) - unit economics inform which markets and segments to choose and which to exclude.
- [Customer outcomes over activity](customer-outcomes-over-activity.md) - better outcomes must be deliverable at a sustainable cost to serve.
- [Metrics need definitions](metrics-need-definitions.md) - LTV, CAC and payback are meaningless without fixed definitions.
- [Prefer reversible decisions under uncertainty](reversible-decisions.md) - scale in steps that can be reversed while economics are uncertain.
- [Evidence over intuition](evidence-over-intuition.md) - observed cohorts outrank projected curves.
- [Evidence before claims](evidence-before-claims.md) - unit metrics quoted to investors or lenders need evidence and consistent definitions.

**Precedence:** Legal, regulatory and customer-protection obligations override unit-economics optimization; a product cannot cut required safeguards to improve margin. Strategy decides which segments matter; unit economics decides whether and how fast a chosen segment can be scaled, and an approved strategic investment phase can override short-term negative contribution only within an explicit, recorded envelope. When customer outcomes and unit economics conflict, the decision is escalated as a designed trade-off rather than defaulted to either side.

## M. Related E2 knowledge

- Skills: [business-model-design](../skills/business-model-design/SKILL.md) for contribution margin, CAC, LTV, payback and assumption testing; [financial-planning-analysis](../skills/financial-planning-analysis/SKILL.md) for driver-based models and scenarios; [pricing-revenue-management](../skills/pricing-revenue-management/SKILL.md) for price, discount and leakage effects on contribution; [cloud-cost-optimization](../skills/cloud-cost-optimization/SKILL.md) for unit cost of cloud and AI workloads; [entrepreneurship-fundraising](../skills/entrepreneurship-fundraising/SKILL.md) for runway and investor framing; [go-to-market-strategy](../skills/go-to-market-strategy/SKILL.md) for channel and motion economics.
- References: [unit economics worked example](../skills/business-model-design/references/unit-economics-worked-example.md); [FinOps playbook](../skills/cloud-cost-optimization/references/finops-playbook.md); [price elasticity, waterfall and discounts](../skills/pricing-revenue-management/references/price-elasticity-waterfall-discounts.md); [cap table, instruments and runway](../skills/entrepreneurship-fundraising/references/cap-table-instruments-runway.md).
- Workflows: [strategy-to-execution](../workflows/strategy-to-execution.json); [lead-to-cash](../workflows/lead-to-cash.json).
- Sectors: [software-saas](../sectors/software-saas/README.md); [retail-ecommerce](../sectors/retail-ecommerce/README.md); [banking-financial-services](../sectors/banking-financial-services/README.md) for credit-loss timing.
- Scenarios: `PRN-unit-economics-before-scale-01`, `PRN-unit-economics-before-scale-02`, `PRN-unit-economics-before-scale-03`.

## N. Evidence and references

- **professional-guidance** (source: openstax-managerial-accounting) - contribution margin, cost behavior and break-even analysis as the basis for volume decisions - introductory text with simplified cost behavior.
- **professional-guidance** (source: teece-2010-business-models) - value creation must be paired with a mechanism for capturing value that resists imitation and leakage - conceptual peer-reviewed article, not empirical evidence, and without quantitative thresholds.
- **professional-guidance** (source: finops-framework) - define, validate and review unit metrics that relate technology spend to business value - practitioner framework; verify provider pricing separately.
- **empirical-research** (source: fader-hardie-retention) - cohort retention projection that accounts for heterogeneity instead of constant churn - fits contractual discrete-period renewals; validate on own cohorts.
- **professional-guidance** (source: cgma-management-accounting-principles) - decision support must be relevant, value-focused and based on trustworthy assumptions - principles-level; does not prescribe methods.
- **e2-recommendation** - The scaling decision table, the observed-versus-forecast labelling rule, the staged-scaling and kill-trigger practice, the failure modes and the precedence rules are E2's own reasoning; numeric thresholds must be set per organization, capital cost and risk appetite.
