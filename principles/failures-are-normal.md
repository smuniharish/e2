# Failures are normal

## A. Principle definition

**Definition:** Treat partial failure, slowness, duplication, overload, cancellation and loss of a dependency as expected operating conditions, and design every component, process and plan so that it behaves predictably and recovers safely when those conditions occur.

**Requires:** An explicit failure model for the system or process; bounded timeouts, retries, queues and resource use; idempotent or deduplicated effects wherever work can be repeated; defined degraded behavior; recovery procedures that have actually been exercised; and learning from failures without blame.

**Prohibits or discourages:** Unbounded retries and queues; calls without deadlines; designs whose correctness depends on every dependency being up; recovery plans that have never been run; treating each failure as an exceptional surprise rather than an input to design; and hiding failures from callers or users.

**Boundaries:** The principle covers how a system or organization behaves when parts of it fail. It does not decide how much reliability is worth buying; that is a business choice expressed through objectives, error budgets and risk appetite. Safety-critical hazards are governed by their own standards and analyses, which this principle supports but does not replace.

**Does not mean:** Failure is acceptable, outages are inevitable and need not be prevented, every component needs redundancy, or every conceivable fault deserves engineering effort. It means the likely and the high-impact failures are designed for on purpose, and the rest are consciously accepted.

## B. Rationale and foundations

Any system made of networks, processes, disks, people and suppliers will see some of those parts misbehave in the course of ordinary operation. Messages arrive late, twice or never; a process pauses for garbage collection; a supplier misses a delivery; an approver is on leave. Distributed-systems literature distinguishes a fault (one component deviating) from a failure (the whole service stopping), and the engineering goal is to stop faults from turning into failures. Production experience published by large operators shows the same pattern from the other side: outages are frequently caused not by the first fault but by the system's reaction to it, such as retries multiplying load, queues growing until latency is useless, or health checks removing every instance at once.

Ignoring the principle has short-term risks. A single slow dependency can exhaust threads or connection pools and take down unrelated features. A retried payment request without an idempotency key can charge a customer twice. An agent that re-runs a tool call after a timeout can create duplicate tickets, emails or orders. Users discover outages before operators do because nobody defined what failure looks like.

The long-term risks are larger. Organizations that never exercise recovery accumulate backups that cannot be restored, failover that loses writes, and runbooks that describe systems that no longer exist. Teams learn to fear change, which slows delivery and makes each eventual change bigger and riskier. When failures are treated as individual blame events, people hide near-misses, so the organization loses the cheapest source of reliability evidence it has. Contractual service levels, regulatory resilience expectations and customer trust then fail together, usually during the incident that was most predictable in hindsight.

Designing for failure is also cheaper earlier. A deadline, an idempotency key or a bounded queue costs little at design time and a great deal to retrofit once callers depend on unbounded behavior.

## C. Scope and applicability

**Applies:** Networked software, data pipelines, AI agents that call tools or other agents, infrastructure and platforms, business processes with external dependencies (suppliers, payment providers, approvers), finance operations such as payment runs and period close, and continuity planning for sites and people.

**Does not apply:** Purely local, disposable computations where a crash is harmless and rerunning is trivial; throwaway prototypes explicitly labeled as such; and decisions about whether a service should exist at all. It also does not apply as a reason to add resilience machinery to a component whose failure has no material effect.

**High-risk contexts:** Money movement and ledger posting; medical, industrial and vehicle control; identity and access systems whose failure locks people out or lets them in; autonomous agents with write access to production or external parties; multi-region data replication; and any process where a duplicate or lost action cannot be cleanly undone.

**Requires qualified human judgment:** Setting recovery time and recovery point objectives; accepting residual failure risk for safety, financial or legal exposure; choosing between availability and consistency for operations with business invariants; deciding whether a degraded mode is acceptable to users or regulators; and approving fault injection in production.

## D. Preconditions and required context

- A list of critical user journeys or business outcomes, with who is harmed and how when each fails.
- A dependency map covering services, data stores, third parties, people and sites, with each dependency's own objectives and limits where known.
- The business invariants that must hold under failure, for example "a customer is charged at most once" or "no payment leaves without dual approval".
- Recovery objectives (how long an outage and how much data loss are tolerable) agreed by an accountable owner, or an explicit note that they are not yet set.
- Current incident and near-miss history, including what was learned and what was never followed up.
- Observability sufficient to tell a slow dependency from a dead one and a duplicate from a new request.
- Authority and safe environments for testing failure paths, and the limits of that authority.

