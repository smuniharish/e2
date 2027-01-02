# Prefer reversible decisions under uncertainty

## A. Principle definition

**Definition:** When outcomes are uncertain, prefer options, sequencing and change sizes that can be detected as wrong and undone at acceptable cost, and reserve slow, deliberate analysis for the commitments that genuinely cannot be reversed.

**Requires:** Classifying each consequential decision by reversibility and stakes; splitting large commitments into a reversible part that can proceed now and an irreversible part that waits for evidence; defining in advance the signals that would trigger reversal; and keeping the reversal path (rollback, exit clause, pilot end, deprecation route) real and tested.

**Prohibits or discourages:** Big-bang launches when staged exposure is possible; one-way commitments made under time pressure without evidence; treating every decision as irreversible and therefore never deciding; and claiming a decision is reversible when the reversal path has never been checked or would harm someone.

**Boundaries:** The principle governs how to choose and sequence under uncertainty. It does not decide which goals to pursue, and it does not override legal, safety or contractual commitments that are deliberately binding. Some valuable choices are inherently one-way; the principle asks that those be recognized and treated with appropriate care, not avoided.

**Does not mean:** Avoiding commitment, running endless pilots, refusing to make public promises, or assuming that anything technically revertible is harmless to revert. Reversing a decision can itself hurt customers, employees or partners who adapted to it.

## B. Rationale and foundations

Decisions are made with incomplete information. When the cost of being wrong is bounded because the choice can be undone quickly, the best strategy is usually to decide fast, observe and adjust; when the cost of being wrong is unbounded or permanent, buying more information first is worth its delay. Engineering decision practice calls these two-way and one-way doors. Cloud architecture guidance recommends frequent, small, reversible changes because they limit blast radius and allow quick reversal; controlled-experiment research shows that many ideas expected to help do not, which argues for testing before full commitment. Decision-record practice adds that recording context and revisit triggers makes reversal a planned act rather than an embarrassing climb-down.

The short-term risks of ignoring the principle are concrete. A database migration that drops a column before all readers have moved cannot be rolled back when the new release fails. A public API field shipped without a stability label becomes a commitment that customers build on within days. A full-company rollout of a new expense process exposes every employee to its defects at once. An agent granted permission to send customer emails cannot recall messages after a prompt error.

Long-term risks are subtler. Organizations that make irreversible choices casually accumulate lock-in to vendors, data formats and contracts that constrain every later decision. Organizations that treat everything as irreversible become slow, push decisions upward, and lose the learning that small experiments would have provided. Both patterns waste money: the first through costly exits, the second through missed windows. Reversal paths that are never exercised decay, so the organization believes it has options it no longer has.

Explicit reversibility classification also improves accountability: it makes clear which decisions need senior approval and which teams may simply take.

## C. Scope and applicability

**Applies:** Architecture and technology choices, releases and migrations, API and data-format changes, vendor and contract selection, pricing and packaging changes, organizational and process changes, market entry, hiring plans, and the actions AI agents take on behalf of users.

**Does not apply:** Decisions where uncertainty is low and the answer is known; legally required actions with fixed deadlines; safety measures that must be applied immediately; and commitments whose value comes precisely from being binding, such as a guarantee to customers or a regulatory undertaking.

**High-risk contexts:** Deletion or transformation of production data; financial transactions and public disclosures; employment decisions affecting individuals; commitments to regulators; cryptographic key or identity changes; supplier exits that would interrupt supply; and agent actions that send, publish, pay or delete.

**Requires qualified human judgment:** Classifying a decision as one-way where loss of trust, legal exposure or harm to people is involved; deciding whether reverting would harm those who have adapted; accepting irreversible risk; and determining whether contractual exit terms are actually enforceable.

## D. Preconditions and required context

