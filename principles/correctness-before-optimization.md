# Correctness before optimization

## A. Principle definition

**Definition:** A change whose purpose is to make something faster, cheaper, smaller or more efficient is accepted only after the required behavior of the affected unit has been stated and shown to hold, and only if the optimized version still satisfies that behavior. A result that is quicker but different is a behavior change, and it is accepted only when that difference was requested, specified and approved.

**Requires:**
- A written correctness contract for the unit being optimized: outputs, invariants, ordering, rounding and precision, error and failure semantics, authorization checks, side effects and durability guarantees.
- An oracle able to detect a deviation from that contract: existing acceptance tests, characterization tests, a retained reference implementation, property checks, reconciliation totals or shadow comparison.
- A baseline that already passes the oracle before any optimization starts.
- A before-and-after comparison over normal, boundary, invalid, concurrent and failure inputs, with any tolerance for approximation agreed in advance.
- Explicit approval from the behavior owner for every intended semantic difference.

**Prohibits or discourages:**
- Accepting an "optimization" whose behavior was never compared with the original.
- Tuning code, queries, prompts or processes that do not yet meet their acceptance criteria.
- Quietly weakening guarantees such as consistency, precision, idempotency, access control or audit logging and calling the result an efficiency gain.
- Editing tests or expected outputs so that an optimized version passes.
- Stacking several optimizations before any of them has been checked.

**Boundaries:** This principle fixes the order of work and the acceptance test for an optimization. Choosing what to optimize and proving that the gain is real belongs to [Measure before optimizing](measure-before-optimizing.md). Where a time, throughput or resource limit is itself a stated requirement, such as a real-time deadline or a contractual response time, meeting that limit is part of correctness rather than a later refinement.

**Does not mean:**
- Efficiency can be ignored until the end of a project; designs with infeasible cost are wrong designs.
- Every optimization needs a formal proof; the depth of the oracle scales with consequence.
- Behavior may never change; it may, once the change is specified, approved and communicated to consumers.
- A slow correct version must ship when it fails a performance requirement; it must be made fast without losing correctness.

## B. Rationale and foundations

An optimization is a transformation that claims to preserve meaning while reducing cost. That claim is only checkable when the meaning has been pinned down. Most efficiency techniques work by changing exactly the things a contract cares about: caches serve values that may be stale, parallel execution changes ordering and exposes races, batching changes partial-failure behavior, approximations change precision, early exits skip checks, and cheaper storage tiers change durability. Each technique is legitimate, and each can silently alter results.

The product quality model in ISO/IEC 25010 treats functional correctness as part of functional suitability and performance efficiency as a separate characteristic. Treating them separately makes the trade explicit: improving one characteristic does not license degrading another without a decision. Practitioner testing literature supplies the mechanism. Characterization tests record what existing code actually does before it is changed, and test-first development keeps the behavior pinned while the implementation is restructured. Property-based tools let a team compare an optimized routine with a slow reference across many generated inputs instead of a handful of examples.

Ignoring the principle has short-term costs. Wrong results are produced faster and therefore reach more records, customers or decisions before anyone notices. A faster path that skips an authorization check turns a performance task into a security incident. A rewritten financial aggregation that rounds differently produces reconciliation breaks at month end. In an incident, an unverified hotfix can replace an outage with data corruption, which is harder to reverse.

The long-term costs are worse. Teams lose trust in performance work and start refusing all optimization, leaving real efficiency on the table. Unapproved semantic drift becomes a de facto contract that downstream consumers depend on, so it can no longer be corrected cheaply. Corrupted or misstated data may need restatement, customer remediation or regulatory disclosure. Nobody can later tell which behavior is intended and which is an accident of a past tuning effort, which makes every subsequent change riskier.

## C. Scope and applicability

**Applies:** Code-level performance work, query and index rewrites, caching, concurrency and parallelism, compiler or runtime flags, data-structure substitutions, model quantization, pruning or distillation, prompt shortening and context trimming for cost, reducing tool calls in agent workflows, cheaper infrastructure tiers, and business process streamlining such as removing review steps, merging approvals or accelerating a financial close.

**Does not apply:** Throwaway prototypes that are labelled as such and never reach users or data of record; changes whose explicit purpose is to alter behavior, which are requirement changes handled through normal requirements and approval; pure readability refactoring, which follows the same preservation logic through the refactoring discipline rather than this principle.

