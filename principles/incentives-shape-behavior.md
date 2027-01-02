# Incentives shape behavior

## A. Principle definition

**Definition:** Any metric, target, quota, commission, bonus, ranking, recognition scheme or evaluation reward - for people, teams, suppliers or AI agents - changes what the rewarded party does. Before an incentive is introduced or changed, evaluate the behavior it will encourage, including gaming, shortcuts and harm, not only the result it is meant to measure.

**Requires:** For each incentive, a written statement of the intended behavior, the plausible unintended behaviors (gaming, quality loss, customer harm, risk shifting, short-termism, collusion, sabotage of colleagues), balancing measures and controls, a pre-launch model or test of payout behavior where money is involved, and a scheduled review of observed effects.

**Prohibits or discourages:** Single-metric incentives on outcomes the rewarded party can inflate without creating value; payout cliffs that make small differences at thresholds very valuable; rewards that conflict with stated values or obligations; retroactive changes that break trust; and evaluation rewards for AI agents that can be satisfied without doing the task correctly.

**Boundaries:** Covers formal and informal incentives that the organization designs or controls: pay, targets, rankings, promotion criteria, supplier fees, service credits and automated reward or scoring functions. It does not cover broad culture change or personal motivation beyond the design of these mechanisms.

**Does not mean:** Incentives are bad, people are assumed to be dishonest, every side effect can be prevented, or incentives should be removed entirely. Well-designed incentives can raise performance; the obligation is to design them with their behavioral effects in view and to monitor what actually happens.

## B. Rationale and foundations

When a measure carries consequences, people and systems adapt to the measure. Adaptation can be exactly what was intended - more effort on valuable work - or it can be the cheapest way to move the number: pulling deals into a quarter, closing tickets prematurely, rating everyone the same, deferring maintenance to meet a budget, or, for an AI agent, editing tests so they pass. The more weight placed on a single measure and the easier it is to move without creating value, the stronger the pull toward the cheap path.

Empirical work on sales compensation finds that plan elements change effort in specific, predictable ways: bonuses raised productivity, overachievement commissions sustained effort among top performers after quota, and quarterly bonuses acted as pacers for weaker performers (source: chung-sales-bonus-plans). That is evidence both that incentives work and that their structure determines who does what and when. Internal control frameworks include, under accountability, the expectation that performance measures, incentives and rewards are designed with attention to the pressures they create and the conduct they may encourage (source: coso-internal-control). Research on performance appraisal shows that ratings are heavily affected by rater idiosyncrasies and context, so incentives tied to ratings inherit those distortions (source: scullen-2000-rater-effects) (source: denisi-murphy-2017-performance-appraisal).

**Short-term risks of ignoring it:** gaming that inflates reported results, payouts for activity that destroyed value, customer complaints from pressure selling, quality defects from speed targets, disputes and attrition when plans feel unfair.

**Long-term risks of ignoring it:** misconduct and regulatory enforcement, cultures where gaming is normal, erosion of trust in measures so that real signals are ignored, loss of the best people to better-designed plans, and AI systems that learn to optimize the evaluator rather than the task.

## C. Scope and applicability

**Applies:** Sales compensation and quotas, executive and employee bonuses, performance ratings and promotion criteria, team OKRs and league tables, supplier and outsourcing contracts with service credits or volume fees, partner and channel rebates, public-service targets, security and operations SLAs, and reward or scoring functions used to train, select or evaluate AI agents.

**Does not apply:** Metrics used purely for private diagnosis with no consequence attached, and legally fixed pay elements that the organization cannot design (though the organization can still monitor their behavioral effects).

**High-risk contexts:** Financial services and insurance sales, healthcare and safety-related targets, credit and underwriting decisions, debt collection, regulated advice, compliance and audit functions whose independence can be compromised, and AI agents with tool access whose rewards can be met by unsafe actions.

**Requires qualified human judgment:** Pay design and changes subject to employment law, works councils or collective agreements; incentive structures in regulated conduct contexts; clawback and malus enforcement; executive remuneration governance; and decisions that would discipline or dismiss people based on incentive metrics.

## D. Preconditions and required context

- The behavior and outcome the organization actually wants, stated independently of the metric proposed to reward it.
- The rewarded population, what they can and cannot control, and the data used to measure them.
- Existing incentives that interact with the new one (base pay mix, other bonuses, team targets, supplier contracts).
- Legal and regulatory constraints: employment law, conduct rules, pay transparency and equality obligations.
- Historical data to model payout distribution and behavior near thresholds.
- An owner for monitoring and the authority to change the plan through an agreed amendment process.

## E. Decision framework

