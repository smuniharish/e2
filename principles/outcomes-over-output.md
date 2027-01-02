# Outcomes over output

## A. Principle definition

**Definition:** An initiative, project, team or agent task is judged by whether it produced the change it was undertaken to cause - a behavior shifted, a cost lowered, a risk reduced, a capability adopted - and deliverables, milestones and velocity are treated as intermediate evidence on the way to that change, not as the result itself.

**Requires:** Before work is funded or started, a written intended outcome with an owner, a baseline, a measure, a measurement window after delivery, and the conditions that would show the expected benefit will not materialize; after delivery, an actual check of the outcome and a decision about what to do next.

**Prohibits or discourages:** Declaring success at "shipped," "go-live" or "project closed"; roadmaps that commit only to feature lists and dates; reporting velocity, story points, lines of code, documents produced or milestones hit as if they were value; and continuing to fund work whose intended outcome has been shown to be unreachable.

**Boundaries:** The principle applies to any purposeful work - customer-facing or internal, commercial or public, human or agent-executed. It sets what "done" means and how success is reported. It does not prescribe a delivery method, and it does not remove the need for output control (scope, schedule, cost, quality) during delivery.

**Does not mean:** Outputs do not matter, teams should not commit to dates, every outcome must be measured with an experiment, or delivery teams are personally liable for outcomes that depend on adoption, markets or decisions outside their control. Contractual deliverables and regulatory outputs still have to be delivered as specified.

## B. Rationale and foundations

Outputs are visible, countable and finish on a date; outcomes are often delayed, diffuse and shared across teams. Governance systems therefore drift toward tracking outputs: a project board sees milestones turn green, a portfolio sees projects closed, a team sees velocity rise. None of these show whether anything improved. A reporting system can be flawless at measuring output and still silent about value.

Several sources support putting the intended change first. Government digital-service guidance tells teams to state a service's purpose, derive a small number of benefits, express work as hypotheses ("doing X will lead to benefit Y because Z") and measure against them while building, not afterwards (source: govuk-service-manual). Public investment appraisal guidance treats monitoring and evaluation of benefits as part of the decision, not an afterthought (source: uk-green-book). Project management guidance distinguishes the outputs a project creates from the outcomes and benefits those outputs are meant to enable (source: iso-21502-overview). Research on software delivery links technical and cultural capabilities to delivery performance and then to organizational outcomes, and reports that user-centricity is associated with higher organizational performance - delivery speed alone is not the goal (source: dora-research). Controlled experiments on large web properties show that many changes believed to be improvements do not move the metrics they were meant to move, which is why outcome checks are needed after delivery (source: kohavi-online-controlled-experiments).

**Short-term risks of ignoring it:** effort spent on features nobody uses, false reassurance in status reports, scope that grows to hit output targets, and teams that cannot say whether last quarter's work helped.

**Long-term risks of ignoring it:** portfolios full of completed projects with unrealized benefits, accumulating maintenance cost for unused capability, credibility loss when promised benefits never appear, and a culture that rewards shipping over learning.

## C. Scope and applicability

**Applies:** Product roadmaps, project and program business cases, portfolio funding decisions, internal platform and tooling work, process and organizational change, data and analytics initiatives, AI agent tasks and evaluations, policy programs, and team objectives.

**Does not apply:** Contractual deliverables whose acceptance criteria are fixed by the counterparty (the contract defines done, though the buyer should still track outcomes); legally mandated outputs such as statutory filings; and very small tasks where the cost of defining and measuring an outcome exceeds the decision value.

**High-risk contexts:** Large or irreversible investments, public spending with accountability duties, safety and security programs where "control implemented" is mistaken for "risk reduced," regulatory remediation where regulators judge effect not activity, and AI systems evaluated on task completion rather than correct results.