- A clear statement of the decision, its owner, deadline and the cost of delaying it.
- Knowledge of what each option commits to: data formats, contracts, public promises, people's roles, sunk spend and dependencies created.
- The actual reversal mechanism for each option, and evidence about whether it works (tested rollback, exit clause reviewed by counsel, pilot end criteria).
- Who would be affected by both the decision and its reversal, and how they would adapt in between.
- The signals that would show the decision is wrong, and whether they can be observed in time to act.
- Authority boundaries: which reversible decisions the team may take alone and which require escalation.

## E. Decision framework

1. Frame the decision and identify the uncertainty that matters: which unknown fact would change the choice?
2. Classify reversibility for each option: cost, time and harm to undo, including effects on customers, staff and partners who adapt to it.
3. Classify stakes: maximum plausible loss if the option is wrong and not reversed in time.
4. Split the decision: separate the parts that can proceed reversibly now from the parts that lock in, and sequence the irreversible parts after evidence arrives.
5. Shrink the first step: choose the smallest exposure (one team, one region, one percent of traffic, one supplier lot) that will produce the evidence needed.
6. Define triggers in advance: the measured outcomes, thresholds and dates that will mean continue, adjust or reverse, and who decides.
7. Verify the reversal path before relying on it: execute the rollback, read the exit clause, confirm data can be restored or migrated back.
8. Execute, observe against the triggers, and act on them without renegotiating the thresholds after seeing the results.
9. Record the decision, its reversibility class, triggers and the final outcome; supersede rather than rewrite when reversing.

| Reversibility | Stakes | Approach |
|---|---|---|
| Two-way, cheap and quick | Low | Decide at team level, monitor, reverse if triggers fire |
| Two-way, but slow or costly to reverse | Medium | Staged rollout or pilot with predefined triggers; owner approval |
| One-way or harmful to reverse | Low | Decide deliberately with a short record; no elaborate analysis needed |
| One-way or harmful to reverse | High | Gather evidence, pre-mortem, independent review, explicit risk acceptance by the accountable owner, and split off any reversible part to start now |

**Escalate when:** an option is one-way and high-stakes; the reversal path is untested or would harm people who adapted; triggers fire but the owner proposes to continue; contractual or legal lock-in is involved; or an agent would take an action that cannot be recalled.

**Record:** the decision, options considered, reversibility and stakes classification, the split between reversible and irreversible parts, triggers and thresholds, reversal-path evidence, the approver and the eventual outcome.

## F. Implementation and execution guidance

- **Responsibilities:** The decision owner classifies reversibility and approves triggers; implementers build and test the reversal path; a reviewer independent of the proposal challenges one-way classifications; affected-group representatives advise on the harm of reversal.
- **Documentation:** Use a short decision record with reversibility class, triggers and revisit date; link it from the code, contract or plan it governs, and keep superseded records.
- **Review and approval:** Require higher approval only for one-way, high-stakes decisions so that reversible decisions stay fast; check during review that "we can always roll back" is backed by evidence.
- **Monitoring:** Instrument the trigger metrics before exposure begins, compare against a control or baseline, and schedule a check at each trigger date even if nothing seems wrong.
- **Technique selection:** In software use feature flags, expand-contract migrations, versioned interfaces, canaries and dark launches; in business use pilots, options in contracts, phased commitments, break clauses and trial periods.
- **Agents:** Configure agents to draft rather than send, stage rather than apply, and request confirmation for irreversible tool calls, with an audit trail of what was proposed and approved.

## G. Real-world examples

**Correct application:** A platform team must rename a widely used database column. They add the new column, dual-write, backfill, switch reads behind a flag service by service, and only remove the old column after a month without reads. Each step can be undone independently, and the one irreversible step happens last, once usage telemetry proves it is safe.

**Incorrect application:** A retailer signs a five-year exclusive contract with a new logistics provider after a single positive sales demonstration, with no pilot and no exit clause for service failure. Delivery performance falls in the first peak season, but switching would trigger large penalties, so the company absorbs customer complaints and refunds for years.