**High-risk contexts:** Monetary calculation and rounding, tax and interest computation, regulatory reporting pipelines, authorization and tenant isolation paths, cryptographic code where constant-time execution is a security property, safety-related control loops, clinical dosing and triage logic, credit or insurance decision models being compressed, concurrency primitives and anything that writes data of record at volume.

**Requires qualified human judgment:**
- Any proposal to relax a guarantee, for example moving from strong to eventual consistency, accepting approximate answers or lowering numeric precision; the behavior owner and a domain expert such as a controller, actuary, clinician or security architect decide.
- Cases where no practical oracle exists and the consequence of error is high.
- Setting tolerances for approximation in regulated or safety-related outputs.

## D. Preconditions and required context

- The behavior contract of the unit is known, including incidental behavior that consumers rely on, such as output order, timestamp precision or error codes.
- An oracle exists or can be built at a cost proportional to the risk, and it has been shown to fail when behavior is deliberately broken.
- The current version is identifiable, reproducible and passes the oracle; if it does not, the defect is fixed first.
- Representative inputs are available, including edge cases, maximum sizes, invalid data and concurrent access patterns.
- A named behavior owner can approve or reject semantic differences.
- A rollback path exists, such as a feature flag or the retained original implementation, for the period in which the optimized version is being observed.

## E. Decision framework

1. Classify the proposed change as a pure optimization (identical observable behavior claimed), an approximation (bounded difference claimed) or a semantic change (different behavior intended).
2. Write the correctness contract for the affected unit and list the incidental behaviors that callers, reports or users depend on.
3. Run the oracle against the current version. If it fails, stop optimizing and fix correctness first.
4. Strengthen the oracle where it is weak: add characterization tests for current outputs, differential or property tests against a reference, and reconciliation checks for aggregate results. Confirm that a deliberately broken variant is caught.
5. Apply one optimization in a small, isolated step that can be reverted on its own.
6. Compare old and new behavior over normal, boundary, invalid, adversarial, concurrent and failure inputs. For approximations, check that every difference is inside the agreed tolerance.
7. Reject or redesign on any unapproved deviation; do not change the oracle to match the new output.
8. Pass the verified change to the measurement step that judges whether the gain is real and worth its cost.
9. Keep the oracle as a regression guard and record the evidence.

```text
Proposed efficiency change
 |
 +-- Does the current version pass its oracle?
 |     no  -> fix correctness first; do not optimize
 |     yes
 |
 +-- Does the change alter any observable behavior or guarantee?
 |     no (claimed)  -> run differential comparison
 |                       any deviation? -> reject or redesign
 |                       none           -> proceed to measurement
 |     bounded       -> tolerance agreed and approved by behavior owner?
 |                       no  -> escalate; do not ship
 |                       yes -> verify every difference within tolerance -> proceed
 |     yes (intended) -> treat as a requirement change with consumer notice and approval
 |
 +-- High-risk context and no practical oracle?
       yes -> escalate to qualified human review before any rollout
```

**Escalate when:** the change weakens a consistency, precision, durability, security or audit guarantee; no oracle can be built for a high-consequence path; consumers are known to depend on behavior the change alters; incident pressure pushes for shipping an uncompared optimization; or an approximation touches regulated, financial, clinical or safety outputs.

**Record:** the change classification, the correctness contract or a link to it, the oracle used and evidence that it detects breakage, comparison results and inputs covered, agreed tolerances, approvals for any semantic difference, the rollback mechanism and residual risk.

## F. Implementation and execution guidance

- **Responsibilities:** The author of the optimization owns the contract statement, the oracle and the comparison evidence. The reviewer checks the semantic diff, not only the code diff. The behavior owner, usually a product owner, controller or service owner, is the only party who can approve an intended difference.
- **Documentation:** Put the classification, contract, oracle and comparison summary in the change description or decision record. For approximations, document the tolerance and why it is acceptable to the people who consume the output.
- **Review and approval:** Reviewers ask which guarantees the technique could weaken (staleness, ordering, partial failure, precision, skipped checks) and look for evidence about each one. Changes in high-risk contexts need approval from a qualified domain reviewer in addition to code review.
- **Monitoring:** After release, compare outputs of old and new paths through shadow execution, canary diffs or reconciliation totals for a defined window, then retire the old path only when the window closes clean.
- **Agent execution:** An AI agent asked to "make it faster" or "reduce cost" runs the existing tests before and after, adds a comparison against the original where tests are thin, reports any output difference as a finding rather than fixing it silently, and never rewrites expected values to make its change pass.
- **Rollback:** Keep the original implementation callable behind a flag until the comparison window ends, so a discovered deviation can be reversed without a second risky change.

