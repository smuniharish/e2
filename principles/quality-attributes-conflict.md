# Quality attributes can conflict

## A. Principle definition

**Definition:** Evaluate the quality attributes that matter for a system or decision - such as performance, security, privacy, reliability, availability, safety, cost, maintainability, usability, accessibility and sustainability - together rather than one at a time. For each significant choice, identify which attributes it improves and which it degrades, resolve the tension explicitly against prioritized scenarios and hard constraints, and record the trade-off so it can be revisited.

**Requires:**
- A named, prioritized set of quality attributes for the context, each expressed as a measurable scenario or target.
- Hard constraints from law, safety, security policy and contracts identified separately as gates that are not weighed against other attributes.
- For each significant design choice, an analysis of the attributes it is sensitive to and the trade-off points where improving one attribute degrades another.
- A decision by the accountable owner with the accepted risks stated.
- Revisit triggers so the trade-off is reconsidered when context changes.

**Prohibits or discourages:**
- Optimizing one attribute in isolation and discovering the cost in another during an incident.
- Claiming that any attribute is "maximized" without saying what was given up.
- Treating legal, safety or mandatory security requirements as weighted criteria that can be outscored.
- Leaving trade-offs implicit in code, configuration or contracts where nobody can find or question them.

**Boundaries:** This principle governs how competing qualities are weighed and recorded. It does not set universal priorities between attributes, and it does not decide whether a mechanism is needed at all, which is the concern of [Minimum sufficient complexity](minimum-sufficient-complexity.md). Strategic trade-offs about markets and positioning are covered by [Strategy requires tradeoffs](strategy-requires-tradeoffs.md).

**Does not mean:**
- All attributes carry equal weight; priorities depend on users, risk and obligations.
- Every decision needs a formal architecture evaluation; depth scales with stakes.
- Attributes always conflict; some tactics improve several at once, and finding them is part of the work.
- Constraints become negotiable once a trade-off framework is in use.

## B. Rationale and foundations

Quality attributes are coupled through shared mechanisms. A cache lowers latency and cost but adds staleness, memory pressure and a new place where private data can leak. Encryption protects confidentiality but adds latency, key-management risk and recovery complexity. Replication improves availability but forces a choice between consistency and responsiveness during network partitions. Detailed logging improves diagnosability while increasing storage cost and privacy exposure. Because a single decision moves several attributes, evaluating them separately guarantees surprises.

Product quality models such as ISO/IEC 25010 provide a vocabulary of characteristics so that none is forgotten. Architecture evaluation methods such as the Architecture Tradeoff Analysis Method make the coupling explicit by naming sensitivity points, where an attribute depends on a design decision, and trade-off points, where one decision affects several attributes in opposite directions. Cloud architecture frameworks organize reviews around pillars such as reliability, security, performance efficiency and cost optimization and ask teams to make deliberate trade-offs between them. Reliability practice uses error budgets to balance reliability against release velocity with an agreed number rather than argument. Writing each significant decision in a short record preserves why a trade-off was made.

Short-term risks of ignoring the principle include incidents in the attribute nobody examined, such as a performance change that exposes data or a security hardening that causes an outage. Long-term risks include architectures locked into an unbalanced position that is expensive to reverse, compliance violations discovered by auditors or regulators, steadily rising costs accepted silently in the name of resilience, and loss of trust when stakeholders learn that a quality they valued was traded away without their knowledge.

## C. Scope and applicability

**Applies:** Architecture and design decisions; feature design; infrastructure and platform choices; machine-learning systems where accuracy, fairness, latency, cost and explainability compete; AI agent design where autonomy, speed, safety and auditability compete; service-level and staffing decisions in operations; procurement choices that balance price, supplier risk and sustainability; and policy decisions that trade convenience against control.

**Does not apply:** Changes that demonstrably affect only one attribute where the others have been checked and are unaffected; routine changes within an already-approved trade-off envelope.

