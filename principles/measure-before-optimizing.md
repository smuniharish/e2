# Measure before optimizing

## A. Principle definition

**Definition:** Before changing something to make it faster, cheaper or less resource-hungry, establish through representative measurement where the dominant cost actually lies and what the current baseline is. Then judge the change by re-measuring under the same conditions, and keep it only when the improvement is real, material against the stated objective and free of unacceptable side effects elsewhere.

**Requires:**
- An objective expressed as a measurable target: the metric, percentile or aggregate, threshold, load level, time window and environment.
- A workload or sample that represents the conditions the objective refers to, with assumptions labelled.
- A reproducible baseline with its run-to-run variation known.
- Localization of the dominant cost using resource checks, request-level breakdowns, profiles, traces or cost allocation before a fix is chosen.
- A stated hypothesis with an expected effect size, followed by re-measurement and a comparison that accounts for noise.
- A check for bottleneck migration and side effects on memory, error rates, cost, downstream load and fairness.

**Prohibits or discourages:**
- Rewriting code, buying capacity or restructuring a process because something "looks slow" or "must be expensive".
- Treating a micro-benchmark that does not resemble the real workload as evidence for a production decision.
- Declaring success from a single run, an average alone or a comparison made under different conditions.
- Spending effort on a component that accounts for a small share of total cost while the dominant one is untouched.

**Boundaries:** This principle is the method for choosing optimization targets and validating results. Whether the optimized version still behaves correctly is the separate gate in [Correctness before optimization](correctness-before-optimization.md). Well-established design arithmetic, such as avoiding a query per row or choosing an algorithm with a suitable growth rate for known input sizes, counts as measurement when it is grounded in stated numbers.

**Does not mean:**
- Everything must be instrumented exhaustively before any change.
- Every adjustment needs a load-test laboratory; the rigor of measurement scales with the cost and irreversibility of the decision.
- Numbers interpret themselves; a measurement without a stated objective and context is not a decision.
- Measurement replaces requirements; it tells you whether you meet them, not what they should be.

## B. Rationale and foundations

Engineers and managers routinely guess wrong about where time and money go. Performance in real systems is shaped by queueing, contention, caching, data skew and external dependencies, none of which are visible from reading code or an org chart. Throughput does not scale linearly with added resources once contention and coordination costs appear, which is why scalability models are fitted to measurements at several load levels rather than extrapolated from one. Little's law ties concurrency, arrival rate and time in system together, so a measurement of two lets you sanity-check the third. A resource-oriented checklist that asks about utilization, saturation and errors for each resource finds a large share of bottlenecks quickly because it starts from questions instead of whatever dashboard happens to exist.

The arithmetic of speedup is unforgiving: halving the cost of a step that takes ten percent of the total yields at most a five percent improvement. Without measurement, effort concentrates on code that is interesting rather than code that is expensive.

Short-term risks of skipping measurement include wasted engineering time, new complexity such as caches or parallelism added for no benefit, regressions moved to another resource, and false confidence from noisy single comparisons. In cost work, teams commit to reserved capacity or discounts based on an unrepresentative month and pay for capacity they never use.

Long-term risks compound. Unjustified optimizations accumulate as permanent complexity that later engineers are afraid to remove. Capacity plans built on unmeasured assumptions fail at peak events. The organization loses the ability to explain its own performance, so every incident starts from zero. Teams that report improvements they cannot reproduce erode trust in all performance claims.

## C. Scope and applicability

**Applies:** Latency, throughput and resource-efficiency work in software; database and query tuning; cloud cost reduction; machine-learning inference cost and latency; agent workflows where token use, tool calls or wall-clock time are being reduced; front-end performance; and business process cycle-time or cost reduction where the question is which queue, handoff or approval dominates.

**Does not apply:** Correctness defects, which are fixed regardless of measured cost; immediate incident mitigations such as scaling out or shedding load, which come first and are measured afterwards; trivial, instantly reversible configuration changes where checking the result after the change is cheaper than a prior study.

**High-risk contexts:** Capacity sizing for launches and seasonal peaks; multi-year cloud commitments and hardware purchases; latency-sensitive trading or bidding systems; safety-related timing, where worst-case execution time must be established by analysis as well as testing; and any optimization justified by a measurement that will also be reported to customers, investors or regulators.

