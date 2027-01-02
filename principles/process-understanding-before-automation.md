# Understand the process before automating it

## A. Principle definition

**Definition:** Before automating a business workflow - with scripts, workflow engines, robotic process automation, integrations or AI agents - map how the work is actually done today: its triggers, variants, exceptions, decision rules, controls, handoffs, queues, rework and the tacit judgment people apply. Then decide whether to simplify, standardize, automate or leave each step alone.

**Requires:** Observing real cases rather than relying on the documented procedure; quantifying volumes, variants and exception rates; identifying every control and approval the process carries, including those that exist only as habit; involving the people who do the work and the process owner; and comparing automation against simpler interventions.

**Prohibits or discourages:** Automating from a policy document, a vendor demo or a manager's description; encoding only the happy path; removing a human step without knowing which control it performs; and measuring automation success by the number of tasks automated rather than by the process outcome.

**Boundaries:** This principle is about the business or operational process that automation will execute or replace. The technical discipline of understanding an existing codebase before modifying it is a separate principle. The principle does not decide whether automation is worthwhile financially; it ensures that decision is made on an accurate picture.

**Does not mean:** Every automation needs a months-long process study, or that the current process must be redesigned first. A stable, high-volume, rule-based step with known controls can be automated after a short, evidence-based check. Understanding is proportional to the variability and consequence of the work.

## B. Rationale and foundations

Documented processes describe intended work. Actual work contains variants, workarounds and judgment calls that keep the outcome acceptable, often invisible to managers and to the systems of record. When automation encodes the documented version, the variants become failures, the workarounds become manual side-channels, and the judgment disappears. Automating a broken or poorly understood process also makes its defects happen faster and at larger volume, a point E2's business-operations skill states directly ("automating a broken process makes defects faster").

Business analysis practice treats current-state modelling, elicitation by observation for tacit work, and gap analysis as preconditions for defining change (source: iiba-babok). Process modelling notations make variants, gateways and message flows between parties explicit, so exceptions cannot hide in prose (source: omg-bpmn). Queueing fundamentals show that lead time is governed by work in progress and throughput, so automating a step that is not the constraint may change nothing the customer notices (source: little-law-2011). For AI systems, the NIST AI Risk Management Framework places establishing context - intended use, users, impacts and limits - before measuring and managing risk (source: nist-ai-rmf). Guidance on building agents likewise recommends starting with the simplest solution and adding autonomy only when it is needed (source: anthropic-building-effective-agents).

Short-term risks of ignoring the principle: exceptions that the automation cannot handle pile up in an unowned queue; controls such as segregation of duties or a second check silently vanish; customers receive wrong outcomes at machine speed; and staff build shadow processes to work around the tool. Long-term risks: the organization loses the knowledge of why steps existed, because the people who held it were redeployed; the automated process becomes harder to change than the manual one was; audit findings accumulate; and benefits promised in the business case never materialize, which discredits future, better-founded automation.

## C. Scope and applicability

**Applies:** Robotic process automation, workflow engines, integration flows between business systems, AI agents that take actions on behalf of staff or customers, decision automation (approvals, eligibility, pricing, routing), and large configuration changes in ERP, CRM or HR systems that change how work flows.

**Does not apply:** Personal productivity automation that affects only the person building it; automating a technical task whose behavior is fully specified (for example a build pipeline step); and automation of a process that has just been designed and validated as part of the same initiative, where the design is the understanding.

**High-risk contexts:** Payments, refunds and credit decisions; payroll and benefits; hiring, performance and termination steps; customer communications with legal effect; regulatory reporting; clinical, safety or eligibility determinations; and any process with segregation-of-duties or four-eyes controls.

**Requires qualified human judgment:** Removing or replacing a control step; automating decisions with legal or significant effects on individuals; changes to regulated processes; and any automation whose exception rate cannot be estimated from data.

## D. Preconditions and required context

