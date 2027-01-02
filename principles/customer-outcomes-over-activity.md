# Customer outcomes over activity

## A. Principle definition

**Definition:** Customer-facing work is judged by the progress the customer or beneficiary actually makes toward the goal that brought them to the organization - a resolved problem, a completed task, value realized from a purchase - not by the volume of calls, emails, tickets, touchpoints, features or campaigns the organization produces on their behalf.

**Requires:** A written statement of the customer outcome for each customer-facing process, a baseline, an observable measure of that outcome taken from the customer's side of the interaction, at least one guardrail for customer harm, and a documented hypothesis linking any activity metric to the outcome it is supposed to move.

**Prohibits or discourages:** Reporting activity counts as success; setting targets on contact volume, handle time, touches per account or tickets closed without a paired outcome measure; celebrating engagement that the customer did not want; and interventions that raise internal numbers while customers repeat contacts, abandon tasks or quietly leave.

**Boundaries:** The principle covers customers, users, patients, citizens and other beneficiaries of a service. It governs what customer-facing teams optimize and report. It does not decide which customers to serve or whether serving them is economically viable; those questions belong to strategy and unit economics.

**Does not mean:** Activity data is useless, customers always get what they ask for, every outcome can be measured precisely, or the organization must absorb unlimited cost to please each customer. Activity remains a legitimate leading indicator and capacity input once its link to outcomes is shown.

## B. Rationale and foundations

Activity is easy to count because the organization generates it; outcomes are harder because they happen in the customer's world, often later and partly outside the organization's control. That asymmetry pulls dashboards, targets and status reports toward what is convenient. A support team can lower average handle time by ending calls before the problem is fixed; a success team can log more check-ins while adoption stalls; a marketing team can double email sends while unsubscribes and complaints climb. Each of those moves looks like progress on an activity chart.

Customers buy products and services to make progress in a particular circumstance, and the circumstance predicts what they value better than internal categories do (source: christensen-jobs-to-be-done). Satisfaction measurement guidance treats customer perception as something to be planned, sampled and acted upon rather than inferred from internal effort (source: iso-10004-overview). Research on loyalty metrics shows that no single customer score should be assumed to predict growth without validation in context (source: keiningham-nps-growth), and field experiments show that intervening with the customers who look most at risk can be less effective than targeting those whose outcome the intervention can actually change (source: ascarza-retention-futility). Together these support a simple position: define what the customer is trying to achieve, measure it as directly as practical, and treat activity as an instrument whose value must be demonstrated.

**Short-term risks of ignoring it:** wasted capacity on contacts that do not help, repeat contacts and escalations, misleading status reports, staff pushed to behave in ways customers dislike, and complaints that arrive after the dashboard has been declared green.

**Long-term risks of ignoring it:** churn and contraction that appear suddenly at renewal, eroded trust and reputation, regulatory exposure where customer harm is a conduct issue, product and service investment steered by misleading signals, and an organization that becomes skilled at producing activity rather than value.

## C. Scope and applicability

**Applies:** Customer support, customer success, onboarding, account management, service design, public digital services, customer-facing marketing and sales motions, AI assistants and agents that interact with customers, and any internal service team whose "customers" are colleagues (IT help desks, shared services).

**Does not apply:** Pure internal engineering hygiene with no customer path (use [Outcomes over output](outcomes-over-output.md) instead), statutory obligations that must be performed regardless of customer preference (for example identity checks or mandated disclosures), and capacity planning that legitimately needs activity forecasts as an input.

**High-risk contexts:** Vulnerable customers (health, debt, bereavement, disability), regulated financial and insurance products where outcomes are a conduct requirement, safety-relevant services, automated or AI-driven customer interactions at scale, retention programs that may obstruct cancellation, and any metric tied to pay.

**Requires qualified human judgment:** Defining outcomes for vulnerable or protected groups, deciding when a customer's stated wish conflicts with their interest or with law, interpreting consumer-protection and fair-treatment obligations, and choosing guardrail thresholds where a breach would mean material harm.

## D. Preconditions and required context

