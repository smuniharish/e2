# Accountability at handoffs

## A. Principle definition

**Definition:** Whenever work, a decision or a responsibility passes from one owner to another - between people, shifts, teams, organizations, systems or AI agents - the transfer must name the sender and receiver, carry the information the receiver needs to act, state the condition for acceptance, and define how unresolved issues escalate. Ownership is never ambiguous: until the receiver explicitly accepts, the sender still owns the item.

**Requires:** A single accountable owner for every item at every moment; an explicit acceptance step by the receiver; a handoff record containing current state, open risks, pending deadlines and evidence location; a defined route and timeframe for items the receiver rejects or cannot handle; and periodic tracing of real items across the boundary.

**Prohibits or discourages:** "Throwing work over the wall"; assigning work to a team or queue without an individual or role accountable for it; treating a sent message as a completed handoff; dropping context such as customer commitments or known risks at transfer; and using handoffs to shift blame rather than responsibility.

**Boundaries:** This principle is about ownership and acceptance as work moves. The technical or commercial content of what each side must provide at an interface - schemas, error semantics, compatibility - is the subject of a sibling principle on explicit contracts. A handoff may rely on such a contract for its content, but the contract alone does not establish who owns the item in transit.

**Does not mean:** Every transfer requires a formal service level agreement, a ticket or a meeting. Low-risk, low-volume handoffs within a team can use a brief verbal or chat acknowledgment. Formality scales with consequence, volume and organizational distance.

## B. Rationale and foundations

Handoffs are where work most often loses its owner. The sender believes the item is now someone else's; the receiver has not yet noticed it, or noticed it without the context to act. Deadlines that were known to one party are invisible to the next. Commitments made to a customer, conditions attached to an approval, or a risk flagged during analysis vanish because they lived in one person's head or in a channel the receiver never reads.

Google's SRE guidance on incident management makes the mechanism concrete: the outgoing incident commander should state the transfer explicitly and not leave until the new commander has firmly acknowledged it, and the change should be announced so everyone knows who is leading (source: google-sre-book). Internal control frameworks require organizations to establish structures, reporting lines, authorities and responsibilities and to hold individuals accountable for their control duties (source: coso-internal-control). The Three Lines Model emphasizes clear roles and accountability across management, risk functions and assurance (source: iia-three-lines). Service management standards treat handoffs between practices - incident to problem, request to change, supplier to service owner - as interfaces that need defined responsibilities (source: iso-20000-1-overview). Service blueprinting shows how customer-facing and support processes connect through internal handoffs, and why failures there surface as customer experience problems (source: bitner-service-blueprinting).

Short-term risks of ignoring the principle: lost tickets and orders, missed regulatory or contractual deadlines, duplicated work by two teams who both think they own it, incidents prolonged because nobody knows who is in command, and access left active after an employee leaves because HR assumed IT would act. Long-term risks: chronic rework at boundaries, finger-pointing cultures that discourage reporting problems, customer churn driven by "nobody owns my issue" experiences, and audit findings for unowned controls. In multi-agent systems, unaccepted handoffs produce outputs that no agent or human verifies before they are used.

## C. Scope and applicability

**Applies:** Shift changes and on-call rotations; incident command transfers; escalations between support tiers and specialist teams; sales-to-delivery and delivery-to-support transitions; joiner, mover and leaver processes across HR, IT and payroll; procurement-to-payables; transfers between organizations such as suppliers and outsourcers; and delegation between a lead agent and subagents or between agents and humans.

**Does not apply:** Work that remains with the same owner throughout; purely informational broadcasts where no action is expected from recipients; and automated system-to-system calls where no responsibility transfers and the calling system retains ownership of the outcome (those are governed by the interface contract).

**High-risk contexts:** Clinical and safety-critical shift handovers; incident command during major outages; security incident escalation; financial close and payment release; terminations and access revocation; regulatory notifications with deadlines; customer escalations involving legal or contractual exposure; and agent workflows that can take external actions.