- A named process owner with authority over the end-to-end process, not just the step being automated.
- A sample of real cases large enough to show variants and exceptions, including rejected, reworked and escalated cases, not only completed ones.
- Access to the people who do the work, including those who handle exceptions, for observation or walk-throughs.
- The control inventory: approvals, checks, reconciliations and segregation-of-duties requirements, with the risk or obligation each addresses.
- Baseline measures: volume, lead time, touch time, rework rate, exception rate and error cost.
- The intended outcome of automation stated in process terms (lead time, error rate, cost per case, customer outcome), not as "automate step X".

## E. Decision framework

1. State the outcome the automation is meant to improve and the baseline measure for it.
2. Draw a high-level supplier-input-process-output-customer view to agree process boundaries with the owner and the people who do the work.
3. Walk real cases through the process and build a current-state swimlane model that includes variants, exceptions, handoffs, queues, rework loops and decision rules; validate it against the case sample.
4. Inventory the controls each step performs and the obligation or risk each addresses; mark any control that exists only as informal practice.
5. Quantify: volume per variant, exception rate, where time is spent waiting versus working, and where defects are introduced.
6. For each step, choose among eliminate, simplify, standardize, automate, assist (automation proposes and a person decides) or leave manual, using the decision table below.
7. Design exception handling explicitly: who receives cases the automation cannot complete, with what information, within what time.
8. Pilot on a bounded slice, compare outcomes against the baseline, and expand only when exception handling and controls are shown to work.

| Step characteristics | Preferred intervention |
| --- | --- |
| Adds no value and carries no control | Eliminate before considering automation |
| High variability, unclear rules, frequent judgment | Standardize or assist; do not fully automate yet |
| Stable, high volume, rule-based, clear inputs | Automate with monitoring and exception routing |
| Carries a control (approval, reconciliation, separation of duties) | Automate only with an equivalent or stronger control, approved by the control owner |
| Not the constraint on lead time | Automate only if cost or error benefits justify it independently |

**Escalate when:** a control step would be removed or weakened; the exception rate is unknown or above what the exception owner can absorb; people who do the work dispute the current-state model; the automation would make decisions with legal or significant effects on individuals; or the business case depends on headcount reductions not agreed with the affected functions.

**Record:** the current-state model and case sample used to validate it, the control inventory and how each control is preserved, the intervention chosen per step with rationale, the exception-handling design and owner, baseline and pilot measures, and approvals from the process and control owners.

## F. Implementation and execution guidance

- **Responsibilities:** The process owner is accountable for the end-to-end outcome and approves the future-state design. Control owners approve any change to a control. The automation builder owns fidelity to the validated model and exception routing. The people who do the work are consulted on the current state and on the pilot; their sign-off on the model is evidence, not courtesy.
- **Documentation:** Keep current-state and future-state models, the control mapping, and the step-by-step intervention decisions together in the change record. Update standard operating procedures before go-live so staff know what remains manual and how exceptions reach them.
- **Review and approval:** Review the future-state design with the process owner, control owners and, for regulated or high-impact processes, risk or compliance. Approve the pilot scope and the criteria for expansion in advance.
- **Monitoring:** After go-live, track exception volume and age, rework, override rates on assisted decisions, control effectiveness evidence and the outcome measure against baseline. Watch for growth in manual side-processes such as spreadsheets and email queues that signal the automation does not fit the work.
- **AI agents:** When an agent will execute the process, translate the decision rules and exceptions into explicit tool permissions, stop conditions and human approval points. Roll out autonomy in stages - suggest, then execute with approval, then execute low-risk actions with sampling - based on measured outcomes.

## G. Real-world examples

**Correct application:** A finance shared-services team plans to automate supplier invoice matching. Analysts sample 400 invoices, find that 18% involve partial deliveries and 6% involve price variances that buyers resolve by phone. They automate clean three-way matches, route partial deliveries to a work queue with the receiving record attached, keep buyers approving price variances, and cut lead time without losing the variance control.

