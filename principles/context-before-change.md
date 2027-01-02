# Context before change

## A. Principle definition

**Definition:** Before modifying an existing technical system, establish an evidence-backed model of the part you will touch and of everything that depends on it: callers, consumers, configuration, data, build and deployment paths, runtime behavior and the conventions the system already follows. The depth of that model is set by the blast radius of the change, not by curiosity.

**Requires:** Reading the actual code, tests, configuration and history around the change point; identifying every consumer of the behavior being altered; confirming how the system is built, tested and deployed; separating verified facts from assumptions; and recording the unknowns that remain when work starts.

**Prohibits or discourages:** Editing from a mental model built on names, a README or a single file view; "cleaning up" code whose purpose has not been established; rewriting a component because it looks wrong without learning why it is shaped that way; and declaring a change safe because the local unit tests pass.

**Boundaries:** The principle governs changes to systems that already exist and are in use - code, infrastructure, schemas, configuration, agent tooling and their operational environment. It does not govern how a business process should be understood before automation; that is the job of a sibling principle covering process understanding. Greenfield work with no consumers needs little of it.

**Does not mean:** Exhaustive archaeology before every edit, freezing a system until it is fully documented, or deferring to existing conventions that are themselves defects. Context is gathered to make the next decision safely; once more reading would not change that decision, stop and act.

## B. Rationale and foundations

Most systems carry behavior that is not visible at the point of change. A function may be called through reflection, a configuration key may be read by a separate deployment script, a field that looks unused may feed a partner export, and an odd retry loop may be compensating for a known upstream fault. Changes made without that knowledge fail in places the author never looked, which is why the failures are expensive: they surface late, in production or in another team's system, and the person diagnosing them did not make the change.

Google's code review guidance asks reviewers to look past the diff to the whole file and to the system as a whole, because a few added lines can be harmless locally and damaging in context (source: google-engineering-practices). Feathers' work on legacy code makes the same point from the author's side: when behavior is not specified, the existing behavior is the specification, and characterization tests are how you learn it before altering it (source: feathers-legacy-code). Architecture description standards exist precisely because stakeholders' concerns about a system are not recoverable from any single view of it (source: iso-42010).

Short-term risks of ignoring the principle are broken consumers, failed deployments, data corruption from mismatched assumptions, security controls silently removed, and incidents whose causes take hours to trace. Long-term risks are subtler. Each uninformed change erodes the conventions that made the system intelligible, so the next contributor has less context to gather and more contradictions to reconcile. Teams start to fear touching certain areas, change throughput falls, and the organization eventually funds a rewrite that repeats the same mistake at larger scale. For AI coding agents the risk is amplified: an agent can produce a plausible, compiling change in seconds while having inspected only the files in its prompt, and the plausibility discourages review.

The counter-pressure is real. Gathering context costs time, and for trivial, isolated edits the cost can exceed the risk. The principle therefore scales the investigation to blast radius and reversibility rather than demanding a fixed ritual.

## C. Scope and applicability

**Applies:** Modifying shared libraries, public or internal APIs, database schemas and migrations, infrastructure-as-code, CI/CD pipelines, feature flags and runtime configuration, security controls, and any code with callers outside the immediate module. It applies with particular force to agent-generated changes, to changes in unfamiliar repositories, and to removal or "dead code" cleanup.

**Does not apply:** Throwaway prototypes and spikes with no consumers; new isolated modules whose only integration point is being designed at the same time; purely local refactors fully covered by fast tests with no externally visible behavior change, where the test suite already encodes the relevant context.

**High-risk contexts:** Production data stores; authentication, authorization and cryptography paths; billing, payroll and financial calculations; safety-related or regulated software; cross-team platform components; configuration consumed by multiple environments; and emergency changes made during incidents, where pressure to act is highest and context is thinnest.

**Requires qualified human judgment:** Changes to safety-critical or certified software, changes whose consumers cannot be enumerated (public SDKs, open data feeds), removal of controls whose regulatory purpose is unclear, and any case where the gathered context reveals that the requested change conflicts with an existing obligation.