**Borderline situation:** A product team wants to change subscription pricing for new customers only. Price changes are technically reversible, but customers who see a price rise then fall may lose trust, and some markets restrict reference pricing. The team runs a time-boxed test on a small segment with legal review of the communications and agrees in advance that existing customers are unaffected either way.

**High-risk situation:** A hospital considers replacing its patient-records system. The decision is effectively one-way for years and affects clinical safety. Appropriate handling separates reversible steps (pilots in one non-acute department, data-migration rehearsals, contract break points tied to acceptance tests) from the irreversible cut-over, which requires clinical safety sign-off and a rehearsed fallback to read-only legacy access.

**Conflicting principles:** An agent-engineering team wants to let a support agent issue refunds automatically, arguing refunds are reversible. The finance owner notes that clawing back a refund harms customers and that fraud losses are not reversible. They resolve it by allowing automatic refunds under a small threshold with daily review, and requiring human approval above it.

**Harmful mechanical application:** An HR team pilots a new performance-rating scale with one department, then reverses it after a quarter because the pilot's survey scores dipped slightly. Employees had already been rated, and some had bonuses calculated, under the new scale. The "reversal" created a second disruption, inconsistent records and grievances that a decision to adjust rather than revert would have avoided.

## H. Trade-offs and limitations

**Benefits:** Faster decisions where stakes allow, smaller blast radius when wrong, learning from real evidence instead of forecasts, reduced lock-in, and clearer approval routing.

**Costs:** Staged rollouts and dual paths take longer and cost more to run; feature flags and compatibility layers add complexity and debt; contractual options cost money; pilots delay full benefits; and reversal paths need maintenance and testing.

**Overapplication:** Endless pilots that never conclude; compatibility layers kept long after anyone needs them; refusing credible commitments to customers or partners, who then choose competitors that will commit; and reverting changes that people have already adapted to, where adjusting forward would cause less harm.

**Justified exceptions:** Safety or security fixes that must be applied fully and immediately; legal obligations with fixed scope and date; markets or partners that only accept firm commitments; and cases where a staged approach would itself be unfair, such as applying different employment terms to comparable staff without justification.

**Exception approval and record:** The accountable decision owner approves proceeding with an irreversible option without staging, recording why staging was impractical or harmful, the evidence relied on, the residual risk, and the reviewer who challenged the classification. High-stakes cases also need the relevant risk, legal or domain owner.

## I. Failure modes

### Failure mode: Phantom reversibility

- **Description:** A decision is approved as reversible, but when reversal is needed the path does not work or causes unacceptable harm.
- **Root cause:** Reversibility was asserted from intent ("we'll roll back") rather than verified; data, contracts or people's adaptations made the change sticky.
- **Warning signs:** Rollback never rehearsed; migrations that destroy old data; exit clauses not reviewed; users or staff who already changed workflows; no owner for the reversal path.
- **Consequences:** The organization is locked into a failing choice, or reverses at great cost and harm, and loses trust in future "reversible" proposals.
- **Prevention:** Test the reversal path before exposure, keep old data and paths until triggers are past, and assess the human cost of reverting.
- **Detection:** In decision review, ask for evidence of the reversal path; audit flags, migrations and contracts for removed fallbacks.
- **Recovery:** Stop further exposure, design a forward fix or compensating migration, communicate honestly with affected groups, and correct the classification in the decision record.

### Failure mode: Irreversible by accretion

- **Description:** A series of small, individually reversible steps gradually creates a commitment nobody consciously made.
- **Root cause:** Each step was judged in isolation; the cumulative dependency on a vendor, format or practice was never reviewed.
- **Warning signs:** Growing use of proprietary features; more and more consumers of an "experimental" API; pilots that become production without a decision; rising cost of leaving.
- **Consequences:** Lock-in, weakened negotiating position, migration costs that dwarf the original choice, and surprises during vendor price changes or end-of-life notices.
- **Prevention:** Set accretion triggers (number of consumers, share of spend, data volume) that force an explicit one-way review; label experimental interfaces and enforce their limits.
- **Detection:** Periodically measure dependency and exit cost for strategic vendors and interfaces.
- **Recovery:** Make the implicit commitment explicit, decide deliberately whether to accept it, and if not, plan an incremental exit.