**Incorrect application:** An HR team deploys an onboarding bot built from the written procedure. The procedure omits that contractors in two countries need a local agency agreement before system access. The bot provisions access on start dates regardless, security discovers dozens of active accounts without contracts, and the team reverts to manual onboarding while the bot is redesigned.

**Borderline situation:** A sales operations lead wants to auto-assign inbound leads by territory. The process is mostly rule-based, but regional managers occasionally reassign strategic accounts by judgment. A short review of a quarter's reassignments shows they follow a named-account list. Encoding that list and leaving a manual override, with override volume monitored, is proportionate; a full process study is not needed.

**High-risk situation:** An insurer considers an AI agent to approve low-value claims. The current process includes an informal fraud check experienced handlers perform when certain repair shops appear. Before automation, the team must surface that tacit control, decide how the agent will replicate or escalate it, and obtain compliance approval, because removing it unknowingly would expose the insurer to systematic fraud.

**Conflicting principles:** Leadership wants a support chatbot live in six weeks to cut queue length; the principle calls for observing case variants first. Prefer reversible decisions under uncertainty resolves it: launch the bot on the two best-understood intents with immediate human handoff for everything else, and use the first month's transcripts as the process study for further scope.

**Harmful mechanical application:** A manufacturer insists on a full process-mining project before automating a daily report that copies three numbers from one system into a spreadsheet. The study costs more than five years of manual effort, finds nothing new, and delays a trivial improvement that carried no control and no exceptions worth modelling.

## H. Trade-offs and limitations

**Benefits:** Automation that handles real cases; controls preserved deliberately rather than by accident; credible business cases based on measured baselines; staff trust, because their knowledge shaped the design; and often cheaper wins from elimination or standardization before any software is built.

**Costs:** Time and analyst effort before delivery; disruption to the people being observed; risk that a detailed current-state model entrenches existing practice; and process data that is incomplete because many steps happen in email or conversation.

**Overapplication:** Modelling stable, low-risk tasks in excessive detail; insisting on a full redesign before any automation; and treating every informal workaround as a control that must be preserved, when some are compensating for defects that automation can remove.

**Justified exceptions:** Urgent automation to remove a safety or security hazard; automation of a narrowly specified technical step with no business variants; and reversible pilots that are themselves designed as the discovery mechanism, with strict scope and human fallback.

**Exception approval and record:** The process owner approves exceptions; the control owner must also approve where a control is affected. The record states what understanding was skipped, why, the scope limit, the human fallback and the date by which the skipped analysis will be completed.

## I. Failure modes

### Failure mode: Happy-path automation
- **Description:** The automation encodes the main flow and treats every other case as an error, without an owner or route for exceptions.
- **Root cause:** Requirements taken from documented procedure or a demo; exception cases are underrepresented in samples because they are slower to retrieve.
- **Warning signs:** Exception rate unknown at design time; "manual handling" written into the design without a named queue owner; growing backlog after go-live.
- **Consequences:** Ageing exceptions, customer harm, missed deadlines, and staff overtime to clear queues the business case assumed would disappear.
- **Prevention:** Sample cases deliberately for variants; design exception routing and capacity before build; set an exception-rate threshold for go-live.
- **Detection:** Monitor exception queue volume and age from day one; compare against the pre-launch estimate.
- **Recovery:** Narrow automation scope to the variants it handles well, staff the exception queue, and fold recurring exceptions into the next design iteration.

### Failure mode: Invisible control removal
- **Description:** A manual step that silently performed a control - a second look, a reconciliation, a separation of duties - is automated away.
- **Root cause:** Controls were never documented as controls; the step looked like data entry.
- **Warning signs:** Nobody can say why a step exists; audit or risk functions not consulted; a single identity can now initiate and approve.
- **Consequences:** Fraud exposure, misstatement, regulatory breach and audit findings, often discovered long after go-live.
- **Prevention:** Build the control inventory before design; ask of each removed step "what would go wrong if no one did this?"; require control-owner approval.
- **Detection:** Control testing, segregation-of-duties reports, and reconciliation breaks after go-live.
- **Recovery:** Reinstate a compensating control immediately, investigate the exposure period, and redesign the automation with the control built in.