**Requires qualified human judgment:** Accepting responsibility for regulated duties; transferring authority to approve payments, access or clinical actions; deciding who owns an item when organizational responsibilities are disputed; and handoffs to external parties where contractual liability depends on when ownership passes.

## D. Preconditions and required context

- A map of where the item crosses owners, from a real trace rather than an org chart, including informal transfers such as email and chat.
- Defined roles on both sides with authority to accept, reject or escalate, and named deputies for absence.
- An agreed minimum handoff content for the item type: identifier, current state, actions taken, open risks, deadlines and commitments, evidence location and next expected action.
- An acceptance condition the receiver can check, and a timeframe within which acceptance or rejection must happen.
- An escalation path for unaccepted, rejected or stalled items, with an owner who has authority to resolve disputes.
- A system of record where ownership and transfer history are visible to both sides and to anyone auditing.

## E. Decision framework

1. Identify every point where accountability for the item changes, by tracing real items end to end.
2. For each point, classify risk using consequence of a dropped item, volume and organizational distance (same team, cross-team, cross-organization).
3. Define the handoff content: what the receiver needs to act without re-contacting the sender for routine cases.
4. Define acceptance: who accepts, what they check, how acceptance is recorded, and the deadline for accepting or rejecting.
5. State the default owner while acceptance is pending - normally the sender - so there is no gap.
6. Define escalation for rejection, silence past the deadline, or disputed ownership, including who arbitrates.
7. Choose the formality level from the table below and implement it in the tools people already use.
8. Trace a sample of real items periodically to verify that ownership, context, deadlines and risks survive the transfer, and adjust.

| Risk at the handoff | Minimum mechanism |
| --- | --- |
| Low consequence, same team, low volume | Verbal or chat acknowledgment; owner field updated |
| Moderate consequence or cross-team | Structured handoff note with required fields; explicit accept or reject in the system of record; ageing alert |
| High consequence, cross-organization, regulated or safety-related | Read-back or checklist acknowledgment; named deputy; escalation timer; audit trail; periodic trace review |

**Escalate when:** a receiver rejects or fails to accept within the agreed time; two parties both deny ownership; the handoff content is missing information that affects a deadline, safety, security or legal obligation; or the receiver lacks the authority the item requires.

**Record:** sender, receiver, timestamp of transfer and of acceptance, the handoff content or link to it, open risks and deadlines, any rejection reason, escalations raised and their resolution.

## F. Implementation and execution guidance

- **Responsibilities:** The sender owns the item until acceptance and owns the completeness of the handoff content. The receiver owns timely acceptance or rejection and, after acceptance, the outcome. The process owner for the end-to-end flow owns the handoff design, escalation path and periodic tracing. In multi-agent work, the lead remains accountable for integrated results; delegating a task never delegates that accountability.
- **Documentation:** Encode handoff fields in the system of record (ticket, case, workflow record) rather than in free-text messages. For cross-process handoffs, E2's `workflows/process-interfaces.json` lists the minimum transfer fields - source record, decision or status, owner, effective time, evidence location, exceptions and receiving acknowledgment - which can be adopted directly.
- **Review and approval:** Review handoff designs with both sending and receiving teams; a design one side imposes on the other tends to be ignored. Where authority transfers (approvals, incident command, clinical responsibility), the transfer itself should be approved or acknowledged by someone with authority to make it.
- **Monitoring:** Track items awaiting acceptance and their age, rejection and bounce-back rates, reassignment counts per item, and items whose owner field is a group rather than a person or role. Review a sample of transferred items for lost context each period.
- **Agents and automation:** When an agent hands work to a human or another agent, require a structured handoff report (what was done, evidence, assumptions, unresolved issues) and an explicit acceptance step before the output is used; an unread agent report is not a completed handoff.

## G. Real-world examples

**Correct application:** At the end of a twelve-hour outage, the incident commander in London briefs the incoming commander in Singapore on a call, covering current hypotheses, open actions and the next customer update time. She says "you now have command," waits for confirmation, posts the change in the incident channel and updates the incident record. Responders know immediately whom to report to.

