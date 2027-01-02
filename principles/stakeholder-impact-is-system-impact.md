# Stakeholder impact is system impact

## A. Principle definition

**Definition:** Treat the effects of a change on everyone it touches - customers, employees, suppliers, communities, regulators, investors and downstream systems and teams - as part of the system being changed, and evaluate, mitigate and own those effects with the same rigor as the requesting team's goals.

**Requires:** Identifying affected groups beyond the sponsor; tracing direct and indirect effects, including who gains and who bears costs or harms; distinguishing legal and ethical duties from preferences; consulting where duties or material impact call for it; and assigning owners to mitigations and to monitoring after the change.

**Prohibits or discourages:** Judging a change only by the requesting team's metrics; discovering affected groups after launch; shifting cost or risk onto people without a voice in the decision; treating consultation as an announcement; and claiming a change is "neutral" without having looked at who it affects.

**Boundaries:** The principle governs how impacts are found, weighed and owned. It does not give every stakeholder a veto or equal weight; decision rights remain with the accountable owner within law and policy. Specialist duties such as employment consultation, data-protection impact assessment or environmental permitting follow their own rules, which this principle helps surface.

**Does not mean:** Trying to satisfy every preference, delaying every decision for broad consultation, or replacing a clear strategy with consensus. It means material effects and duties are known and handled before commitment, not that everyone must agree.

## B. Rationale and foundations

Organizations are systems of interdependent people, processes and relationships. A change that optimizes one team's outcome often moves cost, risk or work elsewhere: a cheaper supplier shifts quality inspection to the warehouse; an automated decision reduces support cost but increases appeals; a schedule change improves utilization while making childcare impossible for part of the workforce. Those displaced effects come back as defects, attrition, complaints, regulatory attention or reputational damage, which is why they belong in the system boundary. International guidance on responsible business conduct expects enterprises to identify and address adverse impacts on people and the environment through due diligence and meaningful engagement; risk management guidance treats stakeholder involvement as a principle of effective risk management; sustainability reporting standards define material topics by impact on the economy, environment and people.

Short-term risks of ignoring the principle include failed adoption because affected staff were not prepared, customer harm from unanticipated edge cases, supplier disruption when payment terms change without warning, and legal breaches where consultation or notification was required. Downstream systems and teams break when a data field changes meaning without notice.

Long-term risks include erosion of trust that makes every subsequent change harder, concentrated harms that surface later as litigation or regulatory action, loss of the informal knowledge held by those who were excluded, and strategies built on metrics that hide who is paying for the gains. Organizational-change research also shows that readiness depends on people valuing a change and believing they can carry it out, both of which depend on whether their situation was understood.

Mapping stakeholders early is cheaper than repairing relationships late, and it often reveals better options that the sponsor could not see alone.

## C. Scope and applicability

**Applies:** Product and policy changes, process redesign and automation, restructuring and workforce changes, pricing and terms changes, supplier and sourcing decisions, site openings and closures, data and AI system deployments, platform or API changes that affect other teams, and agent actions that affect people outside the requesting user.

**Does not apply:** Routine, low-impact changes within an already-agreed scope where affected groups and effects are known and unchanged; purely internal refactoring with no observable effect; and decisions reserved by law to a specific body, where the principle informs input but not the decision itself.

**High-risk contexts:** Changes to employment terms, roles or locations; decisions affecting vulnerable customers, patients or children; automated decisions with legal or similarly significant effects on individuals; supply-chain changes with human-rights or environmental exposure; community-facing operations such as plants, utilities or public services; and changes to regulated disclosures.

**Requires qualified human judgment:** Deciding which impacts are material; balancing competing stakeholder interests; determining legal duties to consult, notify or assess; deciding remediation where harm has occurred; and judging whether a vulnerable group needs special protection.

## D. Preconditions and required context