**Requires qualified human judgment:**
- Deciding whether a test workload is representative enough for an irreversible or expensive decision.
- Interpreting noisy or conflicting results where statistical and practical significance diverge.
- Worst-case timing in safety-related systems, which needs specialist analysis beyond observed measurements.
- Any measurement of people's work, where privacy, consent and employment law apply.

## D. Preconditions and required context

- A stated objective with metric, threshold, load and environment, agreed with whoever owns the user experience or the budget.
- Access to production-like telemetry or the ability to generate representative load, including skewed keys, realistic payloads and cache state.
- A stable, versioned environment for comparison runs: same build, data volume, configuration and hardware class.
- Tools appropriate to the question: resource metrics, request-level metrics and traces, CPU, allocation, lock and off-CPU profiles, or cost and usage reports.
- Permission and safeguards for any load generation against shared environments.
- Knowledge of how much variation repeated runs show, so that differences can be judged against noise.

## E. Decision framework

1. Write the objective as a testable statement and confirm the gap: is the system actually missing it, and by how much?
2. Build or obtain the workload model from evidence: arrival pattern, request or transaction mix, data distribution and peak-to-average ratio. Mark assumptions.
3. Do the arithmetic first: estimate expected concurrency, utilization and the likely saturating resource. A measurement that disagrees with the estimate is itself a finding.
4. Capture a reproducible baseline with repeated runs and full distributions, not a single average.
5. Localize the dominant cost top-down: resource utilization, saturation and errors; request-level rate, errors and duration; then profiles or traces of the dominant component.
6. State a hypothesis with an expected effect, such as "removing repeated schema compilation cuts CPU per request by about a third".
7. Make one focused change, with the correctness oracle from the companion principle kept green.
8. Re-measure under identical conditions and compare distributions with an interval or appropriate test.
9. Check for bottleneck migration and side effects: memory, garbage collection, error rate, cost per transaction, downstream load and tail latency.
10. Keep, revise or revert the change; protect a kept gain with a regression gate and production monitoring on the objective.

| Symptom or question | First measurement | Typical trap |
| --- | --- | --- |
| Service is slow under load | Utilization, saturation and errors per resource, then request duration breakdown | Profiling one process when the queue is in a connection pool |
| CPU is high | Sampled CPU profile on a representative workload | Optimizing a hot function that is called by an avoidable loop |
| Latency is high but CPU is low | Off-CPU, lock and I/O wait analysis, traces across services | Adding threads to a lock-bound path |
| Memory keeps growing | Heap snapshots over time, allocation profiles | Tuning the garbage collector instead of fixing retention |
| Cloud bill is rising | Allocated cost by service and unit of work | Buying commitments before rightsizing |
| Process takes too long end to end | Time per stage and queue length per handoff | Automating the fastest step while waiting time dominates |
| Agent run is slow or expensive | Tokens, tool calls and wall time per step | Shortening prompts when retries or loops cost most |

**Escalate when:** the decision commits significant money or is hard to reverse; measurements contradict each other or the arithmetic; the representative workload cannot be reproduced safely; safety-related timing is involved; or the only available data would come from monitoring individuals.

**Record:** objective, workload model and assumptions, environment and versions, baseline distributions and variance, localization evidence, hypothesis and expected effect, post-change distributions, comparison method, side effects observed, decision and the regression gate added.

## F. Implementation and execution guidance

- **Responsibilities:** The engineer or analyst proposing the optimization owns the baseline, localization and comparison. The service or budget owner owns the objective and decides whether a measured gain is worth its complexity or cost. A performance or capacity specialist reviews high-stakes plans.
- **Documentation:** Keep a short performance record per change: objective, workload, baseline, profile or trace evidence, result and decision. Attach raw distributions or links to them, not only summary numbers, so others can re-run the comparison.
- **Review and approval:** Reviewers ask whether the measurement represents the objective's conditions, whether variance was considered and whether the targeted cost was dominant. Commitments, hardware purchases and capacity plans for peak events need approval from the budget owner with the measurement evidence attached.
- **Monitoring:** Track the objective in production after release, with alerts on regression, and keep a benchmark or load-test gate in the delivery pipeline with a tolerance based on measured noise.
- **Agent execution:** An AI agent asked to speed something up profiles or times the actual workload before editing, reports what share of total cost the target represents, runs comparisons several times, and states plainly when an improvement is within noise.
- **Measuring people:** When the bottleneck is in a human process, measure the process (queues, handoffs, rework) rather than individuals, and involve HR and privacy owners before collecting any person-level data.