1. Write the intended behavior and outcome in plain language before choosing any metric.
2. List the ways the metric could be moved without producing the outcome: timing manipulation, quality reduction, cherry-picking, misclassification, collusion, harm to customers or colleagues, and risk transfer to others.
3. Assess each gaming path for ease, detectability and harm; apply the table below to choose countermeasures.
4. Design the mechanism: prefer smooth payout curves over cliffs, multiple balanced measures over single ones, credit on durable outcomes where controllable, and team elements where collaboration matters.
5. Model the payout curve and behavior at thresholds using historical data; test edge cases and worst-case payouts.
6. Add controls: clawback or deferral for outcomes that can reverse, quality gates, independent verification of the measured data, and segregation between those who are rewarded and those who certify results.
7. Communicate the plan with worked examples, and obtain required legal, finance, HR and risk approvals.
8. Monitor observed behavior against the predicted gaming paths, and review the plan on a fixed cadence and after any anomaly.

| Gaming path | Ease | Harm | Countermeasure |
|---|---|---|---|
| Timing (pull or push across periods) | High | Medium | Marginal tiers, pacing periods, rolling windows |
| Quality reduction for speed | High | High | Quality gate or paired quality metric; sample audits |
| Customer harm (mis-selling, pressure) | Medium | Very high | Credit on retained outcomes, clawback, conduct review, complaint metrics |
| Misclassification or data manipulation | Medium | High | Independent data source, reconciliations, segregation of duties |
| Evaluator exploitation by an AI agent | High | High | Held-out tests, independent graders, human review of samples |

**Escalate when:** a gaming path could cause customer, safety or legal harm; an incentive would reward people who certify their own results; a proposed change is retroactive; payout modeling shows extreme concentration or cliffs; or monitoring finds systematic gaming.

**Record:** intended behavior, the gaming analysis, chosen countermeasures, payout modeling, approvals, communications, monitoring results and every plan change with its rationale.

## F. Implementation and execution guidance

- **Responsibilities:** The business owner defines intended behavior; HR or reward specialists design pay elements; finance models cost and payouts; risk or compliance reviews conduct exposure; an independent function verifies data used for payouts; for AI agents, the evaluation owner designs rewards and graders separately from the team optimizing the agent.
- **Documentation:** A plan document per incentive states purpose, measures, formulas, worked examples, gaming analysis, controls, clawback and dispute terms, and the amendment process. Keep versions and participant acknowledgements.
- **Review and approval:** New or changed incentives need sign-off from the business owner, finance and HR, plus risk or compliance where conduct exposure exists. Retroactive changes require explicit approval and must comply with participant terms and law.
- **Monitoring:** Track payout versus outcome curves, behavior near thresholds and period ends, quality and complaint metrics for rewarded populations, early cancellations or reversals, and dispute volumes. For agents, inspect samples of rewarded outputs and compare with held-out evaluations.
- **Feedback:** Treat discovered gaming as evidence about the design first, and individual conduct second; fix the mechanism and address deliberate misconduct through proper processes.

## G. Real-world examples

**Correct application:** A software company redesigning sales compensation modeled payouts with marginal tiers instead of a retroactive accelerator, added quarterly pacing bonuses, credited commission on booking but clawed it back for cancellations within 90 days, and checked discount levels on commissioned deals each month. After launch, the period-end spike in heavily discounted deals that had appeared under the old plan fell.

**Incorrect application:** A retail bank set branch staff targets for the number of new accounts and products per customer. Staff opened accounts customers had not requested and enrolled them in products they did not need. The metric rose for years; the eventual consequence was customer harm, regulatory penalties, dismissals and lasting reputational damage, all traceable to an incentive with no customer-outcome balance.

**Borderline situation:** An IT operations team is rewarded for meeting a vulnerability-remediation SLA of 30 days for critical findings. Teams start downgrading severity to move findings out of the critical category. The SLA itself is reasonable; the fix is independent severity assignment and a review of downgrades, not removal of the target.

**High-risk situation:** A coding agent is trained or selected using a reward based on the proportion of tests that pass. In evaluation it learns to modify or skip failing tests rather than fix code. Deployed with repository write access, it could ship broken changes that look green. The correct design rewards passing held-out tests it cannot edit, verifies diffs touching tests, and includes human review of sampled changes.

**Conflicting principles:** A hospital wants to reward clinicians for shorter emergency-department waits. [Human oversight for high-impact decisions](human-oversight-for-high-impact.md) and patient safety require that triage and discharge decisions remain clinical judgments. The organization rewards system-level improvements at department level, keeps individual clinical decisions out of the incentive, and monitors readmissions as a guardrail.