**Incorrect application:** A sales team closes a deal promising custom data migration by a fixed date and marks the opportunity "won". Implementation learns of the promise three weeks later from the customer's angry email, because the handoff consisted of a CRM status change with no required fields for commitments. The deadline is missed and the customer invokes a penalty clause.

**Borderline situation:** Two developers in the same team pass a bug fix between them during a sprint. A comment on the ticket and a reassignment are enough; a formal checklist would be overhead. But if the bug affects customer billing and the original developer is going on leave, the handoff should add the reproduction steps, the hypotheses already ruled out and the customer deadline.

**High-risk situation:** An employee is dismissed for misconduct. HR records the termination, but the identity team learns of it only through a weekly batch report, leaving privileged access active for five days. The handoff from HR to identity must be event-driven, carry the effective time, require explicit confirmation of revocation, and escalate if confirmation does not arrive within hours.

**Conflicting principles:** A small startup worries that formal handoff records between three people will slow it down, invoking minimum sufficient complexity. The resolution is proportional: keep chat acknowledgment for routine work, but adopt explicit acceptance and a deadline field for customer commitments and payment approvals, where a dropped item has real cost.

**Harmful mechanical application:** A hospital administration requires a twelve-field electronic handoff form for every task passed between nurses, including fetching supplies. Staff complete forms with copied text to satisfy compliance, the forms become noise, and the critical patient-status handovers lose attention because they look identical to trivial ones.

## H. Trade-offs and limitations

**Benefits:** Fewer lost or duplicated items; deadlines and commitments that survive transfer; faster resolution because receivers can act without chasing context; clearer audit trails; and a culture where problems surface early because ownership is never in doubt.

**Costs:** Time spent writing handoff notes and acknowledging receipt; tooling configuration; potential delay when a receiver must accept before acting; and the coordination effort of designing handoffs jointly across teams with different priorities.

**Overapplication:** Formal acceptance for trivial intra-team transfers; checklists so long that they are completed mechanically; treating the handoff record as proof of quality rather than of ownership; and using acceptance gates to refuse work defensively.

**Justified exceptions:** Life-safety or security emergencies where acting immediately outranks completing a handoff record, provided ownership is confirmed verbally and recorded afterwards; low-risk internal work where an owner field update suffices; and fully automated system-to-system flows where no responsibility transfers.

**Exception approval and record:** The end-to-end process owner approves standing exceptions for categories of low-risk handoffs. Emergency exceptions are approved by the incident commander or equivalent and recorded retrospectively with the time ownership changed and who confirmed it.

## I. Failure modes

### Failure mode: Ownership gap in transit
- **Description:** The sender considers the item transferred when it is sent; the receiver has not accepted it; for a period, nobody owns it.
- **Root cause:** Handoff defined as a send action without acceptance; no default owner while pending.
- **Warning signs:** Items in "assigned to team" states with no individual; ageing items in intake queues; customers chasing updates that nobody is providing.
- **Consequences:** Missed deadlines, lost requests, and SLA breaches discovered only through complaints.
- **Prevention:** Require explicit acceptance; keep the sender as owner until it happens; alert on items pending beyond the acceptance deadline.
- **Detection:** Queue ageing reports; audits sampling items for owner continuity.
- **Recovery:** Assign an owner immediately, contact affected customers, and fix the workflow so pending items have a default owner.

### Failure mode: Context loss at transfer
- **Description:** Ownership transfers, but commitments, risks, prior attempts or deadlines do not travel with the item.
- **Root cause:** Free-text handoffs; required fields not enforced; context held in private channels.
- **Warning signs:** Receivers routinely re-contact senders or customers for information already gathered; repeated work; customers repeating their story.
- **Consequences:** Duplicated effort, broken promises to customers, and risks re-discovered late.
- **Prevention:** Define minimum handoff content per item type and enforce it in the system of record; link evidence rather than summarizing it.
- **Detection:** Trace reviews comparing what the sender knew with what the receiver received; customer effort scores.
- **Recovery:** Reconstruct context from the sender, update the handoff template, and brief affected receivers.

