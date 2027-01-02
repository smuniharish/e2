# Explicit contracts

## A. Principle definition

**Definition:** Every interface that another component, team, organization or agent relies on should state its obligations explicitly: accepted inputs, produced outputs, invariants, error semantics, timing and ordering guarantees, compatibility and versioning policy, and who owns the interface. The contract is written down in a form both sides can check, ideally machine-verifiable.

**Requires:** A single authoritative definition of each relied-upon interface (schema, specification, agreement or documented policy); stated semantics for edge cases such as null versus absent, empty versus missing, duplicates, retries and partial failure; a compatibility policy that says what changes are breaking; tests or checks that fail when either side violates the contract; and a named owner who approves changes to it.

**Prohibits or discourages:** Relying on observed behavior that was never promised; communicating interface semantics only through example payloads or tribal knowledge; changing a relied-upon interface without assessing consumers; and leaving error behavior undefined so each consumer guesses.

**Boundaries:** The principle covers the content and enforcement of obligations at an interface - between modules, services, data producers and consumers, AI tools and the models that call them, and commercial parties. Who is accountable when work or responsibility passes from one owner to another is governed by a sibling principle on handoffs.

**Does not mean:** Formal specification of every internal function, heavyweight legal agreements between teams, or freezing interfaces forever. Private implementation details should stay implicit so they remain free to change; explicitness is reserved for what others depend on.

## B. Rationale and foundations

An interface that is relied upon always has a contract; the only question is whether anyone can see it. When it is implicit, consumers infer it from current behavior, and every behavior they observe - field order, timing, an error message string, the fact that a list happens to be sorted - becomes something a change can break. Parnas's argument for information hiding is the other side of the same coin: a module should expose a deliberately chosen interface and hide decisions likely to change, which only works if the interface is stated (source: parnas-modularity). Liskov's substitution work gives the test for behavioral compatibility: a replacement must honor the obligations callers were promised, not merely match a type signature (source: liskov-substitution).

Industry API guidance converges on the same mechanics. Semantic Versioning requires a declared public API and reserves major versions for incompatible changes (source: semver). Microsoft's and Google's API guidelines define consistent error models, versioning and compatibility rules so consumers do not have to reverse-engineer them (source: microsoft-api) (source: google-aip). Schema registries make compatibility checkable before a producer deploys, rather than after consumers fail (source: confluent-schema-registry-docs). In commercial agreements, terms are read by the parties' common intention or by how a reasonable person would understand them, so ambiguity hands interpretation to someone else (source: unidroit-principles). Agent builders face the same problem with tool definitions: a model can only use a tool correctly if its description and parameters state what it does and what it returns (source: anthropic-building-effective-agents).

Short-term risks of ignoring the principle: integration failures discovered in production, retries that duplicate payments because idempotency was never promised, data pipelines silently dropping records after a producer renames a field, and disputes over what a supplier owed. Long-term risks: every change requires coordinating with every consumer because no one knows what is safe; interfaces ossify; teams build defensive adapters and duplicate validation; and the organization cannot evolve its architecture without large, risky migrations.

## C. Scope and applicability

**Applies:** Public and internal APIs, event and message schemas, data products and pipeline outputs, shared libraries and SDKs, configuration formats consumed by other teams, file exchanges with partners, tool and function-calling definitions for AI agents, service level commitments, and commercial agreements that define deliverables and acceptance.

**Does not apply:** Private functions and modules whose only callers change in the same commit; exploratory prototypes without consumers; and conversations where obligations are deliberately left open during discovery, provided nobody builds on them yet.

**High-risk contexts:** Payment, ledger and billing interfaces; identity and authorization tokens; regulatory reporting feeds; safety-related signals between devices; externally published APIs with unknown consumers; interfaces crossing organizational or legal boundaries; and agent tools that can change external state.

**Requires qualified human judgment:** Contract terms with legal effect, which need counsel; breaking changes to published interfaces with external customers; error semantics that determine financial or safety outcomes; and conflicts between a technical contract and a commercial agreement covering the same interface.

## D. Preconditions and required context