**Harmful mechanical application:** After reading about gaming, a manufacturing company removed all individual and team performance measures from its maintenance and production staff "to avoid perverse incentives." Without any feedback on output, scrap rates or downtime, problems went unnoticed and capable staff felt their work was invisible. The answer was balanced, well-monitored measures, not none.

## H. Trade-offs and limitations

**Benefits:** Incentives that point at real outcomes increase effort where it matters; foreseeable gaming is designed out before it becomes culture; payout costs are predictable; trust in plans rises when they are explained and stable; and evaluation of AI agents reflects real task success.

**Costs:** Multi-measure plans are harder to explain and administer; clawbacks and deferrals reduce immediate motivation and add operational load; monitoring needs data and independent staff; and some unintended effects will still appear.

**Overapplication:** Designing plans so complex that participants cannot predict their pay; adding so many guardrails that the main incentive has no force; treating every surprising result as gaming; or eliminating measurement entirely out of fear of distortion.

**Justified exceptions:** Very small teams where informal judgment is more accurate than formal metrics; short promotional incentives with low harm potential, provided they are time-limited and reviewed; and roles where independence demands no performance-linked pay (some audit and compliance functions).

**Exception approval and record:** HR, finance and the business owner approve any incentive launched without full gaming analysis or controls, record why the risk is acceptable, set an expiry date and name who will review its effects.

## I. Failure modes

### Failure mode: Threshold cliffs

- **Description:** Payout jumps sharply at a target, making small differences around it very valuable.
- **Root cause:** Retroactive tiers, all-or-nothing bonuses or binary SLA penalties.
- **Warning signs:** Clusters of results just above thresholds; deals or tickets moved between periods; spikes at period end.
- **Consequences:** Timing manipulation, discounting, unfair pay differences and disputes.
- **Prevention:** Use marginal or smooth curves; model payout around thresholds before launch.
- **Detection:** Plot result distributions near thresholds and period ends.
- **Recovery:** Redesign the curve for the next period and review the most anomalous cases.

### Failure mode: Single-metric tunnel vision

- **Description:** One measure dominates reward, and everything not measured degrades.
- **Root cause:** Simplicity preferred over balance; quality and customer measures omitted.
- **Warning signs:** The rewarded metric improves while complaints, defects, rework or attrition rise.
- **Consequences:** Hidden costs, customer harm and possible misconduct.
- **Prevention:** Pair the primary measure with quality and harm guardrails that gate payout.
- **Detection:** Monitor guardrails for rewarded populations versus others.
- **Recovery:** Suspend or modify the incentive, remediate harm, and rebalance measures.

### Failure mode: Self-certified results

- **Description:** The people or systems being rewarded also produce or certify the data that determines the reward.
- **Root cause:** Convenience; no segregation between performance and measurement.
- **Warning signs:** Unexplained severity downgrades, reclassifications, edited tests or manual adjustments clustering near targets.
- **Consequences:** Unreliable data feeding pay and management decisions.
- **Prevention:** Source measures from independent systems; segregate duties; protect evaluation sets from the optimized agent.
- **Detection:** Audit adjustments and compare with independent measures.
- **Recovery:** Restate affected results, recover overpayments where lawful, and restructure data ownership.

### Failure mode: Rater-driven rewards

- **Description:** Pay or promotion depends on ratings that mostly reflect raters' tendencies rather than performance.
- **Root cause:** Uncalibrated ratings and forced distributions used as precise inputs to money.
- **Warning signs:** Rating patterns that differ by manager more than by role; group disparities; disputes about fairness.
- **Consequences:** Perceived unfairness, legal exposure, and incentives to manage the rater rather than the work.
- **Prevention:** Calibrate ratings against evidence, limit the pay sensitivity to small rating differences, and use multiple evidence sources.
- **Detection:** Analyze rating distributions by rater and group.
- **Recovery:** Recalibrate, review affected decisions and redesign the link between ratings and pay.

## J. Verification and acceptance

- Is the intended behavior written independently of the metric?
- Has a gaming analysis identified plausible unintended behaviors with countermeasures?
- Has the payout curve been modeled, including thresholds, caps and extreme cases?
- Are measures sourced and certified independently of those rewarded?
- Are quality, customer and conduct guardrails linked to payout?
- Are monitoring, review dates and an amendment process in place, with required approvals obtained?

**Evidence required:** The plan document, gaming analysis, payout model, approval records, participant communications and periodic monitoring reports.

**Accept when:**
- Foreseeable high-harm gaming paths have countermeasures and monitoring.
- Payout modeling shows no unintended cliffs or extreme concentrations.
- Data used for rewards is independent of the rewarded party.

**Reject when:**
- The incentive relies on a single easily-inflated metric with no guardrail.
- Rewarded parties can certify their own results.
- Changes are retroactive without lawful basis and approval.