## G. Real-world examples

**Correct application:** A software team moves a ledger balance aggregation from application code into a single SQL query to cut nightly batch time. Before rewriting, they capture characterization tests from three months of production balances and discover the application uses banker's rounding. The first SQL version rounds half-up and fails 41 accounts; they fix the rounding before measuring speed, and ship only when every balance matches.

**Incorrect application:** An AI coding agent is asked to reduce the token cost of a retrieval-augmented support assistant. It halves the retrieved context window and reports a 45 percent cost saving. Nobody reruns the answer-quality evaluation set, and over the next week escalations rise because answers now omit warranty exclusions that sat in the truncated passages. The saving was measured; the behavior was not.

**Borderline situation:** A search service adds a five-minute result cache to cut database load. The requirements never stated how fresh results must be. For product listings the staleness is harmless, but for stock availability it causes customers to order items that sold out. Whether freshness is part of correctness here is a product decision, so the team escalates before choosing per-field cache rules.

**High-risk situation:** A multi-tenant SaaS platform caches permission lookups for ten minutes to remove a hot database call from every request. The cache means a revoked administrator keeps access for up to ten minutes, and in one design keys are not tenant-scoped. Because authorization is a security guarantee, the security architect must approve the revocation delay, and tenant-scoped keys and an invalidation-on-revoke test become acceptance conditions.

**Conflicting principles:** During a payment outage, latency in a fraud-scoring call is exhausting connection pools. On-call engineers propose bypassing fraud scoring. [Failures are normal](failures-are-normal.md) supports degraded modes, but this one changes behavior. The resolution treats it as an approved, time-limited semantic change: the risk owner accepts a transaction cap, the bypass is logged, and normal scoring returns once capacity recovers.

**Harmful mechanical application:** A finance operations team refuses to adopt a faster month-end close script because it emits journal lines in a different order from the old spreadsheet export. No downstream report, control or auditor depends on the order, and totals reconcile exactly. Treating an irrelevant incidental detail as part of the contract blocks a real gain; the contract should have been clarified, not enforced literally.

## H. Trade-offs and limitations

**Benefits:** Efficiency gains can be trusted because they are known to preserve meaning. Semantic drift is caught before it becomes an unintended contract. Incidents caused by optimizations become rarer and easier to reverse. Reviewers spend time on the guarantees at risk rather than on micro-level code style.

**Costs:** Building an oracle for legacy or poorly specified code takes time and sometimes uncovers existing defects that must be fixed first. Shadow comparison and canary diffs consume infrastructure and analyst time. Approximation tolerances require domain experts who may be scarce.

**Overapplication:** Treating every incidental behavior as contractual, demanding formal proof for low-consequence changes, or blocking urgent capacity relief until an exhaustive oracle exists. These responses make teams avoid optimization altogether or hide it inside unrelated changes.

**Justified exceptions:** An emergency mitigation that sheds load or scales out without changing outputs; an approved degraded mode with a defined end condition; an exploratory spike that never touches production data; cases where the cost of a full comparison exceeds the consequence of error and the change is trivially reversible.

**Exception approval and record:** The behavior owner approves any exception that alters outputs, and the service owner approves emergency degraded modes. The record states what was not compared, why, the time limit, the monitoring in place and who will close the exception.

## I. Failure modes

### Failure mode: Weak oracle
- **Description:** The tests used to compare versions pass for both the original and a broken optimization, so deviations go unseen.
- **Root cause:** Tests assert only that code runs, check happy paths, or compare against values computed by the code under test.
- **Warning signs:** No negative or boundary cases; assertions on types rather than values; the oracle has never been seen to fail.
- **Consequences:** Incorrect behavior ships with a green build, often at scale, and the team believes it is safe.
- **Prevention:** Prove the oracle by deliberately breaking the behavior or using mutation testing on the optimized unit; add differential tests against a retained reference.
- **Detection:** Production reconciliation breaks, customer reports or shadow comparison differences that the test suite did not predict.
- **Recovery:** Revert to the original path, strengthen the oracle until it catches the escaped defect, then reapply the optimization.