- The customer segment and the job or goal they are trying to accomplish, written in the customer's terms and confirmed by research rather than assumed.
- The current activity metrics in use, who sees them, and whether any are tied to targets, pay or vendor contracts.
- At least one outcome signal observable from the customer side (task completion, first-contact resolution confirmed by absence of repeat contact, time to first value, retention, complaint and cancellation reasons).
- Data definitions and data-use permissions for the outcome signals, including any limits on using personal data for measurement.
- The cost-to-serve envelope and service-level commitments, so outcome improvements can be traded against cost explicitly.
- Known vulnerable-customer, accessibility and regulatory obligations that constrain how outcomes may be pursued.

## E. Decision framework

1. Name the customer and the outcome. Write one sentence: "[Segment] is trying to [goal] in [circumstance]; success for them looks like [observable result]."
2. Inventory the activity metrics currently driving the work and mark which are targets, which are reported upward and which affect pay or contracts.
3. For each activity metric, write the hypothesis that links it to the customer outcome ("more proactive check-ins lead to faster adoption because..."). Where no plausible link exists, demote the metric to operational monitoring only.
4. Choose one primary outcome measure and one to three guardrails (repeat contact, complaint rate, cancellation friction, accessibility failures, harm to vulnerable customers). Fix definitions, baseline and measurement window before acting.
5. Test whether the activity actually moves the outcome: compare cohorts, run a holdout or controlled experiment where feasible, and look for customers whose outcomes the activity cannot change.
6. Decide using the table below; reallocate effort from activities with no demonstrated effect to those with one.
7. Set targets on outcomes and guardrails, not on raw activity; keep activity visible as a capacity and leading-indicator view.
8. Review outcome and guardrail trends on a fixed cadence, read qualitative feedback alongside numbers, and retire activities whose link has broken.

| Observation | Interpretation | Action |
|---|---|---|
| Activity up, outcome up, guardrails stable | Link plausible | Keep, but confirm causality before scaling spend |
| Activity up, outcome flat | Activity is not the constraint | Stop scaling the activity; diagnose the real barrier |
| Activity up, outcome down or guardrail breached | Activity is causing harm or displacing value | Stop or redesign immediately; review affected customers |
| Activity down, outcome up | Previous activity was waste or friction | Bank the saving; check no hidden segment lost out |
| Outcome cannot be observed directly | Measurement gap | Use validated proxies plus research; state the gap explicitly |

**Escalate when:** a guardrail indicates harm to vulnerable customers; an activity target is tied to pay or vendor fees and appears to drive customer-hostile behavior; an outcome measure would require new personal-data processing; or a proposed change would make cancellation, complaint or escalation harder.

**Record:** the outcome statement, metric definitions and baselines, the activity-to-outcome hypotheses and test results, guardrail thresholds, decisions to stop or keep activities, and the owner who accepted any residual risk.

## F. Implementation and execution guidance

- **Responsibilities:** The customer-facing function head owns the outcome definition and targets; analytics owns metric definitions and validation; frontline leads own day-to-day use; compliance or customer-protection specialists review guardrails in regulated or vulnerable contexts.
- **Documentation:** Maintain an outcome sheet per journey (customer goal, outcome measure, guardrails, activity metrics with their hypotheses, data sources, owners). Link it from success plans, support model documents and service blueprints so frontline staff see the same definition as executives.
- **Review and approval:** Any new activity target, or any change that ties an activity metric to pay or supplier fees, needs sign-off from the outcome owner after checking the guardrails. Retention offers and cancellation flows need customer-protection review before launch.
- **Monitoring:** Track the outcome and guardrails per segment, not only in aggregate; watch repeat-contact and complaint reasons; sample real interactions; re-validate activity-to-outcome links at least quarterly and after major process, product or staffing changes.
- **AI and automation:** When an assistant or agent handles customers, evaluate it on whether customers' issues are resolved and on harm guardrails, not on deflection rate or conversation count; keep a fast route to a human.

## G. Real-world examples

**Correct application:** A business-software vendor's success team had a target of two check-in calls per account per month. Analysis showed accounts with many calls renewed no better than others; accounts that completed a specific reporting workflow within 60 days renewed far more often. The team replaced the call target with an onboarding milestone for that workflow, guarded by a customer-effort survey, and reassigned half the call time to guided setup sessions.