- An inventory of consumers and how they use the interface, or an explicit statement that consumers are unknown and the interface must be treated as public.
- The current behavior, including edge cases, captured by tests or traffic samples, so the explicit contract does not accidentally differ from what consumers already rely on.
- A chosen specification format appropriate to the interface (for example OpenAPI, AsyncAPI, protobuf, JSON Schema, a data contract template, or a written agreement).
- A compatibility policy: what counts as additive, what counts as breaking, how long deprecated elements remain, and how consumers are notified.
- A named interface owner with authority to approve changes and resolve disputes about meaning.
- A place where the contract is published and versioned so both sides read the same text.

## E. Decision framework

1. Identify whether others rely on the interface. If not, keep it private and stop; if so, continue.
2. Determine the consumer set and how far it can be enumerated; unknown consumers raise the formality required.
3. Write or extract the contract: inputs, outputs, invariants, error model, ordering, idempotency, timing and limits, with explicit treatment of null, empty, absent and duplicate cases.
4. Reconcile the written contract with actual current behavior; where they differ, decide deliberately which is right and treat any change as a compatibility decision.
5. State the compatibility and deprecation policy and classify any pending change as additive or breaking against it.
6. Add enforcement: schema validation at the boundary, contract tests on the provider, consumer-driven tests where consumers are known, and automated breaking-change detection in CI.
7. Assign the owner and publish the contract with its version; require owner approval for changes.
8. For breaking changes, plan parallel running, migration support and a removal date communicated to consumers.

```
Is the interface relied on outside the change that defines it?
|-- No  -> keep private; no explicit contract required
`-- Yes -> Are consumers enumerable and internal?
         |-- Yes -> written schema + provider and consumer tests + owner approval for change
         `-- No  -> published versioned spec + compatibility policy + automated breaking-change
                    detection + deprecation window + change notice
                    `-- Does the interface carry money, identity, safety or legal effect?
                        `-- Yes -> add independent review and explicit error/idempotency semantics
```

**Escalate when:** a change is breaking for consumers who cannot be contacted; the written contract and actual behavior disagree in a way that affects money, safety, identity or legal obligations; two contracts (for example an API specification and a customer agreement) promise different things; or an interface owner cannot be identified.

**Record:** the contract version, the compatibility classification of each change, consumer impact assessment, test and breaking-change check results, owner approval, and for breaking changes the migration plan and notification evidence.

## F. Implementation and execution guidance

- **Responsibilities:** The interface owner maintains the contract, approves changes and adjudicates meaning. Providers must not ship behavior that violates the contract; consumers must not depend on behavior the contract does not promise. Where agents generate or consume interfaces, the human or lead agent integrating the work checks contract conformance before accepting it.
- **Documentation:** Keep the contract in version control next to the code or data it governs, in a machine-readable form where one exists, with human-readable notes for semantics that schemas cannot express (ordering, idempotency, error meaning). For commercial contracts, maintain an obligation register that translates clauses into checkable obligations with owners.
- **Review and approval:** Review contract changes before implementation, with at least one real consumer for new or changed interfaces. Breaking changes need owner approval and, for external consumers, product or account management sign-off.
- **Monitoring:** Track contract violations at runtime (schema validation failures, unexpected error codes, dead-letter volume), usage of deprecated elements, and consumer-side failure rates after provider releases.
- **Error semantics:** Define a consistent error model - which failures are retryable, which are the caller's fault, what partial success looks like - because undefined error behavior is where most hidden contracts live.

## G. Real-world examples

**Correct application:** A data platform team publishes an orders event with a data contract that states each field's type, nullability, meaning and the guarantee that `order_id` is unique per event version. Schema registry compatibility checks block a producer change that would rename a field, and the team instead adds the new field, dual-writes for a quarter, then removes the old one after downstream owners confirm migration.

**Incorrect application:** A payments API returns HTTP 500 for both transient database timeouts and permanently invalid card tokens. The documentation says only "retry on error". A merchant's client retries invalid-token requests aggressively, triggering card-network fraud flags, while another merchant stops retrying timeouts and loses valid sales. Neither behavior violated anything written down.