**High-risk contexts:** Privacy against observability or analytics; security against availability, such as fail-open versus fail-closed behavior; safety against throughput or cost; cost against resilience, such as single-region deployments; emergency access against confidentiality in healthcare; and fairness against accuracy in automated decisions about people.

**Requires qualified human judgment:**
- Accepting residual risk in security, privacy, safety or legal dimensions.
- Interpreting whether a legal or regulatory requirement is a hard gate or permits proportionate implementation.
- Weighing harms to different stakeholder groups, such as patients versus staff or customers versus the business.

## D. Preconditions and required context

- The stakeholders and their concerns are identified, including operators, security, privacy, finance and end users.
- The relevant quality attributes are named and, where possible, expressed as measurable scenarios with a stimulus, environment and response measure.
- Hard constraints and their owners are known.
- The candidate options are concrete enough for their effect on each attribute to be estimated or tested.
- A decision owner with authority to accept the residual risks is named.
- There is a place to record the decision that future maintainers will find.

## E. Decision framework

1. Identify stakeholders and list the quality attributes they care about; express the important ones as measurable scenarios.
2. Separate hard constraints from tradeable attributes and confirm each constraint with its owner.
3. Prioritize the tradeable scenarios by importance and difficulty; agree weights before evaluating options.
4. Generate options, including at least one that looks for tactics improving several attributes together.
5. For each option, walk the priority scenarios and note sensitivity points, trade-off points, risks and non-risks.
6. Eliminate options that fail any hard constraint.
7. Estimate or test the attributes that could decide the outcome: latency budgets, availability of dependency chains, data exposure, cost at expected scale.
8. Decide, stating which attributes were favored, which were given up, by how much and why.
9. Record the decision with revisit triggers, and add monitoring for the attributes that were traded down.

| Common conflict | Typical tactic that reduces the conflict | Who decides residual risk |
| --- | --- | --- |
| Latency versus data freshness (caching) | Per-field time-to-live, invalidation on write, cache only non-sensitive data | Product owner with data owner |
| Observability versus privacy | Structured logs with redaction, sampling, short retention for sensitive fields | Privacy owner with service owner |
| Availability versus consistency | Choose consistency per operation; idempotent writes and reconciliation | Service owner with business owner |
| Security versus availability | Fail closed for authorization, degrade gracefully for non-sensitive features | Security owner |
| Resilience versus cost | Tiered redundancy by service criticality, tested recovery instead of idle capacity | Budget owner with service owner |
| Model accuracy versus fairness or explainability | Constrained models, subgroup evaluation, human review of edge cases | Accountable business owner with legal or ethics review |
| Agent autonomy versus control | Approval gates for irreversible actions, scoped tools | Process owner |

**Escalate when:** a trade-off reduces security, privacy, safety or legal compliance below an agreed level; stakeholders disagree on priorities and the decision is hard to reverse; costs or risks fall on parties not represented in the decision; or no option satisfies all hard constraints.

**Record:** attributes considered and their priorities, hard constraints and owners, options, sensitivity and trade-off points, the decision with attributes favored and given up, accepted risks and their owner, monitoring for traded-down attributes, and revisit triggers.

## F. Implementation and execution guidance

- **Responsibilities:** The architect or designer runs the analysis and makes trade-offs visible. Attribute owners for security, privacy, reliability and cost state their constraints and review the effect on their attribute. The accountable business or service owner makes the final call and accepts the residual risk.
- **Documentation:** Keep one short decision record per significant trade-off, with context, options, decision, consequences and revisit triggers. Link it from the code, configuration or contract that implements the trade-off.
- **Review and approval:** Design reviews check that each priority scenario was walked through each option and that hard constraints were treated as gates. Risk acceptances that cross an agreed threshold go to the owner with authority for that risk.
- **Monitoring:** Instrument the attribute that was traded down, for example cache staleness, log volume containing sensitive fields, recovery time or cost per transaction, so drift beyond the accepted level is noticed.
- **Agent execution:** An AI agent making or proposing a design change states which attributes the change affects in each direction, refuses to trade away a stated constraint, and asks for a decision when the trade-off is material rather than choosing silently.
- **Revisiting:** Review trade-offs on their triggers, such as regulatory change, traffic growth, new threat information or a changed cost base, and supersede the record rather than editing it.