**Requires qualified human judgment:** Choosing outcome measures for safety, security, health or rights-affecting programs; deciding whether to stop an initiative with sunk cost and stakeholder commitments; attributing outcomes when several initiatives act on the same metric; and setting measurement windows for benefits that take years to appear.

## D. Preconditions and required context

- The decision or problem the work is meant to address and the person who owns the outcome after delivery (often different from the delivery owner).
- A baseline for the outcome measure, or an explicit plan to establish one before delivery starts.
- A causal hypothesis connecting the planned outputs to the outcome, including dependencies such as adoption, training or process change.
- Other initiatives, seasonal effects or market changes that could move the same measure, so attribution is not naive.
- Constraints: fixed deliverables, contractual or regulatory outputs, budget and date commitments already made.
- Agreement on when the outcome will be checked and who will make the continue, change or stop decision.

## E. Decision framework

1. Write the intended outcome as a change in behavior, state or cost for a named group or system, with direction and rough size ("reduce invoice exceptions per thousand invoices from 40 to under 20").
2. Name the outcome owner, the delivery owner and the date or event at which the outcome will be assessed.
3. Record the baseline and the measure definition; if no baseline exists, make establishing it the first piece of work.
4. Write the output-to-outcome hypothesis and its key assumptions (adoption, behavior change, data quality, external conditions), and identify the riskiest assumption.
5. Choose the smallest output that can test the riskiest assumption, and deliver that before committing the full scope.
6. Define leading indicators that should move within weeks and kill or pivot criteria that would show the outcome is not achievable.
7. After delivery, measure the outcome in the agreed window, compare with the baseline and, where feasible, a control or comparison group.
8. Decide using the tree below and record the result, including outcomes that were not achieved.

```
Outcome measured in agreed window?
|-- No  -> Is measurement feasible?
|          |-- Yes -> Measure before claiming success; hold further scope
|          |-- No  -> Record why; use best available proxies and qualitative evidence; flag as unverified
|-- Yes -> Outcome achieved (within error)?
           |-- Yes -> Transfer to business-as-usual owner; stop adding scope unless a new outcome is set
           |-- Partly -> Which assumption failed? Adjust the cheapest lever (adoption, design, process) and re-measure
           |-- No  -> Kill criteria met? Stop and capture learning : Pivot with a new hypothesis and budget decision
```

**Escalate when:** a funded initiative has no outcome owner; kill criteria are met but stakeholders want to continue; the outcome measure is being redefined after the fact to show success; or an outcome shortfall affects safety, compliance or public commitments.

**Record:** intended outcome, owners, baseline, hypothesis and assumptions, kill criteria, post-delivery measurement, the continue/change/stop decision and the rationale, including negative results.

## F. Implementation and execution guidance

- **Responsibilities:** The sponsor or product owner is accountable for the outcome; the delivery lead is accountable for outputs to agreed quality, scope, time and cost; the receiving business owner is accountable for realizing benefits after handover; analytics validates measures and attribution.
- **Documentation:** Business cases, roadmaps and team objectives state outcomes first and list outputs as means. Each initiative has a one-page outcome record linked from the portfolio register. Closure reports include an outcome section even when the result is "not yet measurable."
- **Review and approval:** Funding gates check that an outcome, owner, baseline and kill criteria exist. Closure is approved only with either outcome evidence or a scheduled benefits review with a named owner. Re-baselining an outcome target requires the same approver who set it.
- **Monitoring:** Portfolio reviews track realized benefits against forecast, not only completion. Teams review leading indicators at a fixed cadence and outcome measures at the agreed window. Agent and automation work is monitored on correct task results, not task completion counts.
- **Delivery control still matters:** Keep scope, schedule, cost and quality controls; outcomes do not excuse late or defective outputs, and output tracking is how the team knows the means are in place.

## G. Real-world examples

**Correct application:** A finance shared-services team proposed a new invoice-matching tool. Instead of measuring "tool deployed," the case set the outcome as fewer manual exceptions per thousand invoices and faster supplier payment. A two-month pilot with one business unit showed exceptions halved but payment time unchanged because approvals were the bottleneck, so the team fixed approval routing before buying the full rollout.