**Borderline situation:** Two internal teams share a utility library used by four services, all deployed from one monorepo with a shared test suite. A full published specification would add little, because all consumers are compiled and tested together. Type signatures, docstrings for edge cases and the shared tests are a sufficient contract, but if the library is ever published externally the policy must be revisited.

**High-risk situation:** A hospital integration engine passes medication orders from an electronic record to a pharmacy system. The dose unit field was assumed to be milligrams by one side and could be micrograms by the other. Making units explicit in the message contract, validating them at the boundary, and requiring clinical safety review of any change is mandatory, not optional polish.

**Conflicting principles:** A startup wants to ship a public API quickly; versioned specifications, compatibility tooling and deprecation policy feel heavy. Minimum sufficient complexity argues for less ceremony. The resolution is to keep the API surface small and explicitly label it beta with no compatibility promise, while still documenting error semantics, then adopt the full policy before declaring general availability.

**Harmful mechanical application:** A governance team requires a signed interface agreement and versioned OpenAPI document for every internal function exposed between two classes in the same service. Developers create hundreds of documents nobody reads, refactoring slows to a crawl, and the few interfaces genuinely consumed by other teams get no more attention than the trivial ones.

## H. Trade-offs and limitations

**Benefits:** Independent evolution of providers and consumers; integration failures caught in CI instead of production; faster onboarding for new consumers; clearer dispute resolution; and safer use of interfaces by AI agents, which cannot ask clarifying questions mid-call.

**Costs:** Authoring and maintaining specifications; tooling for validation and breaking-change detection; slower changes to published interfaces; and the risk that a specification drifts from behavior if it is not enforced by tests.

**Overapplication:** Specifying private internals, which freezes implementation details; demanding versioned specifications for interfaces with one co-deployed consumer; and treating the existence of a schema as proof that semantics such as ordering and idempotency are defined.

**Justified exceptions:** Early discovery work explicitly marked unstable with no compatibility promise; interfaces whose provider and all consumers are always changed and tested together; and emergency fixes that must change behavior immediately, provided the contract is updated and consumers informed promptly afterwards.

**Exception approval and record:** The interface owner approves exceptions. The record states which contract elements are deferred, what stability label consumers see, and the condition (for example general availability or a second consuming team) that ends the exception.

## I. Failure modes

### Failure mode: Hidden contract through observed behavior
- **Description:** Consumers depend on behavior the provider never promised, such as ordering, default values or error text, and a provider change breaks them.
- **Root cause:** No written contract, or one silent on the relevant behavior, so consumers learned from responses.
- **Warning signs:** Consumers parse error messages; integration code includes comments like "API seems to return..."; provider changes cause surprise failures.
- **Consequences:** Outages and data errors in consumers; provider teams become afraid to change anything.
- **Prevention:** Specify edge-case semantics explicitly, randomize or document unspecified behavior, and publish what is deliberately not guaranteed.
- **Detection:** Consumer-driven contract tests that fail on provider changes; incident reviews citing reliance on undocumented behavior.
- **Recovery:** Restore the old behavior temporarily, decide whether to adopt it into the contract or deprecate it, and communicate the decision with a timeline.

### Failure mode: Specification drift
- **Description:** A contract document exists, but the implementation no longer matches it.
- **Root cause:** The specification is maintained by hand and not checked in CI; urgent fixes bypass it.
- **Warning signs:** Generated clients fail against the live service; consumers report undocumented fields or codes; the spec file has not changed in many releases while the code has.
- **Consequences:** Consumers trust a false contract; disputes over which is authoritative.
- **Prevention:** Validate responses against the schema in tests; generate code or docs from one source; block merges where the contract and implementation diverge.
- **Detection:** Conformance tests, runtime schema validation sampling, and consumer bug reports.
- **Recovery:** Decide which side is correct, fix it, and add the missing conformance check.