## G. Real-world examples

**Correct application:** A retail platform adds a product-page cache to cut latency and database cost. The design review notes that the same responses include personalized prices for logged-in users. The team caches only the anonymous variant, sets a short time-to-live on stock levels, and records that freshness of personalized pricing was favored over cost, with a revisit trigger if database load doubles.

**Incorrect application:** To speed up a procurement agent, a team removes its human approval step for purchase orders under a threshold and gives it write access to the supplier master file. Throughput rises, but within a month the agent onboards a duplicate supplier with altered bank details. Nobody had evaluated auditability and fraud risk against speed; the trade-off was made implicitly by a configuration change.

**Borderline situation:** During a recurring production incident, operations engineers want to raise logging to debug level for a payments service for a week. Diagnosability would improve, but debug logs include partial card data and storage cost would triple. Whether short-term verbose logging with redaction and a forced expiry is acceptable needs the privacy owner's view, not just the on-call engineer's.

**High-risk situation:** A hospital's electronic records system restricts access to patient charts by care relationship. Emergency clinicians need "break-glass" access when a patient arrives unconscious. Availability of information can save a life, while unrestricted access breaches confidentiality. The resolution combines immediate access with justification capture, real-time alerting, and retrospective review by the privacy office, approved by clinical governance.

**Conflicting principles:** A team proposes active-active deployment across two regions to meet an availability target. [Minimum sufficient complexity](minimum-sufficient-complexity.md) questions the added data replication and failover logic. The trade-off analysis shows the target can be met with a warm standby and tested recovery, so the simpler option is chosen, and the record notes the availability margin that was given up.

**Harmful mechanical application:** A procurement team applies a weighted scoring matrix to supplier bids and includes sanctions-screening status as one criterion worth ten percent. A sanctioned supplier with the lowest price wins on total score. Sanctions compliance was a legal gate, not a tradeable attribute; using trade-off scoring for it turned a disciplined method into a route to a legal breach.

## H. Trade-offs and limitations

**Benefits:** Fewer surprises in attributes nobody looked at; decisions that stakeholders can understand and challenge; traceable risk acceptance; and earlier discovery of tactics that improve several attributes at once.

**Costs:** Analysis time and the involvement of several specialists; the discomfort of making losses explicit; and records that must be maintained to stay useful.

**Overapplication:** Running a full evaluation workshop for small, reversible changes; paralysis when attribute owners each hold a veto; and endless re-litigation of settled trade-offs without a new trigger.

**Justified exceptions:** Emergency changes that restore service, provided the trade-off is recorded afterwards; small changes inside an existing approved trade-off envelope; and experiments that are isolated from production data and users.

**Exception approval and record:** The service owner approves deferring analysis for an emergency or experiment. The record states which attributes might be affected, the time limit, the follow-up analysis due and who owns it.

## I. Failure modes

### Failure mode: Single-attribute optimization
- **Description:** A team improves one attribute, such as latency or cost, without examining the others it affects.
- **Root cause:** Narrow objectives and incentives, and reviews that ask only about the targeted attribute.
- **Warning signs:** Change descriptions mention one metric only; no security, privacy or reliability reviewer was involved in a change that touched data handling or redundancy.
- **Consequences:** Data exposure, outages or cost spikes traced back to a "successful" improvement.
- **Prevention:** Require a short multi-attribute impact note for significant changes and route them to affected attribute owners.
- **Detection:** Incident root causes that cite an earlier improvement; monitoring of traded-down attributes.
- **Recovery:** Roll back or adjust the change, perform the missing analysis and record the resulting trade-off.