## E. Decision framework

1. Name the outcome at risk and its invariants; write what "failed" means for users and for the business, not only for the component.
2. Build the failure model: for each dependency, list ways it can fail (down, slow, wrong, duplicated, reordered, partitioned, overloaded) and which of those are plausible at this scale.
3. Rate each failure by likelihood, user and business impact, and detectability; keep only those that are material or high-impact for design work, and record the rest as accepted.
4. For each material failure, choose the response: fail fast with a clear error, retry within a budget, degrade, queue with a bound, compensate, or stop and escalate to a person.
5. Make repeated work safe: assign operation identifiers at the origin and deduplicate at the effect, or prove the operation is naturally idempotent.
6. Bound everything that can grow: deadlines on every call, capped retries with backoff and jitter, maximum queue sizes and ages, concurrency limits and memory ceilings.
7. Define detection: the signal that shows each failure, who is alerted and how quickly, and what the runbook says to do.
8. Exercise the failure path in a controlled setting (test, staging, game day or tabletop) and compare observed behavior with the design; fix gaps before relying on it.
9. Decide residual risk with the accountable owner and set review triggers such as incidents, dependency changes or traffic growth.

```text
Dependency fails or slows
|-- Is the operation safe to repeat (idempotent or deduplicated)?
|   |-- No  -> do not retry automatically; fail clearly, record, escalate or compensate
|   `-- Yes -> is the error transient and is retry budget available?
|       |-- No  -> fail fast or serve degraded result; open circuit if persistent
|       `-- Yes -> retry once or twice at one layer, backoff with jitter, within caller deadline
|-- Can users be served a reduced but honest result?
|   |-- Yes -> degrade, label the result as partial, alert on degraded-mode duration
|   `-- No  -> return explicit error with retry guidance; protect remaining capacity
`-- Is an invariant (money, safety, access, legal record) at risk?
    `-- Yes -> stop automated action, preserve state, escalate to the accountable human