### Failure mode: Unclassified breaking change
- **Description:** A change is shipped as compatible but breaks consumers, for example tightening validation, changing a default or making an optional field required.
- **Root cause:** No compatibility catalogue; reviewers judge only obvious changes such as removed fields as breaking.
- **Warning signs:** Minor version releases followed by consumer incidents; no automated compatibility check.
- **Consequences:** Broken integrations, emergency rollbacks, and loss of trust in versioning.
- **Prevention:** Maintain a compatible-versus-breaking catalogue; run automated breaking-change detection against the last released contract.
- **Detection:** Consumer error-rate spikes correlated with provider releases.
- **Recovery:** Roll back or re-release under a new major version with migration support.

### Failure mode: Vague agent tool contracts
- **Description:** Tools exposed to AI agents have terse names and descriptions with unclear parameters, side effects and error returns, so the model misuses them.
- **Root cause:** Tool definitions written as an afterthought for human developers rather than as contracts for a model.
- **Warning signs:** Agents calling tools with wrong argument formats; repeated retries of non-idempotent actions; tool outputs the agent misinterprets.
- **Consequences:** Wrong actions, duplicate side effects and wasted budget, sometimes with external impact.
- **Prevention:** Specify parameters with schemas, document side effects and idempotency, return structured errors that say whether retry is safe, and test tool use with evaluation cases.
- **Detection:** Agent traces showing malformed calls or repeated failures; evaluation regressions.
- **Recovery:** Tighten the tool contract, add validation that rejects ambiguous calls, and re-run evaluations before re-enabling the tool.

## J. Verification and acceptance

- Is there one authoritative, versioned contract for each interface others rely on, with a named owner?
- Does the contract define edge cases: null, empty, absent, duplicate, retry, partial failure and limits?
- Is there a compatibility policy, and has each pending change been classified against it?
- Do automated checks fail when provider behavior diverges from the contract or when a breaking change is introduced?
- For breaking changes, is there a migration plan with consumer notification?

**Evidence required:** The published contract and its version history; conformance and consumer test results; breaking-change detection output; owner approval; and for commercial agreements, the obligation register entries derived from the contract.

**Accept when:**
- Contract and implementation are checked against each other automatically.
- Error and edge-case semantics are written down, not inferred.
- Breaking changes follow the published deprecation policy.

**Reject when:**
- Consumers rely on undocumented behavior that the change alters.
- A specification exists but no check proves the implementation matches it.
- An interface owner cannot be named.

## K. Metrics and indicators

- **Contract coverage of relied-upon interfaces:** Share of interfaces with external or cross-team consumers that have a versioned, machine-checked contract. Measure from the service or data catalogue. **Misuse risk:** A thin schema counts as coverage while semantics stay undefined; sample contracts for edge-case completeness.
- **Consumer-breaking release rate:** Share of provider releases followed by a consumer incident attributed to the interface change. Measure from incident tagging. **Misuse risk:** Providers may resist acknowledging attribution; review jointly with consumers.
- **Contract violation rate at runtime:** Schema validation failures or unexpected error codes per thousand calls or records. **Misuse risk:** Suppressing validation lowers the number while increasing risk.

**Limitations:** Machine-checked contracts verify structure better than meaning; semantics such as ordering, idempotency and business rules still need tests and review. Metrics show the presence of mechanisms, not that the right obligations were chosen.

## L. Relationships with other principles

- [Accountability at handoffs](accountability-at-handoffs.md)
- [Context before change](context-before-change.md)
- [Security at trust boundaries](security-at-trust-boundaries.md)
- [Minimum sufficient complexity](minimum-sufficient-complexity.md)
- [Failures are normal](failures-are-normal.md)

**Distinction:** This principle defines what each side of an interface must provide and may rely on: inputs, outputs, invariants, error semantics and compatibility. [Accountability at handoffs](accountability-at-handoffs.md) defines who owns a piece of work or responsibility at each moment as it moves between people, teams, systems or agents, and how the receiver accepts it. A contract can be perfectly explicit while nobody owns the item in flight; a handoff can have a clear owner while the content passed is ambiguous. Interfaces that carry work between owners need both.