## G. Real-world examples

**Correct application:** A checkout API misses its p99 target at peak. Instead of rewriting serialization, the team runs an arrival-rate load test with production traffic mix, checks utilization and saturation per resource and finds the database connection pool saturated while CPU sits at forty percent. Raising the pool size and removing a per-request query cuts p99 by sixty percent; repeated runs confirm it.

**Incorrect application:** An AI coding agent is told a reporting job is slow. Assuming Python loops are the problem, it vectorizes three functions and reports success after one run that happened to hit a warm cache. A later profile shows ninety percent of the time is spent waiting on a remote warehouse query, so the rewrite added complexity without changing the job's duration.

**Borderline situation:** A customer contact centre wants to cut average handling time. Average time per call is measured, but the distribution is bimodal: most calls are short, while complex billing disputes are long and drive repeat contacts. Optimizing the average may push agents to close hard calls early. Whether the right measure is handling time, resolution rate or total customer effort is a judgement for operations leadership.

**High-risk situation:** A finance team is asked to sign a three-year compute commitment worth several million. The proposal uses one month of usage that included a migration spike. Because the commitment is irreversible and large, the treasury and engineering owners require twelve months of allocated usage, a rightsizing pass first, and a sensitivity analysis showing break-even under lower demand before approval.

**Conflicting principles:** A storage cluster is saturating during a live incident. Measuring the bottleneck properly would take hours, but [Prefer reversible decisions under uncertainty](reversible-decisions.md) supports an immediate reversible action. The team adds nodes first, since scaling out is easily undone, and then profiles the workload after recovery to decide whether the added capacity or a query fix is the lasting remedy.

**Harmful mechanical application:** An operations manager, told to measure before optimizing employee onboarding, installs keystroke and screen-time tracking on new starters' laptops. The data is intrusive, unlawful in some jurisdictions and irrelevant, because the delay comes from access requests waiting in an approval queue. Measuring the process flow would have found the bottleneck without monitoring individuals.

## H. Trade-offs and limitations

**Benefits:** Effort goes to the costs that matter. Changes come with evidence that survives review. Fewer speculative mechanisms enter the system. Capacity and cost decisions rest on data the organization can revisit when conditions change.

**Costs:** Representative load generation, profiling and repeated runs take time and infrastructure. Good measurement needs skills in statistics and tooling that teams may lack. Some environments cannot reproduce production conditions, leaving residual uncertainty that has to be accepted explicitly.

**Overapplication:** Demanding a full load study for a one-line, reversible configuration change; refusing obvious fixes to quadratic algorithms on growing inputs because no profile exists yet; delaying incident mitigation for measurement; or collecting invasive data about people to satisfy the principle's letter.

**Justified exceptions:** Incident mitigations that are reversible; changes based on well-understood design arithmetic with stated inputs; low-cost experiments that are measured immediately after deployment; and correctness fixes that also happen to be faster.

**Exception approval and record:** The service owner approves skipping pre-change measurement. The record states why measurement was skipped, what will be measured afterwards, by when, and the rollback trigger if the post-change measurement shows no benefit.

## I. Failure modes

### Failure mode: Unrepresentative workload
- **Description:** The measurement uses traffic, data or environments that differ materially from the conditions in the objective.
- **Root cause:** Convenience: small datasets, uniform keys, warm caches, a laptop instead of production-class hardware.
- **Warning signs:** No written workload model; benchmarks with a single payload size; results far better than production telemetry.
- **Consequences:** Optimizations that help the test and not users; capacity plans that fail at peak.
- **Prevention:** Derive the workload model from production evidence, include skew and cold-cache cases, and label every assumption.
- **Detection:** Compare test-derived predictions with production metrics after release.
- **Recovery:** Re-baseline with a corrected workload, re-evaluate kept changes and revise capacity plans.