## D. Preconditions and required context

- The concrete change request and its acceptance criteria, so investigation can be bounded to what the change touches.
- Access to the repository history, tests, build scripts, CI definitions and deployment configuration for the affected component, or an explicit note of what cannot be inspected.
- A consumer inventory: direct callers found by search or code intelligence, indirect consumers (reflection, string-keyed lookups, generated clients, scheduled jobs, data exports) and external parties.
- Knowledge of runtime-only behavior: feature flags, environment overrides, secrets injection points, and any production telemetry that shows how the code path is actually exercised.
- The system's existing conventions for errors, logging, naming and layering, evidenced by more than one location.
- A rollback or containment path for the change, and who must be told if it fails.

## E. Decision framework

1. Classify the change by blast radius: local (one module, no external behavior change), shared (other modules or teams consume it), or boundary (external consumers, persistent data, security or money).
2. Locate the change point and read it in full, including the surrounding file, its tests and the recent commit history that explains why it looks the way it does.
3. Enumerate consumers with tooling first (references, call graphs, search for string keys and configuration names), then check runtime evidence such as logs, traces or usage metrics for paths static search cannot see.
4. Identify the invariants the current behavior provides to those consumers, and decide whether the change preserves, extends or breaks each one.
5. Confirm the build, test and deploy path by running the documented narrow checks; if the existing tests do not pin the behavior you are changing, add characterization tests first.
6. Record verified facts, assumptions and unknowns. For every unknown, decide whether it blocks the change, can be mitigated (flag, canary, expand-contract), or is accepted with a named owner.
7. Choose the change strategy that matches the residual uncertainty, make the change, and verify against consumers, not only the local unit.

| Blast radius | Minimum context before change | Typical strategy when unknowns remain |
| --- | --- | --- |
| Local | Read the change point, its tests and direct callers | Proceed; rely on existing tests |
| Shared | Plus consumer inventory, invariants and conventions; run affected test suites | Add characterization tests; staged rollout |
| Boundary | Plus runtime evidence, data and deployment path, owner consultation | Expand-contract, feature flag, canary, explicit rollback; escalate unresolved unknowns |

**Escalate when:** consumers cannot be enumerated; runtime evidence contradicts the code or documentation; the change would remove or weaken a security, privacy, financial or safety control whose purpose is not established; or the gathered context shows the requested change conflicts with another team's dependency.

**Record:** the blast-radius classification, the consumer list and how it was found, the invariants affected, commands run with results, unresolved unknowns with owners, and the rollback path - in the pull request description, change record or agent completion report.

## F. Implementation and execution guidance

- **Responsibilities:** The author owns gathering context proportional to blast radius and stating what was not inspected. Reviewers own challenging the consumer list and invariants, not only the diff. Component owners own keeping their consumer relationships discoverable. When an agent makes the change, the human or lead agent that accepts it owns confirming the agent's context claims against evidence.
- **Documentation:** Put the context summary where the next person will look: the pull request description for a single change, an architecture decision record when the context explains a non-obvious structure, and a codebase map when the exploration covered a whole subsystem. Update existing documents rather than creating parallel ones that will drift.
- **Review and approval:** Require a reviewer from the owning team for shared and boundary changes. Ask "who else reads this?" and "what does this look like at runtime?" as standard review questions. A green CI run is not a substitute for those answers.
- **Monitoring:** For shared and boundary changes, watch consumer-side signals after release - error rates on dependent services, downstream data-quality checks, support tickets - not just the changed service's own health. Keep the rollback path live until those signals settle.
- **Agent-specific practice:** Instruct agents to read repository instructions and the surrounding code before editing, to list files inspected and consumers found in their report, and to mark unrun checks as unrun. Treat an agent report that lists no consumers for a shared component as incomplete, not as evidence that none exist.

## G. Real-world examples

**Correct application:** A platform engineer is asked to rename a configuration key `db_timeout` to `database_timeout_ms` in a shared Helm chart. Before editing, she searches all repositories that consume the chart, finds two services that template the old key into environment variables and one runbook that tells on-call staff to tune it, adds the new key alongside the old one with a deprecation warning, updates the runbook and removes the old key two releases later.