### Failure mode: Incidental behavior ignored
- **Description:** The optimization changes output order, timing, error codes or precision that callers relied on without anyone documenting it.
- **Root cause:** The contract was written from the specification alone, without inspecting real consumers.
- **Warning signs:** Downstream jobs parse outputs positionally; consumers compare floating-point values exactly; error handling keys on message text.
- **Consequences:** Downstream breakage in systems the optimizing team does not own, often discovered days later.
- **Prevention:** Search for consumers and their assumptions before optimizing; announce intended differences; use parallel change for contract-level changes.
- **Detection:** Consumer error rates, failed contract tests and support tickets after release.
- **Recovery:** Restore the previous behavior or provide a compatibility mode, then agree a migration with consumers.

### Failure mode: Goalposts moved after the fact
- **Description:** When the optimized version produces different results, the team edits expected outputs or redefines correctness to match it.
- **Root cause:** Delivery pressure and the assumption that the new output must be fine because it is faster or newer.
- **Warning signs:** Pull requests that change both implementation and expected values; vague notes such as "updated snapshots".
- **Consequences:** Unapproved semantic change enters production disguised as a performance improvement.
- **Prevention:** Require that expected-value changes in an optimization be justified separately and approved by the behavior owner.
- **Detection:** Review of test diffs alongside code diffs; audit of snapshot updates in efficiency-labelled changes.
- **Recovery:** Restore the previous expectations, treat the difference as a defect or as a separate requirement change, and decide explicitly.

### Failure mode: Approximation without agreed tolerance
- **Description:** A cheaper method such as quantization, sampling or reduced precision is adopted with no agreed bound on error.
- **Root cause:** Engineers assume small average error is acceptable without asking who consumes the output and how.
- **Warning signs:** Reports of "minor" differences; evaluation only on averages; no domain reviewer involved.
- **Consequences:** Tail errors land on individual customers, patients or accounts; aggregate figures drift past materiality thresholds.
- **Prevention:** Agree a tolerance, including worst-case and subgroup bounds, with the behavior owner before evaluating the approximation.
- **Detection:** Subgroup and worst-case comparison against the exact method; monitoring of downstream exceptions.
- **Recovery:** Return to the exact method for affected cases and remediate outputs already produced.

## J. Verification and acceptance

- Was the change classified as pure optimization, approximation or semantic change, and does the evidence match that classification?
- Does the current version pass the oracle, and has the oracle been shown to fail on a broken variant?
- Which guarantees could the chosen technique weaken, and what evidence addresses each one?
- Were boundary, invalid, concurrent and failure inputs compared, not only typical ones?
- Who approved each intended difference or tolerance, and do they own the behavior?
- Is a rollback path available during the observation window?

**Evidence required:** the contract or its link, oracle results on old and new versions, proof that the oracle detects breakage, comparison coverage by input class, tolerance statement and approval where relevant, and post-release comparison results.

**Accept when:**
- Old and new versions produce identical results on every compared input, or differences sit within an approved tolerance.
- The oracle is demonstrably able to fail.
- Every weakened guarantee has an explicit owner approval.
- A rollback path exists until post-release comparison closes clean.

**Reject when:**
- Expected values were edited to fit the optimized output without separate approval.
- The baseline did not pass the oracle before optimization.
- Comparison covered only typical inputs for a high-risk unit.
- A security, audit or durability guarantee changed without the responsible owner's decision.

## K. Metrics and indicators

- **Optimization-induced defect rate:** number of defects or incidents whose root cause is a change labelled as performance or cost work, divided by the number of such changes, per quarter. Measure through root-cause tags in incident and defect records.
  **Misuse risk:** Teams can avoid the label or stop optimizing; read it with the volume of optimization work and never use it to rank individuals.
- **Oracle strength on optimized units:** mutation score or count of deliberately injected faults detected for modules changed for efficiency. Measure with a mutation tool or scripted fault injection on those modules only.
  **Misuse risk:** A high mutation score on trivial code says nothing about the risky paths; target the units that were optimized.
- **Comparison completeness:** share of efficiency changes whose records include before-and-after behavior evidence across the input classes named in section J. Measure by sampling change records.
  **Misuse risk:** Becomes a box-ticking field if reviewers do not inspect the evidence behind it.

**Limitations:** None of these metrics shows that an individual optimization is correct; they indicate whether the practice is being followed and whether escapes are falling. Small teams will see too few events for rates to be stable, so review individual escapes qualitatively instead.

## L. Relationships with other principles