### Failure mode: Measurement artifact mistaken for system behavior
- **Description:** The tool or method distorts results, for example a load generator that waits for responses and so hides queueing delay, or a generator that is itself saturated.
- **Root cause:** Closed-loop load where open arrival is appropriate, unmonitored generator resources, timer resolution or warm-up effects.
- **Warning signs:** Achieved request rate below the configured rate; dropped iterations; latency that stays flat as load rises.
- **Consequences:** Tail latency is understated and saturation points appear later than they are.
- **Prevention:** Choose the generator model to match real arrivals, monitor generator resources, exclude warm-up and record full histograms.
- **Detection:** Cross-check client-side latency with server-side and trace data.
- **Recovery:** Re-run with a corrected method and discard conclusions drawn from the distorted data.

### Failure mode: Noise reported as improvement
- **Description:** A difference within normal run-to-run variation is presented as a gain.
- **Root cause:** Single runs, comparisons across different times of day or machines, and pressure to show results.
- **Warning signs:** One before and one after number; no stated variance; gains that vanish on rerun.
- **Consequences:** Complexity is added for no benefit, and credibility of later claims suffers.
- **Prevention:** Repeat runs, compare distributions with an interval or non-parametric test, and fix the environment.
- **Detection:** Reproduction attempts by a second person; regression gates that flag inconsistent results.
- **Recovery:** Retract the claim, revert the change if it adds complexity, and re-test properly.

### Failure mode: Optimizing a proxy instead of the objective
- **Description:** The team improves a benchmark or internal metric that no longer tracks what users or the budget owner care about.
- **Root cause:** The proxy was chosen for convenience and never validated against the objective.
- **Warning signs:** Benchmark gains with flat user-facing latency or unchanged cost per transaction.
- **Consequences:** Effort is spent and complexity added while the real problem persists.
- **Prevention:** Tie every proxy to the objective and confirm the relationship with production data periodically.
- **Detection:** Divergence between proxy trends and objective trends on dashboards.
- **Recovery:** Re-anchor on the objective, retire the misleading proxy and reassess recent changes.

## J. Verification and acceptance

- Is the objective stated with metric, threshold, load, window and environment?
- Does the workload represent those conditions, and are the assumptions written down?
- What share of total cost did the targeted component account for before the change?
- Were baseline and candidate measured under identical conditions with repeated runs?
- Does the comparison account for variance, and is the effect large enough to matter for the objective?
- Did the bottleneck move, and were memory, errors, cost and tail latency checked?

**Evidence required:** objective statement, workload model, environment details, baseline and candidate distributions, localization artifacts such as profiles or traces, comparison method and result, side-effect checks, and the regression gate or monitor added.

**Accept when:**
- The targeted cost was shown to be dominant or material before the change.
- Repeated measurements show an improvement beyond run-to-run noise.
- The objective is met or the gap has closed by the predicted amount.
- No unacceptable side effect appeared in other resources or metrics.

**Reject when:**
- The change was justified only by intuition, folklore or an unrelated micro-benchmark.
- Before and after were measured under different conditions or only once.
- The gain falls within noise yet the change adds lasting complexity.
- A side effect such as higher error rate or cost per transaction was not checked.

## K. Metrics and indicators

- **Realized-to-predicted gain ratio:** for each optimization, the measured improvement divided by the improvement predicted in the hypothesis. Measure from the performance records.
  **Misuse risk:** Teams may lower predictions to look accurate; the ratio is for calibrating judgement, not for evaluating people.
- **Evidence-backed optimization share:** proportion of performance or cost changes that include a baseline, localization evidence and repeated post-change measurement. Measure by sampling change records each quarter.
  **Misuse risk:** Records can be filled with weak evidence; reviewers must check quality, not presence.
- **Objective attainment over time:** percentage of time windows in which the production objective, such as a latency percentile or cost per transaction, is met. Measure from production telemetry.
  **Misuse risk:** Attainment can improve for reasons unrelated to the optimization, such as lower traffic; read it with load data.

**Limitations:** Measurement quality depends on instrumentation that may itself be incomplete, sampled or biased. Production conditions drift, so a valid baseline ages. Metrics about the practice do not prove that any single decision was right.

## L. Relationships with other principles

