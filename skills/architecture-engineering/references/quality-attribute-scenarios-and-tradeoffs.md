# Quality-attribute scenarios and trade-off analysis

Use this reference to turn vague quality goals into testable scenarios, prioritise them, and evaluate candidate architectures against them in a few hours rather than weeks. The procedure is a lightweight, scenario-based evaluation; scale it up (more stakeholders, more scenarios, formal sessions) for high-impact systems.

## 1. Scenario anatomy

| Field | Question it answers | Weak example | Strong example |
| --- | --- | --- | --- |
| Source | Who or what generates the stimulus? | "users" | "authenticated mobile clients" |
| Stimulus | What happens? | "load" | "3x normal order rate for 20 minutes" |
| Artifact | Which part is affected? | "the system" | "order intake API and its database" |
| Environment | Under which conditions? | "normally" | "during a rolling deploy, one zone degraded" |
| Response | What should the system do? | "handle it" | "accept and persist every valid order" |
| Response measure | How do we know it did? | "fast" | "p99 <= 400 ms, 0 lost orders, autoscale within 3 min" |

Rule: if a reviewer cannot write a test, experiment or model that checks the response measure, the scenario is not finished.

## 2. Scenario patterns per quality

Write scenarios in your own system's terms; these patterns show what each quality usually needs.

- **Performance efficiency:** arrival pattern (rate, burst, mix), latency percentile and throughput targets, resource ceiling (CPU, memory, cost per 1,000 requests).
- **Reliability and availability:** failure type (process crash, zone loss, dependency timeout, corrupt message), detection time, recovery time, data-loss bound, degraded mode allowed.
- **Security:** actor and capability (anonymous, tenant user, compromised service credential), target asset, required prevention, detection and response times, audit evidence.
- **Maintainability and flexibility (modifiability):** a concrete change ("add a second payment provider", "move from region A to B"), the components touched, effort or lead-time bound, no regression in other scenarios.
- **Compatibility:** co-existence with named systems, protocol or schema versions, interoperability tests.
- **Interaction capability:** task, user group, completion time or error rate, accessibility conformance target.
- **Safety:** hazard, triggering condition, required safe state and maximum time to reach it.
- **Deployability and operability (often missed):** release frequency, rollback time, blast radius of a bad deploy, time to diagnose with available telemetry.

## 3. Utility tree and prioritisation

```text
Utility
+-- Performance
|   +-- Order intake latency
|       +-- QAS-01 (H,M) 1,200 req/s peak, p99 <= 400 ms
+-- Availability
|   +-- Dependency failure
|       +-- QAS-03 (H,M) cache region outage, checkout continues
|   +-- Data durability
|       +-- QAS-04 (H,H) zone loss, RPO 0 for orders, RTO 15 min
+-- Modifiability
|   +-- Payment providers
|       +-- QAS-07 (M,M) add provider in <= 10 dev-days, no change to order module
+-- Security
    +-- Tenant isolation
        +-- QAS-09 (H,H) tenant A token cannot read tenant B orders; attempts logged
```

Ratings are (business importance, technical difficulty). Analyse H/H first, then H/M and M/H. Low-importance scenarios are documented but not analysed. If stakeholders cannot agree on importance, record both ratings and escalate; do not average them away.

## 4. Lightweight evaluation procedure

1. Present business drivers and constraints in five minutes; confirm the top scenarios with the decision owner.
2. Present each candidate architecture with its context, container and deployment views and the main tactics it relies on.
3. For each priority scenario and each candidate, trace the stimulus through the views. Write down which component responds, which tactic delivers the measure, and what evidence supports it (measurement, prior experience, vendor claim - label which).
4. Mark **sensitivity points** (for example: connection pool size governs p99 under burst), **trade-off points** (for example: synchronous replication improves durability but raises write latency), **risks** (decisions that may fail a scenario) and **non-risks** (decisions judged sound, with reason).
5. Group risks into themes (for example: "single regional dependency", "unowned shared schema"). Themes are what you report to decision owners; individual risks are what engineers fix.
6. For each theme, propose a mitigation, a spike or an acceptance, with an owner and date.
7. Feed the outcome into the ADR for the decision and into the risk register.