- [Measure before optimizing](measure-before-optimizing.md) chooses the target and proves the gain; this principle proves the gain did not cost correctness.
- [Test risk, not lines](test-risk-not-lines.md) shapes the oracle so it concentrates on the guarantees an optimization is most likely to break.
- [Quality attributes can conflict](quality-attributes-conflict.md) governs deliberate trades between efficiency and other attributes; this principle forbids making such trades implicitly.
- [Minimum sufficient complexity](minimum-sufficient-complexity.md) questions whether a complex optimization such as a cache or concurrency layer is warranted at all.
- [Explicit contracts](explicit-contracts.md) provides the interface obligations that define what must be preserved.
- [Failures are normal](failures-are-normal.md) legitimizes degraded modes, which this principle treats as approved semantic changes.

**Precedence:**
1. Hard constraints on correctness, security, safety and legal obligations override any efficiency gain, however large.
2. A stated performance requirement is part of correctness; when it is not met, both speed and behavior must be satisfied, and neither may be sacrificed silently.
3. When measurement shows a large gain but the comparison shows a deviation, the deviation wins until the behavior owner approves it.
4. In an incident, approved and time-limited degraded modes may take precedence over full comparison, provided the exception is recorded and closed.

**Distinction:** This principle and [Measure before optimizing](measure-before-optimizing.md) are deliberately paired. Correctness before optimization is about ordering and acceptance: behavior must be defined and preserved, so it answers "is the optimized version still right?". Measure before optimizing is about method: profile and baseline to decide where effort goes and whether the change helped, so it answers "is this the right thing to optimize, and did it work?". A change needs both answers; neither substitutes for the other.

## M. Related E2 knowledge

- Skills: [algorithm-engineering](../skills/algorithm-engineering/SKILL.md), [performance-engineering](../skills/performance-engineering/SKILL.md), [testing-engineering](../skills/testing-engineering/SKILL.md), [numerical-methods](../skills/numerical-methods/SKILL.md), [refactoring](../skills/refactoring/SKILL.md), [specification-driven-development](../skills/specification-driven-development/SKILL.md), [code-review](../skills/code-review/SKILL.md).
- Skill references: [algorithm families, correctness arguments and benchmarking](../skills/algorithm-engineering/references/algorithm-families-and-benchmarking.md) for invariants and brute-force oracles; [floating-point error analysis](../skills/numerical-methods/references/floating-point-error-analysis.md) for precision-changing optimizations; [test techniques](../skills/testing-engineering/references/test-techniques.md) for property-based and mutation testing; [refactoring catalogue](../skills/refactoring/references/refactoring-catalogue.md) for behavior-preserving steps.
- Workflows: [requirement-to-verified-delivery](../workflows/requirement-to-verified-delivery.json) for acceptance against explicit criteria; [incident-to-restoration](../workflows/incident-to-restoration.json) for degraded modes under pressure.
- Sectors: [banking and financial services](../sectors/banking-financial-services/README.md) for rounding, ledger and reporting accuracy.
- Scenarios: `PRN-correctness-before-optimization-01`, `PRN-correctness-before-optimization-02`, `PRN-correctness-before-optimization-03`.

## N. Evidence and references

- **normative-standard** (source: iso-25010) - Distinguishes functional correctness, within functional suitability, from performance efficiency as separate product quality characteristics, supporting the rule that improving one is no license to degrade the other - The standard defines a quality model, not an ordering of work; the ordering rule is E2's.
- **normative-standard** (source: iso-29148) - Requirements should be verifiable, which is what makes a correctness contract usable as an oracle - Only the public abstract and general professional knowledge were used; conformance needs the purchased text.
- **professional-guidance** (source: feathers-legacy-code) - Characterization tests that pin the current behavior of existing code before it is changed - Written for legacy-code change in general; applying it to optimization is a direct but E2-made extension.
- **professional-guidance** (source: kent-beck-tdd) - Keeping tests green while restructuring an implementation, so design and efficiency changes happen against a fixed behavioral specification - A development technique whose effectiveness depends on test quality and team practice.
- **official-technical-documentation** (source: hypothesis-docs) - Generating many inputs to check properties that must hold for all of them, which supports differential comparison of an optimized routine against a reference - Python-specific tool; properties are tested, not proven.
- **e2-recommendation** - The classification into pure optimization, approximation and semantic change, the decision tree, the precedence rules, the failure modes and the metrics are E2's own reasoning built on the sources above; they are not an external requirement.
