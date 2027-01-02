# Minimum sufficient complexity

## A. Principle definition

**Definition:** Choose the least complex design, process or structure that satisfies the complete set of requirements, including quality constraints, obligations and evidence-backed near-term change. Complexity is judged over the whole lifecycle - how hard the result is to understand, operate, secure, change and retire - not by line count, file count or up-front effort.

**Requires:**
- An explicit requirement set that separates mandatory needs from preferences and speculation.
- A simplest viable baseline that could meet the mandatory needs, used as the reference point.
- A concrete justification, tied to a present need or evidence-backed expected change, for every mechanism added beyond that baseline: abstraction, dependency, service, cache, queue, configuration option, workflow stage or agent loop.
- A comparison of options by total lifecycle complexity, including operations, security surface, cognitive load and migration cost.
- A record of capabilities deliberately deferred, with the trigger that would justify adding them.

**Prohibits or discourages:**
- Speculative generality: extension points, plug-in systems or configuration for needs nobody has evidenced.
- Duplicate mechanisms that solve the same problem in two ways.
- Indirections with a single implementation and no planned second one.
- Distributing a system across services, queues or agents before a requirement demands it.
- Removing essential complexity such as validation, error handling, security controls, observability or tests to make something look simpler.

**Boundaries:** This principle selects among designs that all meet the requirements; it does not decide how competing quality attributes are weighted, which is the job of [Quality attributes can conflict](quality-attributes-conflict.md). Complexity that is essential to the problem, for example regulatory controls or redundancy required for an availability target, stays.

**Does not mean:**
- Fewest lines of code or fewest documents.
- No abstractions; a deep abstraction that hides a hard decision behind a small interface reduces complexity.
- Ignoring change that is already contracted, scheduled or strongly evidenced.
- Rebuilding mature libraries or services by hand to avoid a dependency.
- Choosing the cheapest option today when it carries higher lifecycle cost.

## B. Rationale and foundations

Complexity is what makes a system hard to understand and hard to change safely. It shows up as dependencies between parts, as knowledge that must be held in mind to make a change, and as obscure behavior that surprises maintainers. Each added mechanism contributes to it permanently: it must be learned, configured, patched, monitored, secured, tested and eventually migrated or removed. Practitioner design literature argues that the best defense is modules with simple interfaces hiding substantial functionality, and that shallow layers which merely pass work along increase complexity without hiding anything. Foundational work on modular decomposition shows that good structure comes from hiding design decisions likely to change, which gives a test for when an abstraction earns its place: it hides a real, changeable decision.

Code review guidance from large engineering organizations warns specifically against over-engineering, meaning code made more generic than needed or functionality added before it is required, and encourages solving the problem known to exist now. The "you aren't gonna need it" practice reaches the same conclusion from the cost side: presumptive features cost effort to build, delay what is needed, carry a maintenance burden and are often wrong when the real need arrives.

Ignoring the principle has short-term costs: slower delivery, more defects at the seams between unnecessary parts, larger attack surface and operational toil on day one. Long-term costs include maintenance drag, knowledge concentrated in the few people who understand the machinery, expensive migrations off unused frameworks and rising cloud or license bills. The opposite error carries its own risk. Stripping out essential validation or controls, or ignoring a change that is already contracted, produces systems that are simple on paper but fragile in production and expensive to rework.

## C. Scope and applicability

**Applies:** Software architecture and code; infrastructure and platform choices; dependency selection; data models; AI agent and workflow design, such as a single prompt versus a tool-using agent versus several cooperating agents; business processes and approval chains; policies and forms; financial models; contract structures; and organizational designs where layers or roles are added.

**Does not apply:** Mechanisms mandated by law, regulation, contract or safety analysis, such as segregation of duties, redundant channels in safety functions or retention controls; those are requirements, so the principle only governs how simply they are implemented.

**High-risk contexts:** Simplification that removes controls in payments, financial reporting or access management; consolidation of systems holding regulated data; simplifying safety-related logic; and merging approval steps that implement segregation of duties.