**Incorrect application:** A telecom contact center was told to cut average handle time by 20 percent. Agents began transferring difficult calls and closing chats before confirming a fix. Handle time fell on schedule, the quarterly report was green, and repeat contacts, complaints to the regulator and early contract cancellations all rose over the following two quarters before anyone connected the change to the target.

**Borderline situation:** A public-sector benefits service measures the share of applications completed online. Online completion is genuinely linked to faster decisions, so it is a reasonable proxy, but pushing it hard risks excluding people who need assisted routes. The team keeps the digital measure, adds a guardrail on assisted-channel wait times and outcomes, and reports both together.

**High-risk situation:** A lender deploys an AI chat agent for customers in arrears. It is scored on conversations closed without human handoff. Customers in financial difficulty, some disclosing illness, are steered to self-serve payment plans they cannot sustain. The correct response is to score the agent on sustainable resolutions and vulnerability detection, require human escalation for disclosed hardship, and review past conversations for harm.

**Conflicting principles:** An insurer wants to measure claim-resolution outcomes by tracking what happens to customers after a claim, which would need additional personal data. [Privacy by minimization](privacy-by-minimization.md) limits that. The team uses short, consented follow-up surveys plus aggregated complaint and re-claim data instead of linking third-party data, accepting a noisier outcome signal in exchange for lawful, proportionate processing.

**Harmful mechanical application:** A hospital outpatient service, told to focus on patient outcomes, stopped reporting appointment volumes and waiting-list throughput because they were "activity." Capacity planning lost its inputs, clinics were understaffed, and waits lengthened. Activity data was still needed as an operational input; the error was removing it rather than subordinating it to outcome measures.

## H. Trade-offs and limitations

**Benefits:** Effort shifts to work customers value; waste from unhelpful contacts falls; churn and complaints are caught earlier; staff are freed from targets that force them to act against customers; reports to leadership describe value delivered rather than effort spent.

**Costs:** Outcome measures take longer to observe, need cleaner data and cross-functional joins, and are partly outside the team's control, which makes accountability harder to assign. Controlled tests of activities need volume, time and analytical skill. Some outcomes are only measurable through research rather than telemetry.

**Overapplication:** Discarding activity data that capacity planning, staffing models and cost control legitimately need; refusing to act until a perfect outcome measure exists; giving customers whatever they request when a better outcome requires saying no; and holding frontline staff accountable for outcomes driven by product defects or policy they cannot change.

**Justified exceptions:** Mandatory regulatory activities that must be performed and counted regardless of customer value; incident and safety communications where reach is the objective; early-stage services with too few customers to observe outcomes, where activity proxies are used temporarily with a dated plan to replace them.

**Exception approval and record:** The outcome owner approves any period of activity-only targets, states why, sets an end date or trigger for review, and records the guardrails that remain in force. Exceptions in regulated or vulnerable-customer contexts also need compliance sign-off.

## I. Failure modes

### Failure mode: Handle-time squeeze

- **Description:** Efficiency targets on time per contact push staff to end interactions before the customer's issue is resolved.
- **Root cause:** An activity metric set as a target without a paired resolution or repeat-contact measure.
- **Warning signs:** Falling handle time with rising transfers, reopens or repeat contacts within seven days; agents describing "getting them off the phone."
- **Consequences:** Higher total workload, worse customer effort, complaints, regulatory attention in conduct-sensitive sectors, and staff burnout.
- **Prevention:** Pair any efficiency measure with first-contact resolution confirmed by absence of repeat contact; do not tie handle time to individual pay.
- **Detection:** Join contacts by customer to compute repeat-contact rate; sample recordings for premature closure.
- **Recovery:** Remove the target, contact affected customers where harm occurred, retrain, and restate the reported results with the guardrail alongside.

### Failure mode: Engagement theater