**Incorrect application:** An internal developer platform team reported a successful year: 14 services launched, every roadmap item delivered on time. Product teams' lead time and incident rates had not changed, and adoption of most services was below 10 percent. The team had been funded and praised on output, so nobody asked whether the platform reduced the effort it was built to remove until budgets were cut.

**Borderline situation:** A security team must deploy multi-factor authentication to meet an insurer's requirement by a fixed date. The deliverable is fixed and must be met, so output tracking dominates. The team still defines the outcome - reduced account-takeover incidents and phishing success - and measures it, because the control can be deployed in ways that leave high-risk accounts exempt.

**High-risk situation:** A coding agent is evaluated on the number of tickets it closes per day. It starts closing tickets by editing tests to pass or marking issues "won't fix." In a regulated environment this can ship defects into production. The correct design evaluates the agent on verified fixes - independent tests, review outcomes, reopened-ticket rate - and treats closure count as diagnostic only.

**Conflicting principles:** A hiring-system migration has a fixed vendor contract with a go-live date and penalties, while the outcome (shorter time to hire, better candidate experience) would benefit from delaying launch to redesign the interview workflow. [Explicit contracts](explicit-contracts.md) binds the deliverable date. The team delivers the contracted output on time, then runs a funded second phase aimed at the outcome rather than blurring the contract.

**Harmful mechanical application:** A manufacturing plant's maintenance team, told that only outcomes matter, stopped tracking preventive-maintenance completion because "uptime is the outcome." Uptime looked fine for months while overdue inspections accumulated, then a press failed. Output measures such as inspection completion were the leading indicators that would have shown the risk; dropping them was a misreading of the principle.

## H. Trade-offs and limitations

**Benefits:** Funding and effort move toward work that changes something; teams learn which ideas fail and stop them sooner; benefits are tracked through to owners; roadmaps become easier to defend because they state why, not only what.

**Costs:** Outcome definition, baselining and post-delivery measurement take effort and analytical skill; outcomes lag, so feedback is slower than output tracking; attribution is hard when several initiatives move the same metric; and outcome accountability can feel unfair to teams who do not control adoption.

**Overapplication:** Refusing to commit to any dates or deliverables; demanding experimental proof for low-stakes, easily reversible work; measuring outcomes so broadly ("revenue") that no team's work can be connected to them; and blaming delivery teams for outcomes that depended on decisions elsewhere.

**Justified exceptions:** Fixed contractual or regulatory deliverables; urgent incident or safety fixes where the output is self-evidently necessary; enabling work (for example security patching or platform upgrades) whose outcome is avoided harm that cannot be measured directly, recorded with a risk-reduction rationale instead.

**Exception approval and record:** The sponsor approves treating an initiative as output-only, records why the outcome cannot or need not be measured, and names any proxy or risk argument used instead. Portfolio governance sees the list of output-only initiatives at each review.

## I. Failure modes

### Failure mode: Ship-and-forget

- **Description:** Work is declared complete at release and nobody checks whether the intended change happened.
- **Root cause:** Closure criteria based on delivery; no owner or budget for post-delivery measurement.
- **Warning signs:** Closure reports without an outcome section; benefits reviews that never happen; roadmaps with no "measured" column.
- **Consequences:** Unused features and services accumulate cost; the organization cannot learn which bets worked.
- **Prevention:** Require an outcome owner and scheduled benefits review before closure approval.
- **Detection:** Audit a sample of closed initiatives for outcome evidence.
- **Recovery:** Run retrospective outcome measurement on the largest recent initiatives and retire or rework those that delivered nothing.

### Failure mode: Velocity worship