**Incorrect application:** A coding agent is asked to fix a failing unit test in a payments module. It sees an unused-looking helper that rounds amounts half-even, replaces it with the language's default rounding to simplify the code, and the test passes. The helper was invoked by name from a reconciliation job in another repository, and month-end ledger totals drift by a few cents per thousand transactions before finance notices.

**Borderline situation:** A developer changes the wording of an error message in an internal CLI. Normally this is local, but a quick search shows an operations script that parses the message text to decide whether to retry. The developer cannot tell whether other scripts outside source control do the same. A reasonable path is to keep the old prefix, add structured exit codes, and announce the change.

**High-risk situation:** During a production incident at a bank, an engineer proposes dropping a database index that appears to slow writes. Nobody on the call knows which nightly regulatory report relies on it. Under incident pressure the right move is to apply a reversible mitigation, such as throttling the batch writer, and defer the index change until the report owner confirms impact.

**Conflicting principles:** A security team wants an exposed debugging endpoint disabled immediately after a vulnerability report. Full consumer analysis would take days. Security at trust boundaries takes precedence for active exposure: disable the route behind a feature flag now, log any calls that are refused, and use those logs as the context-gathering step that decides whether removal becomes permanent.

**Harmful mechanical application:** A team adopts a rule that every pull request must include a full dependency map before review. Engineers spend hours producing diagrams for one-line typo fixes, reviewers stop reading the maps, and the genuinely risky schema change that month ships with a copied, outdated map nobody checked. The ritual consumed the attention it was meant to direct.

## H. Trade-offs and limitations

**Benefits:** Fewer regressions in consumers the author did not own; faster incident diagnosis because changes arrive with stated assumptions; preservation of conventions that keep the system intelligible; and better-calibrated reviews, since reviewers can check stated context rather than reconstruct it.

**Costs:** Investigation time before visible progress; dependence on tooling and access that may not exist (cross-repository search, production telemetry); and a risk of analysis paralysis when the consumer set is genuinely unbounded. Context also decays: a map gathered last quarter may be wrong today.

**Overapplication:** Demanding boundary-level investigation for local changes; refusing to change code until its full history is understood; treating every existing convention as intentional and therefore untouchable; and using "we don't understand it yet" as an indefinite reason to avoid needed work.

**Justified exceptions:** Active security exposure or safety hazard where delay causes more harm than an uninformed but reversible containment step; isolated experimental branches never merged to shared code; and changes where strong automated checks (comprehensive consumer contract tests, type-system guarantees) already encode the relevant context.

**Exception approval and record:** The change owner may self-approve exceptions for local changes. For shared or boundary changes, the component owner or incident commander approves, and the record states what context was skipped, why, which containment or rollback was in place, and when the deferred investigation will be completed.

## I. Failure modes

### Failure mode: Diff-only reasoning
- **Description:** The author or reviewer evaluates only the lines changed and the immediately visible tests, assuming the rest of the system is unaffected.
- **Root cause:** Review tools show small windows of code; time pressure rewards quick approval; local tests give false reassurance.
- **Warning signs:** Pull requests with no description of consumers; reviews that only comment on style; changes to shared code approved by someone outside the owning team.
- **Consequences:** Breakage in callers, jobs or partner integrations that surfaces after release and is traced back slowly.
- **Prevention:** Make "who consumes this and how do you know?" a required review question for shared and boundary changes; require owning-team review.
- **Detection:** Post-release incidents whose root cause is an unanticipated consumer; downstream test failures in other repositories after merge.
- **Recovery:** Roll back or add a compatibility shim, then add a test for the missed consumer and record it in the component's documentation.