**Requires qualified human judgment:**
- Deciding whether expected change is evidenced strongly enough to design for now.
- Classifying a control or redundancy as essential or accidental in regulated, financial or safety contexts.
- Accepting the risk of a deferred capability whose absence could have significant customer or legal consequences.

## D. Preconditions and required context

- The mandatory requirements and quality constraints are written down and distinguished from preferences.
- The team knows the existing system and its conventions, so a "simple" new mechanism does not duplicate an existing one.
- Evidence about expected change is available: roadmap commitments, signed contracts, observed change frequency in similar areas.
- Operational realities are known: who runs the system, on-call capacity, platform standards and existing tooling.
- Someone with authority can approve deferring a capability and owns its revisit trigger.

## E. Decision framework

1. List mandatory requirements, quality constraints and obligations; separate them from preferences and from speculative future needs.
2. Sketch the simplest viable baseline that could meet the mandatory set, typically using existing platforms, the standard library and synchronous, in-process calls.
3. Enumerate every mechanism proposed beyond the baseline and write a one-line justification naming the concrete need and its evidence.
4. Reject mechanisms without a present or evidence-backed need; record each rejection with its revisit trigger.
5. Compare remaining options on lifecycle complexity: code, runtime components, operational load, security surface, cognitive load, migration and retirement.
6. Check that the chosen option still meets correctness, security, reliability, performance and maintainability requirements; keep essential validation, error handling, observability and tests.
7. Where existing accidental complexity is found, plan its removal in small, behavior-preserving steps.
8. Record the decision, deferred capabilities, triggers and owners.

| Proposed mechanism | Question to answer | Usually sufficient instead | Keep it when |
| --- | --- | --- | --- |
| New service | Which requirement needs independent deployment or scaling? | Module in the existing deployable | Separate ownership, scaling or isolation needs are evidenced |
| Cache | Which measured latency or cost problem does it solve? | Query or index fix | Measured gain is large and staleness rules are agreed |
| Message queue | Which requirement needs asynchronous decoupling? | Direct call with timeout and retry | Load leveling or durable hand-off is required |
| Interface with one implementation | What changeable decision does it hide? | Concrete class | A second implementation is committed or a test seam is needed |
| Configuration option | Who will change it and when? | A constant | Operators must change it without a release |
| Multi-agent workflow | Which subtask needs a separate context or tool set? | One agent or a fixed prompt chain | Independent subtasks exceed one context or need isolation |
| Extra approval step | Which risk does it control that existing steps miss? | Existing approver with clearer criteria | A distinct control objective or segregation duty requires it |

**Escalate when:** simplification would remove or weaken a control, safety function or legal obligation; evidence about future change is disputed and the choice is hard to reverse; consolidation affects regulated data; or teams disagree about whether a mechanism is essential.

**Record:** baseline considered, mechanisms proposed and their justifications, rejections with revisit triggers, lifecycle comparison, essential complexity retained and why, deferred capabilities with owners and triggers.

## F. Implementation and execution guidance

- **Responsibilities:** The designer proposes the baseline and justifies each addition. The reviewer challenges unjustified mechanisms and equally challenges removals of essential checks. The product or process owner confirms which future needs are real commitments.
- **Documentation:** Keep justifications short and close to the decision, for example in a decision record or design note. Each deferred capability gets an entry with its trigger, so deferral is visible rather than forgotten.
- **Review and approval:** Design and code reviews ask of every new mechanism which requirement it serves and what would break without it. Removal of a control, redundancy or validation in high-risk contexts needs sign-off from the control owner or domain expert.
- **Monitoring:** Watch revisit triggers such as tenant count, change frequency, latency or team size, and review the deferred list at planning cadence. Track hotspots where change is frequent and complexity is high, because that is where simplification pays first.
- **Agent execution:** An AI agent designing a solution starts from the simplest working approach, adds tools, loops or sub-agents only when a concrete subtask needs them, and explains each added component in its report.
- **Removing complexity:** Delete unused paths, flags and dependencies in separate, tested changes so that simplification does not mix with behavior changes.