### Failure mode: Reversibility as procrastination

- **Description:** Decisions are perpetually deferred or piloted because "we might be wrong", even when evidence is sufficient and delay is costly.
- **Root cause:** Fear of accountability, unclear decision rights, or confusion between reducing uncertainty and avoiding commitment.
- **Warning signs:** Pilots with no end criteria; repeated requests for more data that would not change the choice; competing teams waiting on the decision.
- **Consequences:** Missed market windows, duplicate work, staff frustration and costs of running parallel paths indefinitely.
- **Prevention:** Set decision dates and end criteria when a pilot starts; ask what evidence would change the choice and stop collecting once it is in.
- **Detection:** Track age of open decisions and pilots against their planned end dates.
- **Recovery:** Escalate to the decision owner with the evidence available, decide, and record what was uncertain.

### Failure mode: Moving the goalposts

- **Description:** Triggers are defined, they fire, and the team reinterprets or changes thresholds to justify continuing.
- **Root cause:** Sunk-cost bias, incentives tied to launch, or triggers set without commitment from the decision owner.
- **Warning signs:** Thresholds edited after results arrive; explanations that dismiss trigger metrics as noisy only when unfavorable.
- **Consequences:** Reversible decisions become irreversible through delay; harm continues; the trigger process loses credibility.
- **Prevention:** Record triggers with the owner's approval before exposure, and require a documented decision when overriding them.
- **Detection:** Compare trigger values in the original decision record with those in later reviews.
- **Recovery:** Apply the original triggers, reassess with an independent reviewer, and record any justified override explicitly.

## J. Verification and acceptance

- Has each consequential option been classified for reversibility and stakes, including the human and contractual cost of reversal?
- Has the decision been split so that the irreversible parts come after the evidence that justifies them?
- Is the reversal path real: tested, documented and owned?
- Were triggers and thresholds defined and approved before exposure, and are they being measured?
- For one-way, high-stakes choices, was there a pre-mortem, an independent challenge and explicit risk acceptance?

**Evidence required:** Decision record with classification, split, triggers and approver; rollback or exit-path test evidence; monitoring of trigger metrics; pre-mortem notes for one-way decisions; and the outcome record after triggers were evaluated.

**Accept when:**
- Reversibility claims are backed by an executed or reviewed reversal path.
- Irreversible steps are sequenced last or explicitly accepted by the accountable owner.
- Triggers are measurable and were fixed in advance.

**Reject when:**
- A change destroys the ability to revert before evidence is in, without approval.
- "We can roll back" is asserted with no tested mechanism.
- Thresholds were changed after results were seen, without a recorded decision.
- An agent or automation can take unrecallable external actions without confirmation.

## K. Metrics and indicators

- **Rollback success rate and time:** share of attempted rollbacks or flag reversals that restore the prior state within the target time, from deployment records. **Misuse risk:** teams may avoid rolling back to protect the metric; pair it with change fail rate.
- **Staged exposure coverage:** share of significant changes released through a staged mechanism (flag, canary, pilot) rather than all at once, from release records. **Misuse risk:** staging without triggers or monitoring inflates the number without reducing risk.
- **Decision trigger adherence:** share of decisions whose fired triggers led to the recorded action, from decision records. **Misuse risk:** encourages loose triggers that never fire; review threshold quality.

**Limitations:** Reversibility is partly a property of people's reactions, contracts and markets, which metrics capture poorly. Use these measures as indicators of discipline, not as proof that a given decision was wise; a good process can still meet a bad outcome.