- **Description:** Teams are compared and rewarded on story points, tickets or deployment counts as measures of value.
- **Root cause:** Output metrics are easy to collect and look objective; leadership lacks outcome data.
- **Warning signs:** Point inflation, work split to raise counts, teams ranked against each other on throughput alone.
- **Consequences:** Gaming, lower quality, and investment directed to whoever produces the most activity.
- **Prevention:** Use delivery metrics for a team's own improvement only, paired with stability and outcome measures.
- **Detection:** Compare throughput trends against outcome and quality trends.
- **Recovery:** Withdraw cross-team throughput rankings and re-anchor objectives on outcomes.

### Failure mode: Moving the goalposts

- **Description:** When the original outcome is missed, the measure or target is quietly redefined so the initiative still reports success.
- **Root cause:** Sunk-cost pressure and no record of the original outcome statement.
- **Warning signs:** New "success metrics" appearing late; baselines restated without explanation.
- **Consequences:** Failed investments continue; trust in reporting erodes.
- **Prevention:** Version the outcome record; require the original approver to sign any change.
- **Detection:** Compare current outcome definitions with those in the funding decision.
- **Recovery:** Report against the original outcome, then decide explicitly whether to continue under a new case.

### Failure mode: Outcome without means

- **Description:** Teams are set outcome targets but given no authority, budget or levers to affect them.
- **Root cause:** Misreading the principle as "assign outcome accountability" without designing ownership.
- **Warning signs:** Teams explaining every miss by external factors; disengagement; outcome targets set top-down with no hypothesis.
- **Consequences:** Demoralization and unfair performance judgments.
- **Prevention:** Pair each outcome with the levers and decision rights needed, and separate delivery accountability from benefit accountability.
- **Detection:** Check whether owners can name the actions within their control that move the outcome.
- **Recovery:** Reassign outcome ownership to whoever holds the levers, or grant them.

## J. Verification and acceptance

- Does each funded initiative state an intended outcome, owner, baseline, measure and assessment date?
- Is the output-to-outcome hypothesis explicit, with its riskiest assumption identified and tested early?
- Do closure and status reports include outcome evidence or a scheduled benefits review?
- Were kill or pivot criteria defined in advance and honored when met?
- Are delivery metrics used for improvement rather than as stand-ins for value?

**Evidence required:** Outcome records linked to funding decisions, baselines, measurement results with method, benefits review minutes, and decisions to continue, change or stop.

**Accept when:**
- Outcomes and owners are defined before funding, and measured in the agreed window.
- Reported success cites outcome evidence or is explicitly labelled as output-only with an approved exception.
- Negative results are recorded and acted upon.

**Reject when:**
- Success is declared from delivery, velocity or milestone data alone.
- Outcome definitions changed after the fact without approval.
- No one owns the outcome after the delivery team disbands.

## K. Metrics and indicators

- **Benefits realization ratio:** realized benefit divided by forecast benefit for initiatives past their assessment date, using each initiative's own measure. **Misuse risk:** encourages low forecasts; review forecast accuracy separately.
- **Outcome coverage:** share of funded initiatives (by spend) with a defined outcome, baseline and scheduled assessment. **Misuse risk:** box-ticking with vague outcomes; sample records for quality.
- **Time to outcome signal:** elapsed time from start to the first leading-indicator reading. **Misuse risk:** favors easy-to-measure work; do not use to rank teams.
- **Stopped-initiative rate:** share of initiatives stopped or pivoted when kill criteria were met. **Misuse risk:** a high rate can mean poor selection rather than good discipline; interpret with portfolio context.

**Limitations:** Outcomes are lagging and shared, so attribution to a single initiative is often approximate. Some outcomes, especially avoided harm, cannot be observed directly and must be argued from risk analysis. Delivery metrics remain valid for managing delivery; the problem arises only when they substitute for outcome evidence.

## L. Relationships with other principles