- A clear description of the change, its purpose, sponsor and decision owner.
- An initial list of affected groups, built by asking who uses, operates, pays for, supplies, regulates, depends on, or lives near the thing being changed.
- Applicable legal, contractual and policy duties toward each group, such as consultation, notice periods, impact assessments and accessibility obligations.
- Data on each group's size, current situation and constraints, with care to minimize personal data collected for the analysis.
- Channels for hearing from affected groups, including those without formal representation.
- Capacity and authority to adjust the change or fund mitigations, so the analysis can lead to action.

## E. Decision framework

1. State the change and its intended benefits, and name who asked for it and who decides.
2. Identify affected groups systematically using the relationship prompts in section D, including downstream systems and teams; check for groups absent from the room.
3. Trace effects for each group: direct and indirect, short and long term, intended and unintended, and who gains versus who bears costs or risks.
4. Assess materiality: severity (scale, scope, irremediability), likelihood, number of people, and whether a legal or ethical duty applies; prioritize severe and duty-bearing impacts even if few people are affected.
5. Engage proportionately: inform, consult or involve each group according to materiality and duty, and record what was heard.
6. Revise the option or design mitigations: change sequencing, provide transition support, add safeguards, compensate, or choose a different option.
7. Assign an owner, budget and timeline to each mitigation, and define indicators that show whether the impact materialized.
8. Decide with the accountable owner, explicitly accepting residual impacts and stating why.
9. Monitor after implementation, provide a channel for concerns and remediation, and report back to groups on what changed because of their input.

```text
Is a group affected by the change?
|-- Does a legal, contractual or ethical duty apply (consultation, notice, assessment, accessibility)?
|   `-- Yes -> follow the duty with specialist advice; this is a gate, not a trade-off
|-- Is the impact severe, hard to remedy, or concentrated on a vulnerable group?
|   `-- Yes -> consult or involve; design mitigation with an owner; escalate if unmitigated
|-- Is the impact moderate and broad?
|   `-- Yes -> inform early, provide support, monitor indicators
`-- Is the impact minor and expected?
    `-- Yes -> inform as part of normal communication; record in the impact map