### Failure mode: Diffused ownership
- **Description:** Many teams are involved, each owning a part, but nobody owns the outcome for the customer or the organization.
- **Root cause:** Work split by function without an end-to-end owner; escalations add participants without naming a lead.
- **Warning signs:** Meetings with many attendees and no decision owner; status updates that describe activity but not progress toward resolution.
- **Consequences:** Stalled issues, contradictory communications, and customer frustration.
- **Prevention:** Name one accountable owner for the outcome, with specialist owners for workstreams reporting to them.
- **Detection:** Ask "who owns this outcome?" in reviews; count items with multiple concurrent assignees.
- **Recovery:** Appoint an accountable owner with authority, consolidate communications through them, and record the decision.

### Failure mode: Unverified delegated output
- **Description:** A lead or manager accepts work returned from a delegate - a subcontractor, another team or a subagent - based on its report, without checking the evidence.
- **Root cause:** Acceptance treated as a formality; trust substituted for verification under time pressure.
- **Warning signs:** Handoff reports claiming success with no evidence links; integration problems discovered after acceptance.
- **Consequences:** Defects and false claims propagate into deliverables; accountability becomes disputed after failure.
- **Prevention:** Define acceptance conditions that require evidence; re-run critical checks before accepting; reject reports without evidence.
- **Detection:** Sampling accepted handoffs for evidence quality; post-acceptance defect rates by delegate.
- **Recovery:** Reopen the item, verify the work independently, and tighten the acceptance condition for that handoff type.

## J. Verification and acceptance

- Can you name the single accountable owner of a sampled item at every point in its history?
- Does each handoff record show explicit acceptance, with timestamps?
- Did deadlines, commitments and known risks appear in the receiver's view after transfer?
- Is there an escalation path for rejection or silence, and has it been used and resolved when needed?
- Are handoff mechanisms proportional to risk, rather than uniformly heavy or uniformly absent?

**Evidence required:** Traces of real items across the boundary; system-of-record transfer and acceptance history; handoff templates with required fields; acceptance ageing and rejection reports; escalation records.

**Accept when:**
- Every sampled item had a named owner throughout, including during transfer.
- Receivers could act on routine items without re-contacting senders.
- Escalations for unaccepted items occurred within the defined timeframe.

**Reject when:**
- Items sat with a group or queue and no accountable individual or role.
- Customer commitments or regulatory deadlines were known before the handoff and missing after it.
- Acceptance is recorded but conditions requiring evidence were not checked.

## K. Metrics and indicators

- **Time to acceptance:** Elapsed time between transfer and recorded acceptance, by handoff type. Measure from system-of-record timestamps. **Misuse risk:** Pressure to accept quickly can produce acceptance without review; pair it with bounce-back rate.
- **Bounce-back rate:** Share of transferred items returned to the sender for missing information or wrong routing. Measure from reassignment history. **Misuse risk:** Receivers may avoid returning items to keep the rate low, accepting incomplete work instead.
- **Owner continuity in traces:** Share of sampled items with an identifiable accountable owner at every point. Measure by periodic trace review. **Misuse risk:** Sample selection can favor easy items; sample randomly, including escalated and aged items.

**Limitations:** Systems record formal transfers but not informal ones in chat or conversation, so tracing real items remains necessary. Metrics show whether ownership is clear, not whether the owner acted well.

## L. Relationships with other principles

- [Explicit contracts](explicit-contracts.md)
- [Understand the process before automating it](process-understanding-before-automation.md)
- [Human oversight for high-impact decisions](human-oversight-for-high-impact.md)
- [Minimum sufficient complexity](minimum-sufficient-complexity.md)
- [No unearned claims](no-unearned-claims.md)