### Failure mode: Assumed dead code
- **Description:** Code, configuration or data that appears unused is removed without proving it has no consumers.
- **Root cause:** Static search misses dynamic invocation, string-keyed configuration, scheduled jobs, external callers and seasonal paths such as year-end processing.
- **Warning signs:** Removal justified only by "no references found"; no runtime observation period; the code has unusual names or comments warning against change.
- **Consequences:** Failures that appear weeks later when a rare path executes, often in finance, compliance or disaster-recovery flows.
- **Prevention:** Combine static search with runtime evidence (instrument the path and log calls for a full business cycle) before deletion; deprecate before removing.
- **Detection:** Errors referencing missing symbols or keys; alerts from scheduled jobs; audit findings for missing reports.
- **Recovery:** Restore from version control, add instrumentation, and repeat the removal with a proper observation window.

### Failure mode: Documentation trusted over behavior
- **Description:** The change is designed against what the README, wiki or architecture diagram says rather than what the code and runtime do.
- **Root cause:** Documentation is easier to read than code; it was accurate once and nobody updated it.
- **Warning signs:** Diagrams older than recent major changes; documented commands that fail; deployment configuration that the docs do not mention.
- **Consequences:** Changes that are correct for the described system and wrong for the real one; time lost to unexpected build or deploy failures.
- **Prevention:** Treat code, tests and runtime evidence as authoritative; verify documented commands by running them; flag stale documents as part of the change.
- **Detection:** Discrepancies found during review or deployment; repeated "the docs are wrong" comments.
- **Recovery:** Correct the document in the same change, or open a tracked issue owned by the component owner.

### Failure mode: Agent context starvation
- **Description:** An AI agent edits files using only the context in its prompt or the few files it opened, producing a confident change that ignores repository conventions and consumers.
- **Root cause:** Limited context windows, prompts that name only the target file, and no instruction to explore or report what was inspected.
- **Warning signs:** Agent reports that list no files inspected beyond those changed; new helpers that duplicate existing ones; altered public signatures with no mention of callers.
- **Consequences:** Convention drift, duplicated logic and consumer breakage, plus erosion of reviewer trust in agent output.
- **Prevention:** Require agents to read instruction files and surrounding code first, to report consumers found and checks run, and to stop when consumers cannot be determined.
- **Detection:** Review checks comparing the agent's stated inspections against the diff; static analysis for duplicate helpers.
- **Recovery:** Reject the change, give the agent the missing context or a codebase map, and re-run with explicit consumer-verification steps.

## J. Verification and acceptance

- Was the change classified by blast radius, and does the classification survive a reviewer's challenge?
- Does the change description list consumers and explain how they were found, including runtime-only paths where relevant?
- Are the invariants the change preserves or breaks stated, with breaking changes paired with a migration path?
- Were the documented build and test commands actually run, and are skipped checks declared?
- Are unknowns listed with owners and mitigations rather than omitted?

**Evidence required:** The change description or report containing the consumer list and discovery method, test and build command output, characterization tests where behavior was previously unpinned, and for boundary changes the rollback plan and post-release monitoring signals.

**Accept when:**
- Context depth matches blast radius and the reviewer could not identify a material consumer the author missed.
- Behavior relied on by consumers is pinned by tests or explicitly migrated.
- Unknowns are recorded with containment and an owner.

**Reject when:**
- A shared or boundary change has no consumer analysis.
- Removal of code or configuration rests only on absence of static references.
- Claimed checks cannot be reproduced, or the description contradicts the diff.

## K. Metrics and indicators

- **Change failure rate attributable to unknown consumers:** Of changes that caused incidents or rollbacks, the share whose post-incident analysis names an unanticipated consumer or undocumented behavior. Measure by tagging post-incident reviews with a cause category. **Misuse risk:** Teams may avoid tagging to look better; treat it as a learning signal, never as an individual performance measure.
- **Consumer-analysis coverage for shared changes:** Share of merged changes touching designated shared components whose description includes a consumer list. Measure by sampling pull requests monthly. **Misuse risk:** Coverage rewards the presence of a list, not its accuracy; pair it with spot checks of a few lists against search results.
- **Characterization-before-change rate:** Share of changes to previously untested legacy code that add tests pinning current behavior before altering it. Measure from review sampling. **Misuse risk:** Can encourage brittle snapshot tests that freeze accidental behavior.