### Failure mode: Automating the non-constraint
- **Description:** Effort goes into automating a step that is not where time or defects accumulate, so the outcome does not improve.
- **Root cause:** Steps chosen because they are easy to automate or visible, not because flow analysis identified them.
- **Warning signs:** No baseline lead time or wait-time data; benefits stated as hours saved per task rather than outcome change.
- **Consequences:** Spend without outcome improvement; cynicism about automation; work piles up at the real constraint.
- **Prevention:** Measure where cases wait and where rework originates before choosing what to automate; tie the business case to the outcome measure.
- **Detection:** Post-launch outcome measures flat while task-level metrics improve.
- **Recovery:** Re-run flow analysis, redirect effort to the constraint, and retire automation that adds maintenance cost without benefit.

### Failure mode: Agent given an undocumented process
- **Description:** An AI agent is asked to perform a workflow described in a short prompt, and fills gaps in the process with plausible but wrong decisions.
- **Root cause:** Assumption that the model "knows" how the business works; tacit rules never written down.
- **Warning signs:** Prompts that describe goals but not decision rules or exceptions; no evaluation set built from real historical cases; no approval gates.
- **Consequences:** Inconsistent or non-compliant actions at scale, hard to audit because the reasoning varies by case.
- **Prevention:** Derive decision rules and exceptions from the current-state study; evaluate the agent against historical cases with known outcomes; stage autonomy.
- **Detection:** Disagreement rate between agent decisions and human reviewers on sampled cases; complaint and reversal rates.
- **Recovery:** Drop to suggest-only mode, add the missing rules or escalation conditions, and re-evaluate before restoring autonomy.

## J. Verification and acceptance

- Has the current-state model been validated against a sample of real cases that includes exceptions and rework?
- Is every control in the existing process identified, with its preservation or replacement approved by its owner?
- Were alternatives to automation (eliminate, simplify, standardize) considered for each step?
- Is there a named owner, route and capacity for cases the automation cannot complete?
- Does the pilot show outcome improvement against the baseline, not just task completion?

**Evidence required:** Case sample and validation notes; current- and future-state models; control mapping with owner approvals; baseline and pilot measures; exception-handling design; updated operating procedures.

**Accept when:**
- The model reflects real variants and the people who do the work agree it is accurate.
- Controls are preserved or replaced by equivalent controls with documented approval.
- Pilot outcome measures improve and exception volume is within the agreed capacity.

**Reject when:**
- Design is based only on documented procedure or stakeholder description.
- Any control step is removed without control-owner approval.
- Exceptions are routed to "manual handling" without an owner or capacity.

## K. Metrics and indicators

- **Straight-through rate with exception age:** Share of cases completed without manual intervention, reported alongside the age distribution of exception cases. Measure from workflow logs. **Misuse risk:** Optimizing the straight-through rate alone encourages forcing ambiguous cases through automation; always report exception age and reversal rate with it.
- **Outcome delta versus baseline:** Change in the process outcome measure (lead time, error rate, cost per case) between baseline and post-launch periods of comparable demand. **Misuse risk:** Seasonal or volume differences can masquerade as automation benefit; compare like periods and disclose confounders.
- **Shadow-process indicator:** Count of known manual side-processes (spreadsheets, mailboxes, side channels) supporting the automated process, from periodic staff walk-throughs. **Misuse risk:** Staff may hide workarounds if they are punished for them; collect it as a design signal.

**Limitations:** Logs capture only what the systems see; tacit work and informal controls must still be observed directly. Metrics show whether the automation fits the process, not whether the process itself is the right one.

## L. Relationships with other principles

- [Context before change](context-before-change.md)
- [Human oversight for high-impact decisions](human-oversight-for-high-impact.md)
- [Accountability at handoffs](accountability-at-handoffs.md)
- [Prefer reversible decisions under uncertainty](reversible-decisions.md)
- [Outcomes over output](outcomes-over-output.md)