### Failure mode: Gates treated as weights
- **Description:** A mandatory constraint is placed in a scoring model and outscored by other benefits.
- **Root cause:** A uniform decision tool applied without separating constraints from preferences.
- **Warning signs:** Legal, safety or mandatory security items appear as percentages in a decision matrix.
- **Consequences:** Legal breaches, unsafe products or control failures that the organization appears to have chosen deliberately.
- **Prevention:** Apply constraints as pass or fail filters before any scoring, with their owners confirming them.
- **Detection:** Review of decision matrices by compliance or risk functions.
- **Recovery:** Reverse the decision, report as required and redesign the decision tool.

### Failure mode: Post-hoc rationalization
- **Description:** Priorities and weights are adjusted after options are scored so that a preferred option wins.
- **Root cause:** The decision was made before the analysis, and the framework is used for justification.
- **Warning signs:** Weights agreed after scoring; scenarios added late that only one option satisfies; no option ever loses.
- **Consequences:** Trade-offs no stakeholder actually agreed to, and loss of trust in the process.
- **Prevention:** Agree priorities and weights before evaluating options and record them with a date.
- **Detection:** Comparison of weight history with scoring history; independent review of significant decisions.
- **Recovery:** Re-run the analysis with the original priorities and revisit the decision openly.

### Failure mode: Stale trade-off
- **Description:** A trade-off made under old conditions persists after those conditions change.
- **Root cause:** No revisit triggers and no monitoring of the attributes given up.
- **Warning signs:** Decision records years old in fast-changing areas; regulatory or traffic changes with no architecture review.
- **Consequences:** Accepted risks grow beyond what anyone would accept today.
- **Prevention:** Attach measurable revisit triggers to each record and assign an owner to watch them.
- **Detection:** Periodic review of decision records against current metrics and obligations.
- **Recovery:** Supersede the record with a fresh analysis and adjust the design.

## J. Verification and acceptance

- Which quality attributes were considered, and are the important ones expressed as measurable scenarios?
- Were hard constraints identified with owners and applied before any weighing?
- Were sensitivity and trade-off points identified for each option?
- Does the record state which attributes were favored, which were given up and by how much?
- Who accepted the residual risk, and do they have authority for it?
- Are the traded-down attributes monitored, and are revisit triggers defined?

**Evidence required:** the attribute list and scenarios, constraint list with owners, option analysis, decision record with accepted risks and approver, monitoring configuration for traded-down attributes, and revisit triggers.

**Accept when:**
- Every hard constraint is satisfied by the chosen option.
- Trade-offs are explicit, quantified where practical and accepted by the right owner.
- Priorities were set before options were scored.
- Monitoring exists for attributes that were traded down.

**Reject when:**
- A constraint was weighed rather than applied as a gate.
- Only the targeted attribute was assessed for a change that affects others.
- The decision record omits what was given up.
- Risk was accepted by someone without authority for that risk.

## K. Metrics and indicators

- **Trade-off record coverage:** share of significant design or configuration changes, as defined by the organization's change classification, that link to a decision record naming affected attributes. Measure by sampling changes each quarter.
  **Misuse risk:** Records written after the fact to satisfy the metric add no value; check that records predate implementation.
- **Unexamined-attribute incidents:** count of incidents whose root cause is an effect on an attribute not considered in the originating change. Measure from incident reviews with a dedicated root-cause tag.
  **Misuse risk:** Depends on honest root-cause analysis; a falling count may reflect weaker reviews rather than better decisions.
- **Revisit timeliness:** proportion of triggered revisits completed within the agreed period, measured from the decision register.
  **Misuse risk:** Triggers can be set so loosely that they never fire; review trigger quality as well.

**Limitations:** These indicators show whether trade-offs are being made visibly, not whether they were good ones. The quality of a trade-off can often be judged only after conditions change or incidents occur.

## L. Relationships with other principles