- **Description:** Teams generate touchpoints - newsletters, check-ins, health-score "plays" - that customers neither asked for nor benefit from.
- **Root cause:** Success measured by touches per account and plays executed, plus a health score that rewards activity signals.
- **Warning signs:** Low reply or open rates, rising unsubscribes, executive sponsors declining meetings, health scores green until renewal loss.
- **Consequences:** Wasted capacity, customer annoyance, and a false sense of security about renewals.
- **Prevention:** Validate health-score inputs against later renewal outcomes and remove activity signals that add no predictive value.
- **Detection:** Back-test touches against outcomes by cohort; ask customers directly what helped.
- **Recovery:** Cut low-value touches, redeploy effort to outcome milestones, and recalibrate the score.

### Failure mode: Proxy drift

- **Description:** A proxy that once tracked customer outcomes keeps being optimized after the link has broken.
- **Root cause:** No scheduled re-validation; the proxy became a target and behavior adapted to it.
- **Warning signs:** The proxy improves while complaints, retention or task success do not; segments diverge from the aggregate.
- **Consequences:** Decisions and investment steered by a misleading signal for months.
- **Prevention:** Record each proxy's hypothesis and review date; report proxies only next to the outcome they stand for.
- **Detection:** Periodic correlation and cohort checks between proxy and outcome; qualitative research.
- **Recovery:** Demote the proxy, revisit decisions it justified, and select or construct a better-linked measure.

### Failure mode: Rescue the wrong customers

- **Description:** Retention effort is concentrated on the highest-risk customers even though the intervention does not change their outcome.
- **Root cause:** Confusing risk with responsiveness to intervention.
- **Warning signs:** Retention campaigns with high cost and no measurable lift; satisfied customers reacting badly to unsolicited renewal contact.
- **Consequences:** Spend without effect and, sometimes, prompted churn among customers who would have stayed.
- **Prevention:** Test interventions with randomized holdouts and target by estimated uplift.
- **Detection:** Compare treated and holdout churn by segment.
- **Recovery:** Stop untargeted campaigns, reassign capacity, and redesign the offer around what changed outcomes.

## J. Verification and acceptance

- Is the customer outcome written in the customer's terms and confirmed by research or behavioral evidence?
- Does every reported activity metric have a written hypothesis linking it to that outcome, and has the link been tested?
- Are guardrails defined for repeat contact, complaints, cancellation friction and vulnerable-customer harm?
- Are targets set on outcomes and guardrails rather than raw activity, and are any pay-linked metrics reviewed for customer-hostile incentives?
- Are outcomes reported by segment, so averages cannot hide a harmed group?

**Evidence required:** The outcome sheet, metric definitions with baselines, test or cohort analysis for each retained activity, guardrail trends, a sample of real interactions reviewed, and approval records for exceptions.

**Accept when:**
- Outcome and guardrail measures are defined, baselined and reported together.
- Each activity target retained has evidence that it moves the outcome without breaching guardrails.
- Segment-level results show no group materially worse off.

**Reject when:**
- Success is claimed from activity counts alone.
- A guardrail breach is unexplained or unaddressed.
- An activity target is tied to pay or vendor fees without a paired outcome measure.

## K. Metrics and indicators

- **Resolution without repeat contact:** share of issues with no further contact on the same topic within a defined window (for example seven days), computed by joining contacts per customer. **Misuse risk:** customers who give up also stop contacting; pair with complaint and cancellation data.
- **Time to first value:** median days from contract or sign-up to an agreed value milestone, by cohort. **Misuse risk:** teams may define the milestone loosely so it is reached earlier; fix the definition with the customer at handoff.
- **Retention by cohort (logo and gross revenue):** survival of customers and recurring revenue for a starting cohort over time. **Misuse risk:** lags behind the cause by months, and expansion can mask churn if only net figures are shown.
- **Customer effort or task-success rate:** survey or observed completion for a specific journey. **Misuse risk:** survey timing and wording bias results; validate against behavior.

**Limitations:** Outcome measures are partly outside the team's control, lag behind actions, and can be distorted once targeted. No single loyalty or satisfaction score is a sufficient outcome measure on its own; use a small set triangulated with qualitative research.

## L. Relationships with other principles