## L. Relationships with other principles

- [Context before change](context-before-change.md) supplies the understanding needed to know what a change commits to.
- [Evidence over intuition](evidence-over-intuition.md) shapes the triggers and the evidence that justify irreversible steps.
- [Failures are normal](failures-are-normal.md) assumes some changes will fail, which this principle answers with staged exposure and rollback.
- [Operability is part of design](operability-is-part-of-design.md) provides the deployment and monitoring mechanics that make technical reversal practical.
- [Strategy requires tradeoffs](strategy-requires-tradeoffs.md) recognizes that some strategic commitments are valuable precisely because they are hard to reverse.
- [Human oversight for high-impact decisions](human-oversight-for-high-impact.md) governs who must approve one-way, high-stakes choices.
- [Stakeholder impact is system impact](stakeholder-impact-is-system-impact.md) highlights the harm that reversal itself can cause to affected groups.

**Distinction:** Context-before-change ensures the current system is understood; this principle sequences and sizes the change given what remains uncertain; failures-are-normal handles the system's behavior when something breaks regardless of the decision that caused it.

**Precedence:** Legal, safety and security obligations take precedence over keeping options open. A deliberate commitment approved by the accountable owner overrides the general preference for reversibility. When reversal would cause more harm to affected people than adjusting forward, prefer the forward adjustment and record why.

## M. Related E2 knowledge

- Skills: [engineering-decisions](../skills/engineering-decisions/SKILL.md), [release-engineering](../skills/release-engineering/SKILL.md), [database-engineering](../skills/database-engineering/SKILL.md), [api-engineering](../skills/api-engineering/SKILL.md), [business-strategy](../skills/business-strategy/SKILL.md).
- Skill references: [decision tools](../skills/engineering-decisions/references/decision-tools.md), [progressive delivery and rollback](../skills/release-engineering/references/progressive-delivery-and-rollback.md), [migrations, recovery and scaling](../skills/database-engineering/references/migrations-recovery-scaling.md), [versioning and compatibility](../skills/api-engineering/references/versioning-and-compatibility.md), [option appraisal worked example](../skills/business-strategy/references/option-appraisal-worked-example.md).
- Workflows: [requirement-to-verified-delivery](../workflows/requirement-to-verified-delivery.json), [strategy-to-execution](../workflows/strategy-to-execution.json).
- Scenarios: `PRN-reversible-decisions-01`, `PRN-reversible-decisions-02`, `PRN-reversible-decisions-03`.

## N. Evidence and references

- **professional-guidance** (source: aws-well-architected) - The operational excellence design principle of frequent, small, reversible changes supports staged change to limit blast radius and allow quick reversal - provider framework focused on cloud workloads.
- **professional-guidance** (source: nygard-adr) - Lightweight architecture decision records with context, status and consequences, superseded rather than rewritten, support the decision record and revisit triggers described here - practitioner blog post; field sets vary by organization.
- **professional-guidance** (source: klein-premortem) - The pre-mortem method supports challenging one-way, high-stakes decisions before commitment - only the public summary of a paywalled article was used.
- **empirical-research** (source: kohavi-online-controlled-experiments) - Evidence from large-scale web experiments supports testing ideas on limited exposure with predefined metrics before full rollout - applies best to high-traffic digital products; small populations limit statistical power.
- **normative-standard** (source: semver) - Semantic versioning makes interface commitments and breaking changes explicit, which supports treating public API changes as one-way for consumers - only meaningful where producers actually follow the specification.
- **professional-guidance** (source: uk-green-book) - Structured option appraisal including business-as-usual and do-minimum comparators supports generating less-committal options before choosing - UK public-sector guidance; method transfers, parameters do not.
- **e2-recommendation** - The reversibility-by-stakes table, the split-and-sequence procedure, the treatment of reversal harm to people, the failure modes and the precedence rules are E2's own synthesis.