- [Minimum sufficient complexity](minimum-sufficient-complexity.md) selects the simplest design once quality priorities are settled.
- [Correctness before optimization](correctness-before-optimization.md) forbids trading correctness implicitly for efficiency.
- [Measure before optimizing](measure-before-optimizing.md) supplies evidence for the performance and cost side of trade-offs.
- [Privacy by minimization](privacy-by-minimization.md) constrains trade-offs that would expand data collection or retention.
- [Security at trust boundaries](security-at-trust-boundaries.md) defines enforcement points that performance or usability changes must not bypass.
- [Strategy requires tradeoffs](strategy-requires-tradeoffs.md) addresses business-level choices about where to compete, which set the context for system-level quality priorities.
- [Prefer reversible decisions under uncertainty](reversible-decisions.md) favors trade-offs that can be undone when evidence is weak.

**Precedence:**
1. Legal, safety, mandatory security and privacy obligations are gates and are never weighed against other attributes.
2. Agreed service-level objectives and contractual commitments come next and can be traded only with the counterparty's or owner's agreement.
3. Remaining attributes are weighed using priorities agreed before evaluation.
4. When evidence is weak, prefer the option that keeps the decision reversible.

**Distinction:** This principle concerns system and operational qualities in a given design. [Strategy requires tradeoffs](strategy-requires-tradeoffs.md) concerns which customers, markets and capabilities an organization chooses to pursue. Strategic choices set the priorities that this principle then applies to specific designs.

## M. Related E2 knowledge

- Skills: [architecture-engineering](../skills/architecture-engineering/SKILL.md), [engineering-decisions](../skills/engineering-decisions/SKILL.md), [requirements-engineering](../skills/requirements-engineering/SKILL.md), [threat-modeling](../skills/threat-modeling/SKILL.md), [privacy-engineering](../skills/privacy-engineering/SKILL.md), [reliability-engineering](../skills/reliability-engineering/SKILL.md), [cloud-cost-optimization](../skills/cloud-cost-optimization/SKILL.md).
- Skill references: [quality-attribute scenarios and trade-off analysis](../skills/architecture-engineering/references/quality-attribute-scenarios-and-tradeoffs.md); [decision tools](../skills/engineering-decisions/references/decision-tools.md) for gated weighted matrices; [SLOs, error budgets and overload](../skills/reliability-engineering/references/slo-error-budgets-overload.md); [data inventory, minimisation and retention](../skills/privacy-engineering/references/data-inventory-minimisation-retention.md).
- Workflows: [service-design-to-operation](../workflows/service-design-to-operation.json) for service-level and operational trade-offs; [requirement-to-verified-delivery](../workflows/requirement-to-verified-delivery.json) for quantified non-functional requirements.
- Sectors: [healthcare provider](../sectors/healthcare-provider/README.md) for confidentiality against availability of clinical information.
- Scenarios: `PRN-quality-attributes-conflict-01`, `PRN-quality-attributes-conflict-02`, `PRN-quality-attributes-conflict-03`.

## N. Evidence and references

- **normative-standard** (source: iso-25010) - A product quality model with named characteristics that serves as a checklist so no relevant attribute is overlooked - Defines characteristics, not their relative priority in any system.
- **professional-guidance** (source: sei-atam) - Architecture evaluation that identifies sensitivity points, trade-off points, risks and non-risks against prioritized quality-attribute scenarios - A method to be tailored to system scale and stakeholders.
- **vendor-recommendation** (source: aws-well-architected) - Reviewing designs across pillars including reliability, security, performance efficiency and cost optimization, and making deliberate trade-offs such as relaxing consistency or adding caching - Provider framework; its examples assume one cloud's services.
- **vendor-recommendation** (source: google-sre-book) - Error budgets as an agreed mechanism for balancing reliability against the pace of change - Practice from one large operator; adapt to service criticality.
- **professional-guidance** (source: kleppmann-ddia) - The trade-offs between consistency, availability and latency in replicated data systems - Technology details evolve; use with current system documentation.
- **professional-guidance** (source: nygard-adr) - Short decision records capturing context, decision and consequences so trade-offs remain visible - Lightweight practitioner format that organizations adapt.
- **e2-recommendation** - The separation of gates from tradeable attributes, the conflict table, the precedence order, the failure modes and the metrics are E2's own reasoning built on the sources above and are not an external requirement.