**Limitations:** These metrics observe process, not outcome certainty. A low incident count can reflect a quiet period rather than good practice, and delivery stability measures need organizational context to interpret (source: dora-research). Use them in retrospectives, not as targets.

## L. Relationships with other principles

- [Understand the process before automating it](process-understanding-before-automation.md)
- [Explicit contracts](explicit-contracts.md)
- [Prefer reversible decisions under uncertainty](reversible-decisions.md)
- [Test risk, not lines](test-risk-not-lines.md)
- [Security at trust boundaries](security-at-trust-boundaries.md)

**Distinction:** This principle concerns understanding an existing technical system - its code, consumers, configuration and runtime behavior - before modifying it. [Understand the process before automating it](process-understanding-before-automation.md) concerns understanding the human and business workflow, including exceptions, controls and tacit work, before encoding it in software or agents. When an automation project modifies an existing system, both apply: process understanding decides what to build, and context before change governs how the existing system is altered to build it.

**Precedence:**
- Active security or safety exposure outranks full context gathering; contain reversibly first, then gather context before any permanent change.
- Where [Explicit contracts](explicit-contracts.md) exist and are enforced by tests, they reduce the context needed; where they are missing, this principle requires discovering the implicit contract before changing it.
- When context cannot be completed in the time available, [Prefer reversible decisions under uncertainty](reversible-decisions.md) governs the choice of change strategy.
- Explicit user requirements, law and safety constraints are never overridden by an existing convention discovered during context gathering; conflicts are escalated, not silently resolved either way.

## M. Related E2 knowledge

- Skills: [codebase-knowledge-acquisition](../skills/codebase-knowledge-acquisition/SKILL.md) for mapping an unfamiliar system with cited evidence; [refactoring](../skills/refactoring/SKILL.md) and its [refactoring catalogue](../skills/refactoring/references/refactoring-catalogue.md) for characterization tests, seams and expand-contract; [code-review](../skills/code-review/SKILL.md) and its [reviewer checklist](../skills/code-review/references/reviewer-checklist.md) for reviewing change in context; [technical-debt-management](../skills/technical-debt-management/SKILL.md) for deciding when accumulated unknowns justify investment; [agent-engineering](../skills/agent-engineering/SKILL.md) and its [change hygiene reference](../skills/agent-engineering/references/change-hygiene.md) for agent change discipline.
- Workflows: [requirement-to-verified-delivery](../workflows/requirement-to-verified-delivery.json) for the delivery path where this principle is applied before design and implementation; [incident-to-restoration](../workflows/incident-to-restoration.json) for emergency changes where context is thin.
- Sectors: [software-saas](../sectors/software-saas/README.md) and [banking-financial-services](../sectors/banking-financial-services/README.md), where shared platforms and ledger code make unknown consumers especially costly.
- Scenarios: `PRN-context-before-change-01`, `PRN-context-before-change-02`, `PRN-context-before-change-03`.

## N. Evidence and references

- **professional-guidance** (source: google-engineering-practices) - Supports reviewing a change in the context of the whole file and the whole system, and rejecting changes that degrade overall code health. - Written for Google's review culture; review depth and tooling assumptions may not transfer directly.
- **professional-guidance** (source: feathers-legacy-code) - Supports pinning existing behavior with characterization tests and using seams before modifying code whose intent is undocumented. - A practitioner book; techniques must be adapted to language, architecture and risk.
- **normative-standard** (source: iso-42010) - Supports describing a system through multiple viewpoints addressing different stakeholders' concerns, which is why one view is insufficient context. - Only the public overview was used; conformance claims need the purchased text.
- **community-practice** (source: c4-model) - Supports recording gathered context at system, container and component levels so it is reusable. - A notation, not a standard; use only the levels the reader needs.
- **empirical-research** (source: dora-research) - Supports tracking change failure rate as an outcome signal for change safety. - Measures are organizational and should not be used to rank teams or individuals.
- **e2-recommendation** - The blast-radius classification, the minimum-context table, the precedence rules, the agent-specific practices and the metrics are E2's own synthesis; they are judgment aids, not requirements from the cited sources.