**Distinction:** This principle requires understanding the business or operational workflow - people, variants, exceptions, controls and tacit judgment - before automating it. [Context before change](context-before-change.md) requires understanding an existing technical system - code, consumers, configuration and runtime behavior - before modifying it. An automation initiative often needs both: this principle defines what the automation must do and must not remove; context before change governs safe modification of the systems the automation touches.

**Precedence:**
- Legal, regulatory and control obligations discovered during process study are constraints, not trade-offs; automation designs that weaken them are rejected or escalated.
- Where automation would make decisions with significant effects on people, [Human oversight for high-impact decisions](human-oversight-for-high-impact.md) sets the minimum human involvement regardless of process stability.
- When full understanding would take longer than the risk of delay justifies, [Prefer reversible decisions under uncertainty](reversible-decisions.md) allows a bounded pilot with human fallback as the discovery method.
- Every handoff between automation and people created by the design must satisfy [Accountability at handoffs](accountability-at-handoffs.md).

## M. Related E2 knowledge

- Skills: [business-operations](../skills/business-operations/SKILL.md) and its [process flow analysis reference](../skills/business-operations/references/process-flow-analysis.md) for SIPOC, swimlane models, flow metrics and the fix-automate-outsource decision; [business-analysis](../skills/business-analysis/SKILL.md) and its [analysis techniques reference](../skills/business-analysis/references/analysis-techniques.md) for elicitation by observation and current-state modelling; [quality-process-improvement](../skills/quality-process-improvement/SKILL.md) for measuring variation and sustaining controls; [agent-engineering](../skills/agent-engineering/SKILL.md) and its [permissions, approvals and budgets reference](../skills/agent-engineering/references/permissions-approvals-budgets.md) for staged autonomy; [organizational-change-management](../skills/organizational-change-management/SKILL.md) for involving the people whose work changes.
- Workflows: [change-to-adoption](../workflows/change-to-adoption.json) for approved process and technology changes; [procure-to-pay](../workflows/procure-to-pay.json) and [hire-to-retire](../workflows/hire-to-retire.json) as common automation targets where controls and exceptions dominate.
- Sectors: [insurance](../sectors/insurance/README.md) and [banking-financial-services](../sectors/banking-financial-services/README.md), where decision automation meets regulatory controls.
- Scenarios: `PRN-process-understanding-before-automation-01`, `PRN-process-understanding-before-automation-02`, `PRN-process-understanding-before-automation-03`.

## N. Evidence and references

- **professional-guidance** (source: iiba-babok) - Supports elicitation by observation for tacit work, current-state modelling and gap analysis as the basis for defining change. - A body of knowledge, not a mandatory method; technique choice depends on context.
- **normative-standard** (source: omg-bpmn) - Supports modelling variants, gateways and inter-party message flows explicitly so exceptions are visible. - A notation; using it does not guarantee the model matches real work.
- **empirical-research** (source: little-law-2011) - Supports reasoning that lead time depends on work in progress and throughput, so automating a non-constraint may not improve outcomes. - Holds for long-run averages in stable systems; short pilots may not reflect it.
- **normative-standard** (source: nist-ai-rmf) - Supports establishing intended use, context and impacts before measuring and managing AI risk. - A voluntary framework; it does not prescribe process analysis methods.
- **vendor-recommendation** (source: anthropic-building-effective-agents) - Supports starting with the simplest solution and adding agentic autonomy only when needed. - Vendor practitioner guidance; the post notes that its tooling landscape has changed since publication.
- **professional-guidance** (source: apqc-pcf) - Supports placing a process in a cross-industry classification so its boundaries and adjacent processes are explicit. - A classification, not a design or performance benchmark.
- **e2-recommendation** - The intervention decision table, the escalation triggers, the staged-autonomy guidance for agents and the metrics are E2's own synthesis from the cited practice and E2's business-operations and agent-engineering skills.