```

**Escalate when:** a failure could breach a financial, safety, legal or privacy invariant; recovery objectives cannot be met by the proposed design; a retry or failover could duplicate an irreversible external action; testing a failure path would need production fault injection; or two owners disagree on whether a degraded mode is acceptable.

**Record:** the failure model, the chosen response per material failure with rationale, bounds and their values, accepted risks with the approving owner, test evidence of each exercised failure path, and the review triggers.

## F. Implementation and execution guidance

- **Responsibilities:** The service or process owner owns the failure model and accepted risks; engineers own bounded call discipline and idempotency in code; operators own runbooks and recovery drills; the business owner approves recovery objectives and degraded modes that users will see.
- **Documentation:** Keep the failure model next to the design, list each dependency with timeout, retry policy and fallback, and link every page-worthy alert to a runbook that has been followed at least once by someone other than its author.
- **Review and approval:** Design reviews ask "what happens when this call is slow, fails, or succeeds twice?" for each new dependency; launch reviews treat an untested rollback, restore or failover as an open gap rather than a footnote.
- **Monitoring:** Measure retries and retry-budget exhaustion, queue depth and age, circuit-breaker state, duplicate detections, degraded-mode time and invariant violations, and alert on user-visible effects rather than on every internal fault.
- **Learning:** Run blameless reviews for incidents and significant near-misses, track corrective actions to closure, and feed new failure classes back into the failure model.
- **Agents:** For AI agents, give each tool call a timeout and a maximum attempt count, require idempotency keys for write tools, and make the agent stop and report rather than improvise when a write outcome is unknown.

## G. Real-world examples

**Correct application:** A checkout service calls a payment provider that occasionally times out. The team generates an idempotency key when the customer presses "Pay", sends it on every attempt, retries once with jitter inside the user's deadline, and reconciles unknown outcomes from the provider's webhook. During a provider brownout customers see a clear "still processing" state and nobody is charged twice.

**Incorrect application:** An AI coding agent is told to open issues for each failing test. When the issue tracker API returns timeouts, the agent retries every call five times with no backoff and no deduplication. The tracker had actually accepted most requests, so the repository ends up with several hundred duplicate issues and the API token is rate-limited for the rest of the day.

**Borderline situation:** A finance team runs a monthly supplier payment batch through the bank's file interface. Adding automatic resubmission would reduce manual effort, but the bank's acknowledgement can lag by hours. The team keeps manual resubmission, adds a batch reference the bank rejects as a duplicate, and documents that automated retry is deferred until the bank confirms duplicate detection.

**High-risk situation:** A hospital medication-dispensing system depends on a central formulary service. Designing for failure here means a locally cached, signed formulary with a visible staleness indicator, a defined downtime procedure on paper, and periodic drills with pharmacy staff. Whether stale data may be used, and for how long, is a clinical safety decision, not an engineering default.

**Conflicting principles:** A security team wants every request to a sensitive admin API rejected when the authorization service is unreachable, while the operations team wants cached decisions so outages do not block incident response. Both concerns are valid; the resolution fails closed for privilege changes, allows short-lived cached read access with logging, and records the trade-off with the security owner.

**Harmful mechanical application:** A small internal reporting tool used weekly by three analysts is forced through the full resilience checklist: multi-region failover, circuit breakers and chaos experiments. The work consumes a quarter of the team's capacity, adds moving parts that themselves fail, and delays a privacy fix on a customer-facing system that carried far more real risk.

## H. Trade-offs and limitations

**Benefits:** Smaller blast radius when parts fail, predictable behavior under overload, fewer duplicate or lost transactions, faster and calmer recovery, and the confidence to change systems more often because failure paths are known.

**Costs:** Extra design effort, idempotency storage, more complex code paths that themselves need testing, redundancy spend, operator time for drills, and degraded modes that product teams must design and explain to users.

**Overapplication:** Building redundancy for components whose failure has no material effect; adding retries at every layer so they multiply; introducing coordination services or multi-region topologies whose own failure modes exceed the ones they remove; and running chaos experiments without a hypothesis or a stop condition.

**Justified exceptions:** Disposable batch jobs that can simply be rerun; prototypes and spikes with no users; components whose failure is already contained by a higher-level mechanism; and cases where a regulator or safety analysis prescribes a specific fail-stop behavior that differs from the generic guidance here.

**Exception approval and record:** The accountable service or process owner approves exceptions, stating which failure classes are accepted, the expected impact, the review date and the condition that would reopen the decision. Exceptions affecting money, safety, access or legal records also need approval from the relevant risk or domain owner.

## I. Failure modes

### Failure mode: Retry amplification

- **Description:** Retries at several layers multiply load on an already struggling dependency until the whole call chain collapses.
- **Root cause:** Each team added "helpful" retries independently, with no budget and no awareness of retries elsewhere in the path.
- **Warning signs:** Request rate to a dependency rises sharply when its error rate rises; retry counters are absent from dashboards; client libraries default to several attempts.
- **Consequences:** A brief, local fault becomes a prolonged, system-wide outage, and recovery is slowed because restored capacity is immediately consumed by queued retries.
- **Prevention:** Retry at one layer only, cap attempts, use exponential backoff with jitter, enforce a retry budget and honor server back-off signals.
- **Detection:** Compare upstream request volume to user request volume; alert when the ratio exceeds the agreed retry budget.
- **Recovery:** Shed load at the edge, disable retries via configuration, open circuit breakers, then restore traffic gradually.

### Failure mode: Untested recovery

- **Description:** Backups, failover and runbooks exist on paper but have never been executed end to end in conditions resembling a real incident.
- **Root cause:** Recovery work is invisible until needed, competes with feature work, and is assumed to work because the tooling reports success.
- **Warning signs:** No dated restore or failover evidence; runbooks reference retired hosts or people; recovery times are estimates rather than measurements.
- **Consequences:** Data loss beyond the recovery point objective, outages far beyond the recovery time objective, and contractual or regulatory breaches discovered during the worst possible moment.
- **Prevention:** Schedule restore tests and failover drills proportionate to criticality, time them against objectives, and treat an unexercised path as an open risk.
- **Detection:** Audit the age of the last successful drill for each critical system; review drill reports for steps that required improvisation.
- **Recovery:** Freeze risky changes, run an emergency restore test, correct the runbook from what actually happened, and report the exposure to the accountable owner.

### Failure mode: Duplicate irreversible effects

- **Description:** An operation whose outcome was unknown is repeated, and an external effect such as a payment, email, shipment or account change happens twice.
- **Root cause:** Timeouts were treated as failures, and operations lacked identifiers that let the receiving side detect repeats.
- **Warning signs:** Customer complaints about double charges or duplicate messages; reconciliation differences; write APIs without idempotency keys; agents or jobs that restart from the beginning after a crash.
- **Consequences:** Financial loss, refunds and chargebacks, customer harm, regulatory reporting, and erosion of trust in automation.
- **Prevention:** Generate idempotency keys at the origin, deduplicate at the effect, persist progress so restarts resume rather than repeat, and query status before retrying unknown outcomes.
- **Detection:** Reconcile effects against intents daily; count deduplicated requests and alert on duplicates that reached the effect.
- **Recovery:** Stop the job, reconcile affected records, reverse or compensate duplicates with customer communication, and add deduplication before resuming.

### Failure mode: Resilience theater

- **Description:** Teams invest in visible resilience artifacts such as multi-region diagrams and chaos tooling while the common, likely failures remain unhandled.
- **Root cause:** Effort is driven by checklists or prestige rather than by the failure model and incident history.
- **Warning signs:** Sophisticated failover exists but calls still lack timeouts; chaos experiments have no hypotheses; incident reviews keep naming the same mundane causes.
- **Consequences:** Cost and complexity rise while reliability does not, and the extra machinery introduces new correlated failures.
- **Prevention:** Prioritize from incident data and likelihood, fix basic call discipline first, and require a hypothesis and abort condition for every experiment.
- **Detection:** Compare the causes of recent incidents with the controls that were recently funded.
- **Recovery:** Re-baseline the failure model, retire machinery that does not address material risks, and redirect effort to the top recurring causes.

## J. Verification and acceptance

- Does every remote call or external action have a deadline, a bounded retry policy and a defined behavior on unknown outcome?
- Are write operations idempotent or deduplicated, and has a forced duplicate been shown to have no second effect?
- Are queues, concurrency and memory bounded, and is behavior at 1.5 to 2 times expected load known from a test?
- Has each critical recovery path (rollback, restore, failover, manual fallback) been exercised and timed against its objective?
- Do alerts fire on user-visible failure, and does each link to a runbook that has been used?
- Were accepted failure risks approved by the accountable owner and given review triggers?

**Evidence required:** The failure model; call-discipline settings per dependency; test or drill records with dates, measured recovery times and deviations; duplicate-injection test results; alert definitions with runbook links; and the risk acceptance record.

**Accept when:**
- Material failures each have a designed and tested response.
- Retry, queue and resource bounds are configured and observable.
- Recovery evidence is recent and meets agreed objectives, or the gap is accepted in writing.

**Reject when:**
- Any write path can duplicate an irreversible external effect.
- Recovery is asserted but has never been exercised.
- Retries are unbounded or stacked across layers without a budget.
- Failure risk to money, safety, access or legal records was accepted without the owner.

## K. Metrics and indicators

- **Retry amplification ratio:** requests sent to a dependency divided by requests that needed it, measured per window from client telemetry. **Misuse risk:** a low ratio can hide failures that were swallowed rather than retried; read it alongside error rates.
- **Recovery drill currency and accuracy:** share of critical systems with a successful restore or failover drill within the agreed interval, and measured recovery time versus objective. **Misuse risk:** drills scripted to pass prove little; include unannounced elements and record improvisation.
- **Duplicate effect rate:** duplicate payments, messages or records reaching the effect per million operations, from reconciliation. **Misuse risk:** depends on reconciliation coverage; zero may mean nobody looked.
- **Repeat-cause rate:** share of incidents whose contributing cause matches a previous incident's open or closed action. **Misuse risk:** cause taxonomies can be gamed by relabeling.

**Limitations:** These measures show whether known failure paths are handled; they cannot prove resilience against failure classes nobody has modeled. Small services may have too few incidents for meaningful rates, in which case drill evidence and design review findings are better indicators.

## L. Relationships with other principles

- [Operability is part of design](operability-is-part-of-design.md) provides the telemetry, runbooks and ownership that turn designed failure handling into actual recovery.
- [Prefer reversible decisions under uncertainty](reversible-decisions.md) supplies rollback and staged exposure, which limit the damage of failures introduced by change.
- [Minimum sufficient complexity](minimum-sufficient-complexity.md) restrains resilience machinery that would add more failure modes than it removes.
- [Test risk, not lines](test-risk-not-lines.md) directs testing effort toward failure paths with the highest consequence.
- [Quality attributes can conflict](quality-attributes-conflict.md) frames trade-offs between availability, consistency, cost and security.
- [Explicit contracts](explicit-contracts.md) states timeout, retry and idempotency obligations between components and parties.
- [Security at trust boundaries](security-at-trust-boundaries.md) limits how far availability may justify cached or fail-open behavior.

**Distinction:** This principle concerns how a system behaves when parts fail; operability-is-part-of-design concerns whether people can run, observe and repair it; reversible-decisions concerns whether a choice or change can be undone. They often reinforce each other but answer different review questions.

**Precedence:** Safety, legal and financial invariants override availability: when they conflict, fail closed and escalate. Security controls at trust boundaries are not bypassed for resilience unless the security owner approves a bounded, logged degraded mode. Between resilience and simplicity, the documented failure model decides: handle material failures, accept the rest explicitly.

## M. Related E2 knowledge

- Skills: [reliability-engineering](../skills/reliability-engineering/SKILL.md), [distributed-systems](../skills/distributed-systems/SKILL.md), [disaster-recovery-engineering](../skills/disaster-recovery-engineering/SKILL.md), [incident-management](../skills/incident-management/SKILL.md), [business-continuity](../skills/business-continuity/SKILL.md), [testing-engineering](../skills/testing-engineering/SKILL.md).
- Skill references: [SLOs, error budgets and overload](../skills/reliability-engineering/references/slo-error-budgets-overload.md), [coordination and failure](../skills/distributed-systems/references/coordination-and-failure.md), [DR runbook reference](../skills/disaster-recovery-engineering/references/dr-runbook-reference.md), [BIA and recovery objectives](../skills/business-continuity/references/bia-and-recovery-objectives.md).
- Workflows: [incident-to-restoration](../workflows/incident-to-restoration.json), [service-design-to-operation](../workflows/service-design-to-operation.json).
- Sectors: [banking and financial services](../sectors/banking-financial-services/README.md), [energy and utilities](../sectors/energy-utilities/README.md).
- Scenarios: `PRN-failures-are-normal-01`, `PRN-failures-are-normal-02`, `PRN-failures-are-normal-03`.
- Claims: `CLM-053` (at-least-once streaming sinks need idempotent writes for exactly-once effects).

## N. Evidence and references

- **professional-guidance** (source: google-sre-book) - Chapters on handling overload, addressing cascading failures, testing for reliability and postmortem culture support bounded retries, load shedding, failure testing and blameless learning - practices come from a very large operator and need scaling down for smaller services.
- **professional-guidance** (source: aws-well-architected) - The reliability pillar's design principles on automatically recovering from failure and testing recovery procedures support designing and exercising recovery paths - provider framework; terminology and examples assume AWS services.
- **professional-guidance** (source: kleppmann-ddia) - The treatment of faults versus failures, unreliable networks and clocks, and partial failure in distributed systems underpins the failure model in section E - practitioner synthesis; confirm behavior against current documentation of the specific systems used.
- **empirical-research** (source: jepsen) - Published analyses show that tested databases and queues have violated their documented guarantees under partitions and crashes, which justifies testing failure behavior rather than trusting claims - findings apply only to the versions and configurations tested.
- **normative-standard** (source: iso-22301) - Business continuity management requirements support recovery objectives, continuity plans and exercising beyond purely technical systems - certification requires the official standard; this principle cites only its general structure.
- **professional-guidance** (source: nist-sp-800-34) - Contingency planning guidance on business impact analysis and on testing, training and exercising plans supports the recovery objectives and drill practices described here - written for US federal systems in 2010; adapt to current architectures.
- **e2-recommendation** - The decision tree, failure-mode catalogue, retry amplification and duplicate-effect metrics, precedence rules and the agent-specific guidance are E2's own synthesis and should be calibrated to the organization's risk appetite.