Output table:

| Scenario | Candidate | Tactic(s) | Sensitivity / trade-off | Risk or non-risk | Evidence | Action |
| --- | --- | --- | --- | --- | --- | --- |
| QAS-04 | B (two services) | sync replica in second zone | trade-off: durability vs write p99 (+3-8 ms est.) | non-risk if p99 budget has 50 ms headroom | estimate, to measure | spike S2 |
| QAS-09 | A (monolith) | row-level tenant filter in repository layer | sensitivity: every query path must apply the filter | risk: raw SQL bypass | code review only | fitness function FF-4 + threat model |

## 5. Tactic catalogue (selection aid)

| Quality | Tactics | Typical cost |
| --- | --- | --- |
| Availability | redundancy (active-active, active-passive), health checks and failover, timeouts with retries and jitter, circuit breakers, bulkheads, graceful degradation, idempotent operations | complexity, cost, consistency effort |
| Performance | caching, batching, asynchronous processing, concurrency limits, data locality, precomputation, load shedding | staleness, memory, operational tuning |
| Security | authenticate and authorise at each trust boundary, least privilege, encryption in transit and at rest, input validation, rate limiting, audit logging, secret isolation | latency, developer friction, key management |
| Modifiability | information hiding, stable interfaces, dependency inversion, configuration over code (sparingly), plug-in points with a real second implementation | indirection, more interfaces to version |
| Deployability | small independent deployables, feature flags, backward-compatible schema changes, automated rollback | flag debt, migration discipline |
| Observability | structured logs with correlation identifiers, metrics per quality scenario, distributed traces | storage cost, cardinality control |

Every tactic moves at least one other quality. Record the counter-effect as a trade-off point instead of pretending it is free.

## 6. Back-of-envelope arithmetic

- **Serial availability:** A_total = A1 x A2 x ... x An. Example: 0.999^4 = 0.996 (about 35 hours of downtime per year instead of about 9).
- **Parallel redundancy (independent failures):** A = 1 - (1 - A1)(1 - A2). Two 99% replicas give at most 99.99% - but only if failures are truly independent (separate zones, no shared dependency, no shared deploy).
- **Latency budget:** allocate the end-to-end percentile target across hops and leave headroom; percentiles do not add exactly, so validate with load tests rather than summing p99s.
- **Little's law:** concurrency = arrival rate x time in system. At 1,200 req/s and 250 ms mean service time you need about 300 requests in flight; size pools and limits from that, then test.
- **Storage growth:** records per day x bytes per record x retention x replication factor x index overhead; state each factor's provenance.

## 7. Worked example (abridged)

Context: a B2B ordering product, 40 tenants, peak 1,200 req/s, one product team of eight, regulated customer data in one jurisdiction.

- Candidates: A modular monolith with one relational database and a transactional outbox for integrations; B order and payment services with separate databases and an event bus.
- QAS-01 (latency): both meet it on paper; B adds one network hop and a serialisation step - sensitivity point on the bus client configuration.
- QAS-04 (zone loss, RPO 0): both depend on the database replication mode; A has one database to protect, B two - more failure combinations, non-risk for A.
- QAS-07 (new payment provider): A meets it if the payment module hides provider details behind an interface; B meets it too but no better. Neither needs a separate deployable for this scenario.
- QAS-09 (tenant isolation): risk in both; mitigate with a mandatory tenant filter in the data-access layer, a fitness function that rejects raw queries outside it, and a threat model.
- Decision: A, with module boundaries enforced in CI. Revisit trigger: a second team takes ownership of payments, or payment needs a different availability tier.

## 8. Review checklist

- [ ] Each priority scenario has all six fields and a measurable response.
- [ ] Every candidate was traced against every priority scenario.
- [ ] Evidence is labelled: measured, modelled, analogous experience or claim.
- [ ] Trade-off points list both affected qualities and the direction of each effect.
- [ ] Risk themes have owners, actions and dates.
- [ ] Results are linked from the ADR and the risk register.