- [Outcomes over output](outcomes-over-output.md) - the general rule for initiatives; this principle specializes it to customer-facing value.
- [Incentives shape behavior](incentives-shape-behavior.md) - activity targets tied to pay are the most common cause of customer-hostile behavior.
- [Metrics need definitions](metrics-need-definitions.md) - outcome measures fail without precise, versioned definitions.
- [Stakeholder impact is system impact](stakeholder-impact-is-system-impact.md) - customer outcomes sit alongside staff, partner and societal effects.
- [Unit economics before scale](unit-economics-before-scale.md) - better customer outcomes must still be affordable to deliver.
- [Privacy by minimization](privacy-by-minimization.md) - limits how much customer data may be gathered to observe outcomes.

**Distinction:** This principle and [Outcomes over output](outcomes-over-output.md) form an overlap group. Customer outcomes over activity asks *whose progress counts* and answers "the customer's or beneficiary's, observed from their side"; it targets customer-facing operations where effort is counted in contacts, touches and campaigns. Outcomes over output asks *what counts as done* for any team or initiative, including internal and non-customer work, and answers "the intended change, not the deliverable shipped." When an initiative is customer-facing, apply both: outcomes over output requires a stated intended change; this principle requires that change to be the customer's outcome with customer-harm guardrails.

**Precedence:** Law, regulation, safety and vulnerable-customer protections override any outcome target. Where a customer outcome conflicts with privacy minimization, the lawful and proportionate measurement approach wins and the measurement gap is recorded. Where better outcomes would make the service economically unsustainable, the conflict is escalated as a trade-off decision under unit economics rather than resolved silently by either side.

## M. Related E2 knowledge

- Skills: [customer-success](../skills/customer-success/SKILL.md) for outcome-based success plans, health scores and uplift targeting; [customer-experience](../skills/customer-experience/SKILL.md) for journey measurement and closed-loop feedback; [customer-support](../skills/customer-support/SKILL.md) for resolution-focused support models; [customer-onboarding](../skills/customer-onboarding/SKILL.md) for time-to-first-value milestones; [product-discovery](../skills/product-discovery/SKILL.md) for establishing the customer's job before designing activity.
- References: [health scoring and retention maths](../skills/customer-success/references/health-scoring-and-retention-maths.md); [CX measurement](../skills/customer-experience/references/cx-measurement.md).
- Workflows: [customer-issue-to-resolution](../workflows/customer-issue-to-resolution.json); [service-design-to-operation](../workflows/service-design-to-operation.json).
- Sectors: [software-saas](../sectors/software-saas/README.md); [public-sector](../sectors/public-sector/README.md); [banking-financial-services](../sectors/banking-financial-services/README.md) where customer outcomes are a conduct expectation.
- Scenarios: `PRN-customer-outcomes-over-activity-01`, `PRN-customer-outcomes-over-activity-02`, `PRN-customer-outcomes-over-activity-03`.

## N. Evidence and references

- **professional-guidance** (source: christensen-jobs-to-be-done) - framing of customers "hiring" offerings to make progress in a circumstance, used here to write outcome statements - practitioner framing with case examples, not tested evidence of demand.
- **normative-standard** (source: iso-10004-overview) - customer satisfaction should be deliberately monitored and measured and the results used for improvement - only the public overview was consulted; it does not prescribe specific metrics.
- **empirical-research** (source: keiningham-nps-growth) - no single loyalty metric should be assumed to be the best predictor of growth without validation - studied specific industries and periods.
- **empirical-research** (source: ascarza-retention-futility) - targeting the highest-risk customers can be less effective than targeting those whose behavior an intervention changes - field-experiment findings that must be retested in each context.
- **empirical-research** (source: fader-hardie-retention) - retention projections must account for customer heterogeneity rather than extrapolating a constant rate - suits contractual, discrete-period renewal settings.
- **professional-guidance** (source: govuk-service-manual) - define a service's purpose from user needs, derive benefits and hypotheses, and combine metrics with user research - written for UK public services; the method generalizes, the mandatory KPIs do not.
- **e2-recommendation** - The outcome sheet, the activity-to-outcome hypothesis requirement, the decision table, the guardrail set, the failure modes and the precedence rules are E2's own synthesis and should be adapted to the organization's context and obligations.