## G. Real-world examples

**Correct application:** A team building an internal expense-approval tool for 300 users chooses a single deployable with the company's existing relational database instead of the proposed event-driven microservices. They record that a separate notification service will be revisited if approval volume exceeds ten thousand a day or a second consuming system appears, and ship in five weeks.

**Incorrect application:** An AI engineering team builds a five-agent orchestration with a planner, researcher, writer, critic and formatter to summarize single support tickets of under two pages. Each run makes a dozen model calls, takes forty seconds and fails unpredictably when agents disagree. A single well-structured prompt with a validation step produced equivalent summaries in four seconds during a later comparison.

**Borderline situation:** A mid-sized company's purchasing policy has four approval tiers. The finance director proposes collapsing them to two. Two tiers cover nearly all spend safely, but the third tier is where the board's delegated authority limit is enforced. Whether that control can be absorbed into the second tier without breaking the delegation framework needs governance review rather than an operational call.

**High-risk situation:** A payments team proposes removing a "redundant" server-side amount validation because the client already validates. The server check is the only defense against tampered requests and is part of the fraud control set. Removing it would simplify code while creating a direct path to financial loss, so the security owner rejects the change and the duplicate client check is the one simplified instead.

**Conflicting principles:** A small service has no structured logging, tracing or health checks because the team wants to keep it minimal. [Operability is part of design](operability-is-part-of-design.md) requires enough telemetry to detect and diagnose failure. The resolution is to treat observability as essential complexity and add it using the platform's standard library, avoiding a bespoke telemetry pipeline.

**Harmful mechanical application:** A software vendor signs a contract requiring multi-currency invoicing within six months, yet the engineering lead refuses to model currency in the billing schema because "we don't need it yet". Three months later the team must migrate millions of invoice records under deadline. The need was contractual, not speculative, so designing for it was the sufficient option.

## H. Trade-offs and limitations

**Benefits:** Faster delivery, fewer moving parts to fail, smaller attack surface, lower operating cost and systems that more people can safely change. Explicit deferral makes future decisions deliberate rather than accidental.

**Costs:** Justifying each mechanism takes design time and can feel slow to teams used to adopting familiar frameworks by default. Some deferred capabilities will be needed and will cost more to add later than they would have up front. Judging lifecycle complexity requires experience that juniors and agents may lack.

**Overapplication:** Refusing abstractions that hide a real and changing decision; ignoring contracted or scheduled needs; reinventing well-supported libraries to avoid a dependency; removing tests, validation or monitoring as "complexity"; or flattening organizational structures in ways that remove necessary accountability.

**Justified exceptions:** Platform standards that require a particular framework or pattern for consistency across many teams; regulatory or safety mechanisms; strongly evidenced near-term scale; and cases where the simple option is a one-way door while a slightly more complex one keeps options open.

**Exception approval and record:** The architecture or design owner approves adding a mechanism without a present need, and the record names the evidence or standard relied on, the cost accepted and the date or trigger for reviewing whether the mechanism earned its place.

## I. Failure modes

### Failure mode: Speculative generality
- **Description:** Mechanisms are built for imagined future needs that never arrive or arrive in a different shape.
- **Root cause:** Enthusiasm for architecture, fear of rework and the absence of a written justification step.
- **Warning signs:** Interfaces with one implementation, unused configuration flags, plug-in systems with no plug-ins, design documents dominated by "in the future we might".
- **Consequences:** Slower delivery, more code paths to test and secure, and a harder time accommodating the real need when it appears.
- **Prevention:** Require a justification and evidence for each mechanism; record deferred capabilities with triggers instead of building them.
- **Detection:** Review for unused extension points and configuration; dead-code and dependency analysis.
- **Recovery:** Remove unused mechanisms in small, tested steps and keep a record of what was removed and why.