```

**Escalate when:** a legal duty to consult, notify or assess may apply; harm is severe or irremediable; a vulnerable group is disproportionately affected; benefits and harms fall on different groups and the sponsor proposes to accept the harm; or engagement reveals strong, unresolved objection from those affected.

**Record:** the stakeholder and impact map, materiality assessment, duties identified and how they were met, engagement records, decisions on mitigations with owners, residual impacts accepted with the approver, and monitoring indicators.

## F. Implementation and execution guidance

- **Responsibilities:** The sponsor owns the impact assessment and funds mitigations; the decision owner accepts residual impacts; specialist functions (HR, legal, privacy, sustainability, procurement) advise on duties; line managers carry messages and feedback for their teams.
- **Documentation:** Maintain an impact map per change listing groups, effects, materiality, duty, engagement level, mitigation, owner and indicator; keep engagement records factual and minimize personal data.
- **Review and approval:** Include the impact map in decision papers and design reviews; require specialist sign-off where duties apply; challenge maps that list only the sponsor's own teams.
- **Monitoring:** Track indicators for each material impact after go-live, such as complaint themes, attrition in affected roles, supplier performance and downstream incident rates, and keep a channel open for concerns and remediation.
- **Communication:** Tell affected people early and directly, before media or rumor, with what changes for them and what support exists; equip managers before their teams hear.
- **Agents:** When an agent acts on behalf of a user, consider third parties affected by its actions (recipients, counterparties, other teams' systems) and require confirmation where the effect on them is material.

## G. Real-world examples

**Correct application:** A logistics company plans to consolidate three regional warehouses into one automated site. The impact map covers employees at closing sites, local hauliers, retail customers' delivery windows, the receiving town's traffic and the IT teams whose interfaces change. Consultation with staff representatives starts before the decision is final, and redeployment, transport and phased cut-over plans are owned and funded.

**Incorrect application:** A product team changes the meaning of a "status" field in an internal API to support a new feature, testing only its own client. The finance reporting pipeline downstream silently misclassifies refunds for two months, and the quarterly management accounts are restated. Nobody had listed downstream consumers as stakeholders in the change.

**Borderline situation:** An HR team wants to introduce badge-based office attendance reporting to managers. Some employees have disabilities or caring responsibilities that make attendance patterns sensitive. The team consults employee representatives and the privacy officer, aggregates reporting to team level, and documents that the data will not feed individual performance ratings, while accepting that some employees still object.

**High-risk situation:** A lender deploys a machine-learning model to set credit limits automatically. Affected groups include applicants, especially those with thin credit files, the collections team and the regulator. Material impacts include unfair outcomes and inability to explain decisions. Fairness testing, adverse-action explanations, a human appeal route and regulatory engagement are required before launch, with ongoing monitoring by segment.

**Conflicting principles:** A finance team applying unit economics before scale wants to extend supplier payment terms from 30 to 90 days to improve cash conversion. Procurement points out that small suppliers would face cash-flow strain and some may fail. The resolution keeps shorter terms for small suppliers, phases the change for others with notice, and monitors supplier health, accepting a smaller cash benefit.

**Harmful mechanical application:** A security team must rotate a compromised signing key immediately. A manager insists on running the full stakeholder consultation process for every downstream team before acting. The delay leaves attackers able to sign malicious updates for days. Urgent security action needed rapid notification of affected teams with support, not consultation on whether to act.

## H. Trade-offs and limitations

**Benefits:** Fewer surprises after launch, better adoption, earlier discovery of legal duties, more resilient supplier and community relationships, better options from wider knowledge, and decisions that remain defensible when scrutinized.

**Costs:** Time and effort for mapping and engagement; slower decisions in high-impact cases; mitigation spend; the risk of raising expectations that cannot be met; and handling personal data during analysis.

**Overapplication:** Consulting on decisions that do not materially affect anyone; giving every group equal weight regardless of impact or duty; delaying urgent safety or security actions for engagement; and producing stakeholder maps that are never used to change a decision.

**Justified exceptions:** Emergency actions to protect life, safety or security, where notification and support follow immediately; confidential decisions where early disclosure is prohibited by market-abuse or competition rules, with engagement at the earliest lawful point; and minor changes inside an agreed scope.

**Exception approval and record:** The accountable decision owner approves reduced or deferred engagement, with legal or specialist advice where duties apply, recording the reason, the affected groups, the planned later engagement and any interim safeguards.

## I. Failure modes

### Failure mode: Sponsor-only boundary

- **Description:** The change is designed and evaluated entirely from the requesting team's perspective, and other affected groups appear only when problems surface.
- **Root cause:** Incentives reward the sponsor's metrics; analysis time is cut; nobody is asked to look outside the team.
- **Warning signs:** Stakeholder lists that contain only internal teams; business cases with benefits but no displaced costs; downstream teams learning about changes from incidents.
- **Consequences:** Adoption failure, costs moved to other budgets, broken downstream processes, complaints and possible legal breaches.
- **Prevention:** Use systematic prompts to identify groups, require an impact map in decision papers, and invite a reviewer from outside the sponsoring team.
- **Detection:** Post-implementation reviews that ask which affected groups were missed; incident and complaint analysis traced back to recent changes.
- **Recovery:** Engage the missed groups, fund mitigations, adjust the change where needed and update the method to catch similar groups.

### Failure mode: Consultation theater

- **Description:** Engagement is held after the decision is fixed and nothing heard can change it.
- **Root cause:** Consultation treated as a compliance step or a communication exercise rather than an input to design.
- **Warning signs:** Sessions scheduled after contracts are signed; feedback logs with no responses; identical messaging before and after engagement.
- **Consequences:** Loss of trust, formal disputes where consultation is legally required, and missed improvements.
- **Prevention:** Engage while options remain open; record what was heard and how it changed the decision, or why it did not.
- **Detection:** Compare engagement dates with decision dates; review whether any feedback led to a change.
- **Recovery:** Reopen genuinely negotiable elements, report back transparently, and seek legal advice where duties may have been breached.

### Failure mode: Averaged-away harm

- **Description:** Aggregate benefits look positive, hiding severe harm concentrated on a small or vulnerable group.
- **Root cause:** Impacts assessed by totals or averages rather than by severity and distribution.
- **Warning signs:** Business cases with only net figures; no segment analysis; groups with low voice absent from consultation.
- **Consequences:** Serious harm to individuals, discrimination claims, regulatory action and reputational damage disproportionate to the aggregate gain.
- **Prevention:** Assess severity and distribution per group, weight irremediable harm heavily, and seek out under-represented groups.
- **Detection:** Monitor outcomes by segment after implementation; review complaints and appeals for concentration.
- **Recovery:** Pause or modify the change for the affected group, provide remediation, and revise the assessment method.

### Failure mode: Endless engagement

- **Description:** Fear of affecting anyone leads to repeated consultation and no decision.
- **Root cause:** Unclear decision rights; confusion between hearing stakeholders and needing their agreement.
- **Warning signs:** Consultation rounds without closure criteria; decisions escalated repeatedly; the status quo harming people while the change waits.
- **Consequences:** Delay costs, frustration among those who wanted the change, and continued harm from the current state.
- **Prevention:** State the decision owner and the engagement scope at the outset, with a timeline and criteria for concluding.
- **Detection:** Track open decisions against engagement timelines.
- **Recovery:** Summarize what was heard, decide, explain the reasoning to affected groups and support those who bear residual impacts.

## J. Verification and acceptance

- Have affected groups been identified systematically, including downstream systems, suppliers and people without formal representation?
- Are direct and indirect effects, and the distribution of benefits and harms, recorded for each material group?
- Have legal, contractual and ethical duties been identified with specialist input and met?
- Did engagement happen while the decision could still change, and is it recorded how input was used?
- Does every material impact have a mitigation or an explicit acceptance by the decision owner, plus an owner and indicator?
- Is there a channel for concerns and remediation after implementation?

**Evidence required:** Impact map; materiality assessment; duty register entries with specialist sign-off; engagement records with dates and outcomes; mitigation plan with owners and budget; decision record with accepted residual impacts; post-implementation indicator results.

**Accept when:**
- Material impacts and duties are identified, owned and either mitigated or explicitly accepted.
- Engagement was proportionate and timely, and its influence is documented.
- Monitoring indicators are in place for material impacts.

**Reject when:**
- A required consultation, notification or assessment has not been done.
- Severe or concentrated harm is unaddressed or hidden in aggregates.
- The map lists only the sponsor's own teams for a change with external effects.
- Engagement records show the decision was fixed before consultation began without justification.

## K. Metrics and indicators

- **Unanticipated-impact rate:** share of post-implementation issues traced to affected groups that were not in the impact map, from post-implementation reviews. **Misuse risk:** teams may inflate maps with irrelevant groups to avoid misses; review map quality, not length.
- **Engagement influence ratio:** share of engagement exercises where input produced a documented change or a documented reason for no change. **Misuse risk:** trivial changes can be made to show influence; assess substance.
- **Segment outcome gaps:** difference in outcomes (approval rates, complaint rates, attrition, service levels) between affected segments after a change. **Misuse risk:** segment data can involve sensitive personal data; aggregate and minimize, and do not treat a gap as proof of cause.

**Limitations:** Many stakeholder effects, such as trust, community relationships and morale, are slow, diffuse and hard to attribute to one change. Use these metrics with qualitative evidence from engagement and complaints, and do not treat an absence of measured harm as proof of no harm.

## L. Relationships with other principles

- [Customer outcomes over activity](customer-outcomes-over-activity.md) focuses on customers; this principle widens the lens to all affected groups.
- [Human oversight for high-impact decisions](human-oversight-for-high-impact.md) governs approval where effects on people are significant.
- [Incentives shape behavior](incentives-shape-behavior.md) explains why sponsors under-count displaced impacts.
- [Privacy by minimization](privacy-by-minimization.md) constrains how much personal data impact analysis may collect.
- [Strategy requires tradeoffs](strategy-requires-tradeoffs.md) accepts that some groups will be disadvantaged by a choice and requires that to be explicit.
- [Prefer reversible decisions under uncertainty](reversible-decisions.md) must account for the harm that reversing a change can cause to those who adapted.
- [Unit economics before scale](unit-economics-before-scale.md) can conflict when financial optimization shifts cost onto suppliers or staff.
- [Security at trust boundaries](security-at-trust-boundaries.md) can require immediate action before affected teams are consulted.

**Distinction:** Customer-outcomes-over-activity measures value delivered to customers; this principle covers every group a change affects, including those who receive no value from it; human-oversight-for-high-impact decides who must approve, whereas this principle decides what effects that approver must see.

**Precedence:** Legal duties to consult, notify, assess or protect are gates that override business preferences. Life, safety and urgent security actions take precedence over engagement timelines, with notification and support following immediately. Among non-mandatory impacts, severity and irremediability outrank breadth, and the accountable owner decides after seeing the full impact map.

## M. Related E2 knowledge

- Skills: [organizational-change-management](../skills/organizational-change-management/SKILL.md), [business-analysis](../skills/business-analysis/SKILL.md), [sustainability-esg](../skills/sustainability-esg/SKILL.md), [governance-risk-compliance](../skills/governance-risk-compliance/SKILL.md), [corporate-communications](../skills/corporate-communications/SKILL.md).
- Skill references: [change impact and adoption toolkit](../skills/organizational-change-management/references/change-impact-and-adoption-toolkit.md), [analysis techniques](../skills/business-analysis/references/analysis-techniques.md), [materiality assessment](../skills/sustainability-esg/references/materiality-assessment.md), [crisis communications playbook](../skills/corporate-communications/references/crisis-communications-playbook.md).
- Workflows: [change-to-adoption](../workflows/change-to-adoption.json), [strategy-to-execution](../workflows/strategy-to-execution.json), [supplier-to-performance](../workflows/supplier-to-performance.json).
- Sectors and jurisdictions: [public sector](../sectors/public-sector/README.md), [European Union](../jurisdiction/european-union.json).
- Scenarios: `PRN-stakeholder-impact-is-system-impact-01`, `PRN-stakeholder-impact-is-system-impact-02`, `PRN-stakeholder-impact-is-system-impact-03`.

## N. Evidence and references

- **professional-guidance** (source: oecd-rbc) - Government-backed guidelines expect risk-based due diligence on adverse impacts to people and the environment, meaningful stakeholder engagement and remediation, supporting sections E and F - recommendations to enterprises; binding duties arise separately under national law.
- **normative-standard** (source: gri-standards) - Reporting standards define material topics by significance of impacts on the economy, environment and people, informed by stakeholder interests, supporting the materiality step - reporting standards, not a decision method; assurance is separate.
- **normative-standard** (source: iso-31000) - Risk management guidance treats appropriate and timely stakeholder involvement, and communication and consultation, as part of effective risk management - guideline, not certifiable; tailor to context.
- **normative-standard** (source: iso-37000-governance) - Governance guidance includes stakeholder engagement among the principles for governing bodies, supporting board-level visibility of impacts - only public overview material was used; company law prevails.
- **empirical-research** (source: weiner-2009-readiness) - Readiness theory links successful change to members' commitment and change efficacy, supporting early identification of how a change affects each group - theory developed in health-care implementation; measures need local validation.
- **e2-recommendation** - The systematic group-identification prompts, the materiality decision tree, the failure modes, the metrics and the precedence rules are E2's own synthesis and do not constitute legal advice on consultation duties.