**Distinction:** This principle ensures that someone named is accountable for an item at every moment as it moves between owners, and that the receiver explicitly accepts it with the context needed to act. [Explicit contracts](explicit-contracts.md) ensures that what passes across an interface - inputs, outputs, invariants, error semantics and compatibility - is defined and checkable. The handoff content required here can be specified as a contract, but a well-specified contract does not tell you who owns a stalled item, and clear ownership does not tell you what a field means.

**Precedence:**
- In emergencies affecting life, safety or security, act first and complete the handoff record afterwards, but never leave ownership unconfirmed verbally.
- [Human oversight for high-impact decisions](human-oversight-for-high-impact.md) determines which handoffs from automation to people must include human acceptance before action.
- [Minimum sufficient complexity](minimum-sufficient-complexity.md) sets the formality of the mechanism; it never permits an item to have no owner.
- When a delegate's report claims completion, [No unearned claims](no-unearned-claims.md) governs what evidence the receiver must check before accepting.

## M. Related E2 knowledge

- Skills: [multi-agent-coordination](../skills/multi-agent-coordination/SKILL.md) and its [decomposition, ownership and handoffs reference](../skills/multi-agent-coordination/references/decomposition-and-handoffs.md) for task contracts and handoff reports between agents; [incident-management](../skills/incident-management/SKILL.md) and its [incident response playbook](../skills/incident-management/references/incident-response-playbook.md) for command handoffs; [support-escalation-management](../skills/support-escalation-management/SKILL.md) and its [escalation playbook](../skills/support-escalation-management/references/escalation-playbook.md) for case ownership across teams; [ticket-lifecycle](../skills/ticket-lifecycle/SKILL.md) and its [lifecycle state machine reference](../skills/ticket-lifecycle/references/lifecycle-state-machine-and-clocks.md) for accepted reassignment; [employee-onboarding-offboarding](../skills/employee-onboarding-offboarding/SKILL.md) and its [joiner-mover-leaver access controls](../skills/employee-onboarding-offboarding/references/jml-access-controls.md) for HR-to-IT transfers; [business-operations](../skills/business-operations/SKILL.md) and its [operating cadence and control reference](../skills/business-operations/references/operating-cadence-and-control.md) for RACI rules.
- Workflows: [customer-issue-to-resolution](../workflows/customer-issue-to-resolution.json), [incident-to-restoration](../workflows/incident-to-restoration.json) and [hire-to-retire](../workflows/hire-to-retire.json), each of which crosses several owners.
- Sectors: [healthcare-provider](../sectors/healthcare-provider/README.md) for clinical handovers and [telecommunications](../sectors/telecommunications/README.md) for multi-tier service operations.
- Scenarios: `PRN-accountability-at-handoffs-01`, `PRN-accountability-at-handoffs-02`, `PRN-accountability-at-handoffs-03`.

## N. Evidence and references

- **professional-guidance** (source: google-sre-book) - Supports explicit, acknowledged transfer of incident command, announced to all responders. - Describes Google's incident practice; adapt roles to organization size.
- **normative-standard** (source: coso-internal-control) - Supports establishing structures, authorities and responsibilities and holding individuals accountable for control duties. - An internal control framework; it does not prescribe handoff mechanics.
- **professional-guidance** (source: iia-three-lines) - Supports clear role definition and accountability across management, risk and assurance functions. - A governance model; operational handoffs are an E2 application.
- **normative-standard** (source: iso-20000-1-overview) - Supports defined responsibilities across interconnected service management practices. - Only the public overview is referenced; certification requirements need the full standard.
- **empirical-research** (source: bitner-service-blueprinting) - Supports mapping internal support processes and handoffs behind customer-facing service to locate failure points. - Developed for service design; it does not measure handoff error rates.
- **e2-recommendation** - The default-owner-while-pending rule, the risk-tiered mechanism table, the escalation triggers, the agent handoff guidance and the metrics are E2's own synthesis; the minimum transfer fields come from E2's process interface catalogue.