### Failure mode: False simplicity
- **Description:** Essential checks, controls or telemetry are removed so a design looks lean.
- **Root cause:** Confusing size with complexity, and optimizing for an appearance of minimalism.
- **Warning signs:** Pull requests that delete validation, error handling or logging under a "simplify" label; designs with no failure handling.
- **Consequences:** Security holes, silent data corruption, undiagnosable incidents and control failures.
- **Prevention:** Classify each removed element as essential or accidental before deletion; route control removals to the control owner.
- **Detection:** Security review, control testing and incident analysis that trace back to removed checks.
- **Recovery:** Restore the essential element, add a test that fails without it and record it as essential.

### Failure mode: Complexity displaced rather than removed
- **Description:** A design is simpler for its builders because complexity has moved to operators, users, other teams or manual workarounds.
- **Root cause:** Judging complexity only from the builder's viewpoint.
- **Warning signs:** Runbooks growing while code shrinks; users maintaining spreadsheets to bridge gaps; other teams adding adapters.
- **Consequences:** Total cost rises, toil increases and errors move to places with weaker controls.
- **Prevention:** Include operations, users and neighboring teams in the lifecycle complexity comparison.
- **Detection:** Toil and support metrics, workaround inventories and feedback from consuming teams.
- **Recovery:** Pull the displaced work back into the design where it can be automated and tested once.

### Failure mode: Distribution without need
- **Description:** A system is split into services, queues or agents whose separation no requirement demands.
- **Root cause:** Following industry fashion or organizational aspiration rather than current scale and ownership.
- **Warning signs:** Services always deployed together, chatty synchronous calls between them, one team owning all of them.
- **Consequences:** Network failures, consistency problems and deployment coordination that a single deployable would not have had.
- **Prevention:** Start from a modular single deployable and split only when independent scaling, isolation or ownership is evidenced.
- **Detection:** Coupling analysis of deployments and call graphs; incident reviews citing inter-service failures.
- **Recovery:** Merge co-deployed services behind module boundaries and keep the boundaries for a future split if it is ever needed.

## J. Verification and acceptance

- What was the simplest viable baseline, and why was it insufficient where the design departs from it?
- Does every added mechanism have a written justification tied to a present or evidenced need?
- Were essential validation, error handling, security controls, observability and tests retained?
- Was complexity compared over the lifecycle, including operators, users and neighboring teams?
- Are deferred capabilities recorded with triggers and owners?
- Did anyone with control or domain authority review any removal of controls?

**Evidence required:** the requirement set, the baseline sketch, the mechanism justification list, the lifecycle comparison, the record of rejected and deferred mechanisms, and review sign-off for control-related changes.

**Accept when:**
- Each mechanism beyond the baseline maps to a requirement or evidenced change.
- No essential safeguard was removed or weakened.
- Deferred capabilities have explicit triggers and owners.
- The lifecycle comparison shows the chosen option is no more complex than needed.

**Reject when:**
- Mechanisms are justified only by possible future needs without evidence.
- Simplification removed a control, validation or telemetry without owner approval.
- Contracted or scheduled needs were ignored in the name of simplicity.
- Complexity was shifted to other teams or users without being counted.

## K. Metrics and indicators

- **Unjustified mechanism count:** number of services, dependencies, configuration options and extension points without a recorded justification, found by sampling designs or by an inventory review. Track the trend per system.
  **Misuse risk:** Teams can write token justifications; reviewers must test whether the cited need is real.
- **Hotspot complexity:** change frequency multiplied by a complexity measure for each module, measured from version control history and static analysis. High values indicate where simplification pays most.
  **Misuse risk:** Complexity metrics capture code structure, not operational or cognitive complexity; never use them as targets for individuals.
- **Dependency and component trend:** count of direct dependencies, deployable units and runtime components over time, from manifests and deployment inventories.
  **Misuse risk:** A falling count can mean useful libraries were replaced by fragile hand-written code; read it with defect and incident data.

**Limitations:** Complexity is partly cognitive and contextual, so no metric captures it fully; a design familiar to one team may be opaque to another. Use the metrics to direct review attention, not to declare a design simple or complex.