- [Correctness before optimization](correctness-before-optimization.md) guards behavior while this principle guards the choice and the gain.
- [Evidence over intuition](evidence-over-intuition.md) is the general rule for decisions; this principle is its specific method for efficiency work.
- [Metrics need definitions](metrics-need-definitions.md) ensures percentiles, windows and units in the objective are unambiguous.
- [Minimum sufficient complexity](minimum-sufficient-complexity.md) rejects mechanisms whose measured benefit does not pay for their complexity.
- [Unit economics before scale](unit-economics-before-scale.md) uses cost per unit of work, which this principle measures before cost optimization.
- [Prefer reversible decisions under uncertainty](reversible-decisions.md) allows quick reversible action when measurement must wait.

**Precedence:**
1. Correctness and safety gates apply before any measured gain is considered.
2. Incident mitigation that is reversible may precede measurement; measurement must follow.
3. When measurement and intuition disagree, the measurement wins unless its representativeness is in doubt, in which case improve the measurement rather than reverting to intuition.
4. Privacy and employment obligations override any wish to measure individuals.

**Distinction:** This principle and [Correctness before optimization](correctness-before-optimization.md) form a pair with different jobs. Measure before optimizing is a method: it decides where to spend optimization effort and whether the change actually improved the objective. Correctness before optimization is an ordering and acceptance rule: the behavior must already be right and must stay right. A change backed by excellent measurements can still be rejected for breaking behavior, and a perfectly behavior-preserving change can still be rejected for producing no measurable gain.

## M. Related E2 knowledge

- Skills: [performance-engineering](../skills/performance-engineering/SKILL.md), [observability-engineering](../skills/observability-engineering/SKILL.md), [capacity-planning](../skills/capacity-planning/SKILL.md), [statistical-analysis](../skills/statistical-analysis/SKILL.md), [cloud-cost-optimization](../skills/cloud-cost-optimization/SKILL.md), [memory-resource-management](../skills/memory-resource-management/SKILL.md).
- Skill references: [profiling, flame graphs and regression gates](../skills/performance-engineering/references/profiling-and-flame-graphs.md); [workload modelling and load testing](../skills/performance-engineering/references/workload-and-load-testing.md); [capacity math](../skills/performance-engineering/references/capacity-math.md); [experiment and A/B analysis](../skills/statistical-analysis/references/experiment-ab-analysis.md); [FinOps playbook](../skills/cloud-cost-optimization/references/finops-playbook.md).
- Workflows: [service-design-to-operation](../workflows/service-design-to-operation.json) for setting and monitoring objectives; [data-to-decision](../workflows/data-to-decision.json) for turning measurements into decisions.
- Sectors: [software and SaaS](../sectors/software-saas/README.md) for latency objectives and cost per tenant.
- Scenarios: `PRN-measure-before-optimizing-01`, `PRN-measure-before-optimizing-02`, `PRN-measure-before-optimizing-03`.

## N. Evidence and references

- **professional-guidance** (source: brendan-gregg-use) - Checking utilization, saturation and errors for every resource as an early, question-driven way to locate bottlenecks - A resource method; it must be complemented by application and workload analysis.
- **empirical-research** (source: gunther-usl-2008) - Throughput scaling is limited by contention and coherency, so capacity projections should be fitted to measurements at several loads - A model fitted to data; extrapolation far beyond measured points is unreliable.
- **empirical-research** (source: little-law-2011) - The relation between average concurrency, arrival rate and time in system, used for pre-measurement arithmetic and sanity checks - Holds for long-run averages in stable systems; it does not predict individual request times.
- **official-technical-documentation** (source: grafana-k6-docs) - Distinguishes open-model arrival-rate load from closed-model virtual-user load and supports pass or fail thresholds on measured metrics - Documentation for one tool whose option names change between versions.
- **vendor-recommendation** (source: google-sre-book) - Describing latency with percentiles rather than averages and monitoring user-facing signals such as latency, traffic, errors and saturation - Practices from one large operator that need adapting to service scale.
- **professional-guidance** (source: nist-sematech-handbook) - Methods for characterizing measurement variation and comparing groups, which underpin judging an improvement against noise - General statistical guidance; choosing thresholds for practical significance is a separate business decision.
- **e2-recommendation** - The ten-step procedure, the symptom table, the guidance on measuring processes rather than people, the precedence rules and the metrics are E2's own synthesis of the sources above and are not an external requirement.