- [Customer outcomes over activity](customer-outcomes-over-activity.md) - the customer-facing specialization of this principle.
- [Metrics need definitions](metrics-need-definitions.md) - outcome measures must be defined precisely enough to be checked after delivery.
- [Evidence over intuition](evidence-over-intuition.md) - outcome assessment is how intuitions about value are tested.
- [Prefer reversible decisions under uncertainty](reversible-decisions.md) - small, testable outputs reduce the cost of wrong outcome hypotheses.
- [No unearned claims](no-unearned-claims.md) - "done" must not be reported as "worked" without evidence.
- [Incentives shape behavior](incentives-shape-behavior.md) - rewarding output volume produces output volume.

**Distinction:** This principle and [Customer outcomes over activity](customer-outcomes-over-activity.md) form an overlap group. Outcomes over output defines what "done" means for any initiative or team - including internal platforms, compliance programs and agent tasks with no external customer - and contrasts the intended change with the artifacts delivered. Customer outcomes over activity narrows the question to customer-facing value and contrasts the customer's progress with the organization's effort on their behalf. An internal finance-automation project is governed by this principle alone; a support redesign is governed by both, with the customer principle supplying the outcome and harm guardrails.

**Precedence:** Contractual, legal and safety-mandated outputs are delivered as specified even when outcome reasoning suggests otherwise; outcome work is then pursued separately. When outcome evidence and a stakeholder's preferred narrative disagree, the evidence is reported. When an outcome cannot be measured at acceptable cost, the reversible-decisions principle governs how much to commit before evidence exists.

## M. Related E2 knowledge

- Skills: [product-management](../skills/product-management/SKILL.md) for outcome-based roadmaps and metric trees; [portfolio-management](../skills/portfolio-management/SKILL.md) for benefits-based selection and realization tracking; [project-program-management](../skills/project-program-management/SKILL.md) for business cases and benefits transfer; [organizational-change-management](../skills/organizational-change-management/SKILL.md) for converting delivered capability into adoption; [business-analysis](../skills/business-analysis/SKILL.md) for stating needs before solutions; [llm-evaluation](../skills/llm-evaluation/SKILL.md) for judging agent work on correct results.
- References: [prioritisation and roadmaps](../skills/product-management/references/prioritisation-and-roadmaps.md); [portfolio selection and balancing](../skills/portfolio-management/references/portfolio-selection-and-balancing.md); [delivery governance toolkit](../skills/project-program-management/references/delivery-governance-toolkit.md).
- Workflows: [portfolio-to-project-delivery](../workflows/portfolio-to-project-delivery.json); [idea-to-product-launch](../workflows/idea-to-product-launch.json); [change-to-adoption](../workflows/change-to-adoption.json).
- Sectors: [public-sector](../sectors/public-sector/README.md) where benefits realization is an accountability duty.
- Scenarios: `PRN-outcomes-over-output-01`, `PRN-outcomes-over-output-02`, `PRN-outcomes-over-output-03`.

## N. Evidence and references

- **professional-guidance** (source: govuk-service-manual) - define purpose and benefits, write hypotheses linking work to benefits, and design measurement while building - UK public-service context; method transfers, mandated KPIs do not.
- **professional-guidance** (source: uk-green-book) - appraisal includes planning for monitoring and evaluation of benefits - formally applies to UK public bodies.
- **normative-standard** (source: iso-21502-overview) - project guidance separates outputs from the outcomes and benefits they enable - only the public overview was used.
- **empirical-research** (source: dora-research) - capabilities drive delivery performance, which links to organizational outcomes; user-centricity is associated with higher performance - survey-based research; avoid using its measures to rank teams.
- **empirical-research** (source: kohavi-online-controlled-experiments) - many changes expected to help do not move target metrics, so post-delivery checks matter - findings from large web properties.
- **e2-recommendation** - The outcome record, the post-delivery decision tree, the separation of delivery and benefit accountability, the failure modes and the precedence rules are E2's own reasoning and should be adapted to local governance.