## L. Relationships with other principles

- [Quality attributes can conflict](quality-attributes-conflict.md) decides which quality trade-offs are acceptable; this principle chooses the simplest design that honors them.
- [Operability is part of design](operability-is-part-of-design.md) defines operational capabilities that count as essential complexity.
- [Prefer reversible decisions under uncertainty](reversible-decisions.md) can justify slightly more structure when it keeps a future option open.
- [Context before change](context-before-change.md) prevents "simple" additions that duplicate existing mechanisms.
- [Measure before optimizing](measure-before-optimizing.md) supplies the evidence that a cache or concurrency layer is worth its complexity.
- [Correctness before optimization](correctness-before-optimization.md) keeps simplification from changing required behavior.

**Precedence:**
1. Mandatory requirements, legal obligations, safety functions and security controls are never removed to reduce complexity.
2. Contracted or scheduled needs count as present needs.
3. Between options that meet all requirements, the one with lower lifecycle complexity wins unless reversibility argues otherwise and the reason is recorded.
4. Platform standards take precedence over local simplicity when consistency across teams reduces total complexity.

**Distinction:** This principle is often confused with performance or quality trade-off principles. It does not rank quality attributes; it asks whether each mechanism is needed to meet the attributes already prioritized. It is also distinct from refactoring: simplification of existing systems is one application, but the principle applies first at design time.

## M. Related E2 knowledge

- Skills: [simplicity-engineering](../skills/simplicity-engineering/SKILL.md), [software-design](../skills/software-design/SKILL.md), [architecture-engineering](../skills/architecture-engineering/SKILL.md), [engineering-decisions](../skills/engineering-decisions/SKILL.md), [dependency-engineering](../skills/dependency-engineering/SKILL.md), [technical-debt-management](../skills/technical-debt-management/SKILL.md), [agent-engineering](../skills/agent-engineering/SKILL.md).
- Skill references: [complexity budget and justification](../skills/simplicity-engineering/references/complexity-budget-and-justification.md) for the lifecycle scoring sheet; [coupling, cohesion and metrics](../skills/software-design/references/coupling-cohesion-and-metrics.md); [debt assessment playbook](../skills/technical-debt-management/references/debt-assessment-playbook.md) for hotspot analysis.
- Workflows: [requirement-to-verified-delivery](../workflows/requirement-to-verified-delivery.json) for design within explicit requirements; [service-design-to-operation](../workflows/service-design-to-operation.json) for operational complexity.
- Sectors: [software and SaaS](../sectors/software-saas/README.md) for service decomposition and platform choices.
- Scenarios: `PRN-minimum-sufficient-complexity-01`, `PRN-minimum-sufficient-complexity-02`, `PRN-minimum-sufficient-complexity-03`.

## N. Evidence and references

- **professional-guidance** (source: ousterhout-software-design) - Complexity as what makes systems hard to understand and modify, and deep modules with simple interfaces as a primary way to reduce it - Expert design perspective, not a formal standard or empirical law.
- **empirical-research** (source: parnas-modularity) - Decomposing systems around design decisions likely to change, which gives the test for when an abstraction is justified - Foundational paper; its examples do not make every decomposition optimal.
- **vendor-recommendation** (source: google-engineering-practices) - Code review guidance that flags over-engineering and favors solving the problem known to exist now over speculated future problems - One organization's review practice; adapt to local risk and review culture.
- **professional-guidance** (source: fowler-refactoring) - The "you aren't gonna need it" practice and the speculative-generality code smell, both warning against presumptive features - Smells are prompts for investigation, not proof of defects.
- **normative-standard** (source: iso-25010) - Maintainability, including modularity, analysability and modifiability, as a product quality characteristic that complexity directly erodes - Defines characteristics, not how simple a design must be.
- **e2-recommendation** - The lifecycle definition of complexity, the mechanism table, the treatment of contracted needs as present needs, the failure modes and the metrics are E2's own reasoning and are not an external requirement.