**Precedence:**
- Validation required by [Security at trust boundaries](security-at-trust-boundaries.md) applies even where a contract promises well-formed input; contracts never replace boundary enforcement.
- [Minimum sufficient complexity](minimum-sufficient-complexity.md) decides how formal a contract must be; it never permits leaving relied-upon error semantics undefined.
- When a technical contract and a legal agreement conflict, the legal agreement governs external obligations until counsel and the owner reconcile them.
- [Failures are normal](failures-are-normal.md) requires the contract to define failure behavior; a contract that describes only success is incomplete.

## M. Related E2 knowledge

- Skills: [api-engineering](../skills/api-engineering/SKILL.md) and its [versioning and compatibility reference](../skills/api-engineering/references/versioning-and-compatibility.md) for contract-first design, error models and breaking-change detection; [data-quality-engineering](../skills/data-quality-engineering/SKILL.md) and its [data contracts and schema evolution reference](../skills/data-quality-engineering/references/data-contracts-and-schema-evolution.md) for producer-consumer data contracts; [software-design](../skills/software-design/SKILL.md) and its [interfaces, patterns and substitutability reference](../skills/software-design/references/interfaces-patterns-and-substitutability.md) for module interfaces; [specification-driven-development](../skills/specification-driven-development/SKILL.md) for testable specifications; [legal-contract-management](../skills/legal-contract-management/SKILL.md) and its [obligation register reference](../skills/legal-contract-management/references/obligation-register-and-lifecycle.md) for commercial obligations; [llm-engineering](../skills/llm-engineering/SKILL.md) for structured outputs and tool-calling contracts.
- Workflows: [requirement-to-verified-delivery](../workflows/requirement-to-verified-delivery.json) for specifying and verifying interfaces in delivery; [contract-to-obligation](../workflows/contract-to-obligation.json) for commercial agreements turned into tracked obligations.
- Sectors: [healthcare-provider](../sectors/healthcare-provider/README.md) and [banking-financial-services](../sectors/banking-financial-services/README.md), where message semantics carry safety and financial consequences.
- Claims: `CLM-032` on schema registry default compatibility checking.
- Scenarios: `PRN-explicit-contracts-01`, `PRN-explicit-contracts-02`, `PRN-explicit-contracts-03`.

## N. Evidence and references

- **professional-guidance** (source: parnas-modularity) - Supports exposing a deliberately chosen interface and hiding decisions likely to change. - A foundational academic paper on decomposition, not an empirical study; it does not prescribe specification formats.
- **professional-guidance** (source: liskov-substitution) - Supports judging compatibility by behavioral obligations callers rely on, not only signatures. - A foundational paper framed for type hierarchies; applying it to services and data is an E2 extension.
- **normative-standard** (source: semver) - Supports declaring a public API and reserving major versions for incompatible changes. - Applies only where Semantic Versioning is adopted; it does not define what counts as breaking for a given domain.
- **professional-guidance** (source: microsoft-api) - Supports consistent error models, versioning and compatibility rules for REST APIs. - Organization-specific guidelines; adapt to local conventions.
- **professional-guidance** (source: google-aip) - Supports explicit API design rules, including compatibility guidance. - Written for Google APIs; not all rules suit other ecosystems.
- **official-technical-documentation** (source: confluent-schema-registry-docs) - Supports automated compatibility checking of schemas before producers deploy. - Product-specific; compatibility modes and defaults vary by tool and version.
- **vendor-recommendation** (source: anthropic-building-effective-agents) - Supports treating tool definitions as interfaces that need clear parameters, edge cases, input formats and boundaries from other tools, tested with example inputs. - Vendor practitioner guidance for LLM tool use; it does not cover versioning or compatibility.
- **legal-regulatory** (source: unidroit-principles) - Supports that ambiguous commercial terms are interpreted by common intention or a reasonable person's understanding, so explicit terms reduce interpretive risk. - Soft law that applies when parties choose it; national law and counsel govern actual agreements.
- **e2-recommendation** - The decision tree, the edge-case checklist, the treatment of agent tool definitions as contracts, the precedence rules and the metrics are E2's own synthesis from the cited sources and E2's API, data and design skills.