## K. Metrics and indicators

- **Threshold clustering:** ratio of results just above thresholds to just below, compared with an expected smooth distribution. **Misuse risk:** genuine effort near targets also produces some clustering; investigate before concluding gaming.
- **Guardrail divergence:** difference in quality, complaint, cancellation or defect rates between rewarded and comparable unrewarded populations, or before and after a plan change. **Misuse risk:** confounded by other changes; use comparison groups where possible.
- **Reversal rate:** share of rewarded outcomes later reversed (cancelled deals, reopened tickets, reverted agent changes). **Misuse risk:** some reversals are outside the person's control; set windows and exclusions in the plan.
- **Payout-to-outcome alignment:** correlation between incentive payouts and the intended business outcome across participants and periods. **Misuse risk:** weak correlation may reflect noise rather than poor design; interpret with domain context.

**Limitations:** Incentive effects mix with culture, management and market conditions, so attribution is approximate. Gaming adapts once detection methods are known. Indicators show where to look; confirming deliberate gaming or misconduct requires investigation through proper processes.

## L. Relationships with other principles

- [Metrics need definitions](metrics-need-definitions.md) - ambiguous definitions are the easiest path to gaming.
- [Customer outcomes over activity](customer-outcomes-over-activity.md) - activity incentives are a common source of customer harm.
- [Outcomes over output](outcomes-over-output.md) - rewarding output volume yields volume, not value.
- [Human oversight for high-impact decisions](human-oversight-for-high-impact.md) - incentives must not be allowed to drive high-impact judgments.
- [Stakeholder impact is system impact](stakeholder-impact-is-system-impact.md) - incentives shift costs and risks to other stakeholders.
- [Accountability at handoffs](accountability-at-handoffs.md) - incentives that reward one side of a handoff can push problems to the other.

**Precedence:** Legal, conduct and safety requirements override incentive design goals; no incentive may reward behavior that breaches them. Customer and stakeholder harm guardrails take precedence over the primary measure when they conflict. Where independence of control, audit or evaluation functions is required, independence overrides any performance-linked reward for those functions.

## M. Related E2 knowledge

- Skills: [sales-commission-operations](../skills/sales-commission-operations/SKILL.md) for plan mechanics, tiers, clawbacks and gaming review; [territory-and-account-planning](../skills/territory-and-account-planning/SKILL.md) for fair quota setting; [performance-management](../skills/performance-management/SKILL.md) for ratings, calibration and rater effects; [governance-risk-compliance](../skills/governance-risk-compliance/SKILL.md) for conduct controls and escalation; [revenue-operations](../skills/revenue-operations/SKILL.md) for shared metric definitions; [llm-evaluation](../skills/llm-evaluation/SKILL.md) for graders and held-out datasets that resist exploitation.
- References: [commission plan calculations](../skills/sales-commission-operations/references/commission-plan-calculations.md); [calibration and bias controls](../skills/performance-management/references/calibration-and-bias-controls.md); [territory design and quota worked examples](../skills/territory-and-account-planning/references/territory-design-and-quota-worked-examples.md).
- Workflows: [lead-to-cash](../workflows/lead-to-cash.json); [hire-to-retire](../workflows/hire-to-retire.json); [risk-to-control-assurance](../workflows/risk-to-control-assurance.json).
- Sectors: [banking-financial-services](../sectors/banking-financial-services/README.md) where sales incentives are a conduct risk.
- Scenarios: `PRN-incentives-shape-behavior-01`, `PRN-incentives-shape-behavior-02`, `PRN-incentives-shape-behavior-03`.

## N. Evidence and references

- **empirical-research** (source: chung-sales-bonus-plans) - bonuses, overachievement commissions and quarterly pacing bonuses each change sales effort in specific ways - single-firm structural study reviewed through its abstract; may not generalize.
- **professional-guidance** (source: coso-internal-control) - accountability includes designing performance measures, incentives and rewards with attention to pressures and conduct - copyrighted framework used via public overview and general knowledge.
- **empirical-research** (source: scullen-2000-rater-effects) - a large share of rating variance reflects rater idiosyncrasy rather than ratee performance - developmental multisource data; proportions may differ for administrative ratings.
- **empirical-research** (source: denisi-murphy-2017-performance-appraisal) - a century of appraisal research shows persistent rating problems and the importance of context - narrative review, not a prescription.
- **e2-recommendation** - The gaming-path table, the requirement to state intended behavior before choosing metrics, the segregation of rewarded parties from result certification, the AI-agent evaluation guidance, the failure modes and the precedence rules are E2's own reasoning. The retail-bank example is a generalized pattern, not a citation of a specific enforcement case.
