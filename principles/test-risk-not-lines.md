# Test risk, not lines

## A. Principle definition

**Definition:** Decide what to verify, how deeply and in what form by asking what could go wrong, how likely it is and how much harm it would cause, then derive tests from requirements, invariants, trust boundaries and known failure modes. Coverage percentages are a diagnostic for finding untested code, never the goal; a suite is adequate when the riskiest behaviors have tests with oracles strong enough to fail when the behavior is broken.

**Requires:**
- A short risk analysis for the change or system: which behaviors matter most, which are most likely to break and what each failure would cost.
- Tests traced to requirements, invariants and failure modes, including negative, boundary, concurrency and error-path cases where those are where the risk lives.
- Oracles that check outcomes precisely enough to detect a wrong result, not merely that code ran without throwing.
- Verification techniques chosen to match the risk: example tests, property-based tests, contract tests, fault injection, security testing, model checking, review or production monitoring.
- Evidence that important tests can fail, such as watching them fail first, mutation analysis or deliberately injected faults.
- An explicit statement of what is not tested and why.

**Prohibits or discourages:**
- Setting or chasing a line or branch coverage number as the acceptance criterion for quality.
- Tests that execute code without meaningful assertions, or that assert only that a mock was called.
- Spending most of the testing effort on simple, low-consequence code while authorization, money movement, data loss or safety paths remain thin.
- Deleting or weakening a failing test to make a pipeline green.
- Treating a passing suite as proof that the untested risks do not exist.

**Boundaries:** This principle decides what verification is needed. [Correctness before optimization](correctness-before-optimization.md) uses the resulting oracle as a gate for performance work, [No unearned claims](no-unearned-claims.md) governs how the verification that was done is reported, and [Failures are normal](failures-are-normal.md) supplies the failure model that many of the highest-value tests come from.

**Does not mean:**
- Coverage tools are useless; uncovered code in a high-risk module is a useful finding.
- Low-risk code needs no tests; it needs proportionate ones.
- Risk analysis is a heavyweight document; for a small change it can be three sentences in a pull request.
- Where a regulation or safety standard mandates a structural coverage level, that obligation is waived; it applies in addition to risk-based test design.

## B. Rationale and foundations

Coverage measures which code a test run executed. It says nothing about whether anything checked the result. A suite can reach ninety percent line coverage with assertions that would pass on almost any output, while the one branch that enforces tenant isolation is executed with an input that never exercises the denial path. A larger suite also covers more lines simply by being larger, so a rising percentage can reflect test volume rather than better fault detection. Testing guidance has long stated that exhaustive testing is impossible, that defects cluster, and that effort should be prioritized by risk; the ISTQB foundation syllabus treats product risk analysis as a driver of test scope, technique and depth. Google's code review guidance asks reviewers whether the tests would actually fail when the code is broken, which is the question coverage cannot answer.

Risk-directed testing also changes which techniques are used. Property-based testing generates many inputs against a stated invariant and shrinks failures to minimal examples, which finds boundary defects that hand-picked examples miss. Distributed-systems testing under injected partitions and clock faults has repeatedly found safety violations in databases whose example tests passed. Application security standards such as OWASP ASVS enumerate verification requirements for authentication, access control and input handling because those failures are rarely exposed by happy-path tests.

Short-term risks of testing lines instead of risk include defects escaping in the exact paths that cause incidents, false confidence in a green build, reviewer attention spent on coverage deltas rather than test meaning, and brittle tests written only to touch code. Long-term risks include suites that are slow, expensive and trusted less each year, teams that learn to game the number, security and data-integrity defects that accumulate in the least-tested parts, and organizations that cannot explain to an auditor or regulator why they believed a critical behavior worked.

## C. Scope and applicability

**Applies:** Unit, integration, contract, end-to-end and exploratory testing of software; infrastructure and configuration changes; data pipelines and analytics transformations; machine-learning and AI agent evaluation, where the equivalent of coverage is benchmark breadth; business process controls testing in audit and compliance; and acceptance testing of purchased systems.

**Does not apply:** Throwaway prototypes and spikes that will not ship; documentation-only changes with no executable effect; and generated code whose generator is itself verified, provided the generated output is not hand-edited.

**High-risk contexts:** Authorization, authentication and multi-tenant isolation; payments, billing, ledgers and anything that moves money; data migrations and deletions; safety-related and medical functions; concurrency, retries and idempotency; cryptographic handling; AI systems that act on behalf of users or make decisions about people; and regulatory calculations such as tax or capital figures.

**Requires qualified human judgment:**
- Rating impact and likelihood where business, safety or legal consequences are unclear to engineers.
- Deciding that a residual untested risk is acceptable for release.
- Safety-related systems, where sector standards set verification methods and independence requirements that need specialist interpretation.
- Security testing of production systems or third-party services, which requires authorization and scoped rules of engagement.

## D. Preconditions and required context

- The requirements, acceptance criteria or user-visible promises the change affects, including implicit ones such as existing API behavior.
- The invariants the system must maintain: balances that must sum, permissions that must never widen, records that must not be lost or duplicated.
- The failure model: dependencies, timeouts, retries, concurrency and partial-failure behavior relevant to the change.
- The trust boundaries the change touches and the threats relevant to them.
- The history of defects and incidents in the affected area, because past escapes predict future ones.
- A test environment and data able to exercise the risky paths, including permissions, realistic volumes and fault injection where needed.

## E. Decision framework

1. List the behaviors the change affects and the promises they carry: requirements, invariants, contracts and security or safety properties.
2. Rate each behavior for impact if it fails and likelihood of failure, using defect history, complexity, novelty and change size.
3. For each high or medium risk, name the concrete ways it could fail, including negative, boundary, concurrent and dependency-failure cases.
4. Choose a technique per failure mode that can actually detect it: example test, property-based test, contract test, fault injection, security test, static analysis, formal check, review or runtime monitor.
5. Write the tests with oracles that compare results to an independent expectation, and confirm each important test fails against a broken implementation.
6. Run coverage or mutation analysis as a diagnostic on the high-risk modules and investigate uncovered or surviving cases that matter.
7. Record what remains untested, why, and which control covers it instead, such as monitoring, feature flags or staged rollout.
8. Obtain approval for residual high risks from the accountable owner before release.
9. After release, feed escaped defects and incidents back into the risk ratings and the regression suite.

```text
Behavior affected by the change
|-- Impact if wrong is severe (money, data loss, security, safety, legal)?
|   |-- yes -> dedicated tests for negative and boundary paths, independent oracle,
|   |          evidence the tests fail when broken, plus a second technique
|   |          (property, fault injection, security test or formal check);
|   |          residual risk approved by owner
|   `-- no
|       |-- Likely to break (complex, new, frequently changed, past escapes)?
|       |   |-- yes -> focused example and boundary tests with meaningful assertions
|       |   `-- no  -> light tests or review; rely on existing suite and monitoring
|       `-- Change is config or infrastructure?
|           `-- yes -> test the effective behavior (policy evaluation, dry run, canary),
|                      not only the file syntax
```

**Escalate when:** a high-impact behavior cannot be tested before release; required test environments or data are unavailable; the team proposes releasing with known failing or skipped high-risk tests; a coverage mandate in a contract or standard conflicts with a risk-based plan; or security testing would touch systems the team is not authorized to test.

**Record:** the risk list with ratings, the failure modes considered, the technique and tests mapped to each, evidence that critical tests fail when the behavior is broken, coverage or mutation findings on risky modules, residual risks with their compensating controls and approvals, and the escaped defects fed back after release.

## F. Implementation and execution guidance

- **Responsibilities:** The author of a change owns its risk analysis and the tests for it. Reviewers check that the riskiest behaviors have meaningful tests and that no failing test was weakened. A quality or test engineering lead maintains shared risk ratings for systems and the suite's health. Product, security or safety owners rate impact where engineers cannot and approve residual risks.
- **Documentation:** Keep the risk analysis proportionate: a few lines in the pull request for small changes, a test plan for larger ones, and traceability from requirements to tests where regulation or safety standards require it. Name tests after the behavior or invariant they protect so failures explain themselves.
- **Review and approval:** Review test meaning, not test count. Ask which failure each test would catch, whether its assertion would notice a wrong answer, and what the highest-impact path is and where its test lives. Releases with accepted residual high risks need sign-off by the accountable owner.
- **Monitoring:** Track escaped defects by area and cause, flaky tests and their quarantine age, and mutation scores or fault-injection results on critical modules. Production monitoring and alerts cover risks that testing cannot reach economically.
- **Agent execution:** An AI agent making a change identifies the riskiest behaviors it touched, writes or runs tests aimed at them, demonstrates that a new test fails without the fix where practical, and reports what it did not test. It does not add assertion-free tests to satisfy a coverage gate and does not disable failing tests.
- **Coverage gates:** Where a coverage gate exists, use it as a floor on risky modules or a signal of newly untested code, not as a global target, and pair it with review of assertion quality.

## G. Real-world examples

**Correct application:** A payments team adds partial refunds. Their risk list ranks double refunds, refunds exceeding the captured amount and currency rounding as severe. They write property-based tests asserting that total refunds never exceed captures across random sequences, a concurrency test for simultaneous refund requests, and an idempotency test on retries. Coverage of the module ends at seventy-eight percent and the release proceeds.

**Incorrect application:** A platform team enforces a ninety percent line coverage gate. An engineer adds tenant filtering to a reporting API and raises coverage with tests that call every function using an administrator account. No test requests another tenant's report as an ordinary user. The gate passes, and a customer later discovers they can read a competitor's usage data.

**Borderline situation:** A marketing operations team changes the lead-scoring rules in its automation platform. The impact of a wrong score is moderate and reversible, but sales compensation partly depends on lead allocation. Testing every rule combination is impractical, so they test boundary scores around routing thresholds and monitor allocation shares for two weeks, accepting some residual risk with the sales operations owner's agreement.

**High-risk situation:** A medical device manufacturer updates infusion-rate calculation firmware. The applicable safety standard requires specified verification activities and structural coverage evidence. The team meets those obligations and also derives tests from the hazard analysis, including sensor-fault, unit-conversion and maximum-dose cases, with independent review. Coverage alone would not have demonstrated that dose limits hold under sensor faults.

**Conflicting principles:** A small team must ship a security patch for an actively exploited flaw the same day. [Minimum sufficient complexity](minimum-sufficient-complexity.md) and urgency argue against building new test harnesses. They write one targeted regression test reproducing the exploit, run the existing suite, release behind a staged rollout with monitoring, and schedule broader negative-path tests for the following sprint.

**Harmful mechanical application:** An internal audit function adopts "test risk" by requiring a formal risk matrix, traceability table and second-reviewer sign-off for every change, including copy edits on an intranet page. Engineers start batching changes to avoid the overhead, which makes each release larger and riskier. Proportionate analysis would have let trivial changes pass with a one-line note.

## H. Trade-offs and limitations

**Benefits:** Testing effort concentrates where defects cause the most harm. Tests carry meaning that reviewers and auditors can follow. Suites stay smaller and faster because low-value tests are not written just to move a number. Escaped defects decline in critical areas, and residual risk becomes an explicit, owned decision.

**Costs:** Risk analysis needs domain knowledge and time, and ratings are judgments that can be wrong. Property-based, fault-injection, mutation and security testing require skills and tooling. Without a single number, managers lose an easy dashboard and must review test quality more directly.

**Overapplication:** Demanding formal risk documentation for trivial or instantly reversible changes; refusing to use coverage data at all; using "this is low risk" to justify no tests for code that later becomes critical; or spending weeks on exotic techniques for a behavior with modest impact.

**Justified exceptions:** Emergency fixes may ship with a narrow regression test and compensating controls, with broader tests scheduled. Prototypes and experiments behind flags may defer tests until promotion. Third-party components may rely on supplier evidence plus integration tests at the boundary rather than internal tests.

**Exception approval and record:** The accountable product or service owner approves releasing with an untested or partially tested high-risk behavior, and the security or safety owner joins when their domain is affected. The record names the behavior, why it was not tested, the compensating controls, the approver and the date by which the test will exist.

## I. Failure modes

### Failure mode: Coverage theater
- **Description:** Tests are written to execute lines and raise the coverage figure rather than to detect failures.
- **Root cause:** A coverage target used as the acceptance criterion or as a team performance measure.
- **Warning signs:** Tests with no assertions or only mock-call assertions; coverage rising while escaped defects do not fall; tests named after methods rather than behaviors.
- **Consequences:** False confidence, slower suites and defects escaping from code that is fully "covered".
- **Prevention:** Use coverage as a diagnostic on risky modules, review assertion quality and stop using coverage as a performance measure.
- **Detection:** Mutation analysis showing many surviving mutants in well-covered code; reviewer sampling of test assertions.
- **Recovery:** Remove or strengthen hollow tests, re-derive tests from the risk list and replace the global target with risk-based criteria.

### Failure mode: Happy-path-only verification
- **Description:** Tests confirm that valid requests succeed but never check that invalid, unauthorized, concurrent or failing cases are handled correctly.
- **Root cause:** Tests written from the implementation outward rather than from requirements, threats and failure modes.
- **Warning signs:** No tests with a second user, expired credentials, duplicate submissions, timeouts or malformed input.
- **Consequences:** Authorization bypasses, duplicate transactions, data corruption under retry and unhandled dependency failures in production.
- **Prevention:** For every high-risk behavior, list the negative and failure cases first and require at least one test per case.
- **Detection:** Security testing, fault injection and review checklists that ask for denial-path and error-path tests.
- **Recovery:** Add the missing negative tests, fix the defects they find and add the case type to the review checklist.

### Failure mode: Weak or circular oracle
- **Description:** The test's expected value is computed by the same logic under test or copied from current output, so it cannot detect a wrong answer.
- **Root cause:** Snapshot or golden-file tests accepted without review; expected values generated by calling production code.
- **Warning signs:** Snapshot updates approved in bulk; tests that always pass after any change to the calculation.
- **Consequences:** Incorrect results are locked in as expected behavior and regressions go unnoticed.
- **Prevention:** Derive expected values independently, from specifications, hand-calculated cases, reference implementations or invariants.
- **Detection:** Deliberately break the logic and check that the test fails; review snapshot diffs individually.
- **Recovery:** Rebuild expectations from an independent source and re-examine releases that relied on the circular test.

### Failure mode: Stale risk model
- **Description:** Risk ratings and the resulting test focus reflect the system as it was, not as it is.
- **Root cause:** Ratings set once and never updated after new features, integrations or incidents.
- **Warning signs:** Escaped defects concentrated in areas rated low; incidents in components added after the last review.
- **Consequences:** Effort protects yesterday's risks while new ones go untested.
- **Prevention:** Revisit ratings when architecture, data sensitivity or usage changes and after every significant incident.
- **Detection:** Escape analysis comparing where defects occur with where tests concentrate.
- **Recovery:** Re-rate affected areas, add tests for new high-risk behaviors and adjust review attention.

## J. Verification and acceptance

- Which behaviors in this change carry the highest impact if wrong, and where are their tests?
- Would each of those tests fail if the behavior were broken, and has that been demonstrated?
- Are negative, boundary, concurrent and dependency-failure cases covered where the risk lies there?
- Are oracles independent of the code under test?
- What is deliberately untested, and which control covers it instead?
- Did coverage or mutation analysis on risky modules reveal gaps that were investigated?
- Who approved any residual high risk?

**Evidence required:** the risk list with ratings, mapping from failure modes to tests or other controls, test results, evidence that critical tests fail when broken, diagnostic coverage or mutation findings on risky modules, residual risks with approvals, and for regulated work the traceability the standard requires.

**Accept when:**
- Every high-impact behavior has at least one test with a meaningful, independent oracle.
- Negative and failure-path cases exist for authorization, money, data integrity and safety behaviors touched by the change.
- Untested risks are listed with compensating controls and an approver.
- Any mandated structural coverage level is met in addition to the risk-based tests.

**Reject when:**
- The only argument for adequacy is a coverage percentage.
- A high-risk path has no test that could fail when it is broken.
- Failing tests were disabled, skipped or weakened without an approved exception.
- The report claims verification that was not performed.

## K. Metrics and indicators

- **Escaped defects by risk area:** count and severity of defects found after release, grouped by the risk rating the area had before release. Measure from incident and defect records tagged with component and rating.
  **Misuse risk:** Teams may reclassify defects to protect ratings or avoid reporting minor escapes; use it to recalibrate ratings, not to judge individuals.
- **Mutation score on critical modules:** share of injected faults in high-risk modules that the suite detects. Measure with a mutation testing tool on a scheduled run.
  **Misuse risk:** Equivalent mutants and tool limits distort scores, and tests can be tuned to kill specific mutants without improving real checks; review survivors rather than chasing a number.
- **High-risk behaviors with verified tests:** proportion of behaviors rated high impact that have a linked test shown to fail when broken. Measure from the risk register and test mapping.
  **Misuse risk:** The register can be made short to look complete; audit it against incidents and architecture changes.

**Limitations:** No metric proves the absence of defects. Risk ratings are judgments, so metrics built on them inherit their errors. Mutation analysis is expensive on large codebases and is best applied selectively. Line and branch coverage remain useful diagnostics, but their values should never be read as quality.

## L. Relationships with other principles

- [Correctness before optimization](correctness-before-optimization.md) needs a strong oracle for the behaviors an optimization could break; this principle decides what that oracle must cover.
- [No unearned claims](no-unearned-claims.md) governs how the testing actually performed is reported; this principle decides what testing was required.
- [Failures are normal](failures-are-normal.md) supplies the failure model from which many high-risk test cases are derived.
- [Security at trust boundaries](security-at-trust-boundaries.md) identifies the boundary controls whose denial paths must be tested.
- [Minimum sufficient complexity](minimum-sufficient-complexity.md) keeps test machinery proportionate to the risk it addresses.
- [Metrics need definitions](metrics-need-definitions.md) applies to coverage, escape and mutation figures reported about a suite.
- [Incentives shape behavior](incentives-shape-behavior.md) explains why coverage targets tied to performance reviews produce hollow tests.
- [Prefer reversible decisions under uncertainty](reversible-decisions.md) supports releasing an urgent fix with a narrow test when staged rollout and rollback keep the residual risk bounded.

**Precedence:**
1. Legal, regulatory and safety-standard verification obligations, including mandated coverage levels, apply in full; risk-based testing is added to them, never substituted.
2. High-impact behaviors in security, money, data integrity and safety must have tests that can fail before release unless the accountable owner approves a documented exception with compensating controls.
3. When urgency conflicts with test depth, ship the minimum targeted test plus compensating controls and schedule the rest; never report the deferred tests as done.
4. Where coverage targets and risk-based priorities compete for effort, risk-based priorities win unless a contract or standard mandates the target.

## M. Related E2 knowledge

- Skills: [testing-engineering](../skills/testing-engineering/SKILL.md), [quality-engineering](../skills/quality-engineering/SKILL.md), [security-testing](../skills/security-testing/SKILL.md), [code-review](../skills/code-review/SKILL.md), [llm-evaluation](../skills/llm-evaluation/SKILL.md), [safety-critical-engineering](../skills/safety-critical-engineering/SKILL.md), [requirements-engineering](../skills/requirements-engineering/SKILL.md).
- Skill references: [test techniques](../skills/testing-engineering/references/test-techniques.md); [flaky tests and suite health](../skills/testing-engineering/references/flaky-tests-and-suite-health.md); [quality metrics and pitfalls](../skills/quality-engineering/references/quality-metrics-and-pitfalls.md); [defect taxonomy and escape analysis](../skills/quality-engineering/references/defect-taxonomy-and-escape-analysis.md); [security test planning](../skills/security-testing/references/test-planning.md); [graders and datasets](../skills/llm-evaluation/references/graders-and-datasets.md).
- Workflows: [requirement-to-verified-delivery](../workflows/requirement-to-verified-delivery.json) for deriving verification from requirements; [risk-to-control-assurance](../workflows/risk-to-control-assurance.json) for risk-based control testing.
- Sectors: [healthcare provider](../sectors/healthcare-provider/README.md) and [automotive](../sectors/automotive/README.md) for safety-related verification obligations.
- Scenarios: `PRN-test-risk-not-lines-01`, `PRN-test-risk-not-lines-02`, `PRN-test-risk-not-lines-03`.

## N. Evidence and references

- **professional-guidance** (source: istqb-ctfl-syllabus) - Testing principles that exhaustive testing is impossible and defects cluster, and product risk analysis as a driver of test scope, techniques and depth - A foundation-level syllabus; it describes practice rather than mandating it.
- **professional-guidance** (source: google-engineering-practices) - Reviewers should check that tests are correct, sensible and useful and would fail when the code is broken - Code review guidance from one organization; it does not define a risk method.
- **official-technical-documentation** (source: hypothesis-docs) - Property-based testing generates inputs against stated properties and shrinks failures to minimal examples - Documentation for one Python library; the technique exists in other languages under other tools.
- **normative-standard** (source: owasp-asvs) - Enumerated verification requirements for authentication, access control, input handling and related security controls - Scoped to web application security; selecting a verification level is a risk decision the standard leaves to the user.
- **empirical-research** (source: jepsen) - Fault-injection analyses of distributed databases that found consistency violations under partitions and clock faults - Specific systems and versions; results show the value of the technique, not the state of any current product.
- **empirical-research** (source: odc-chillarege-1992) - Classifying defects by type and trigger gives in-process feedback on where verification is weak - Based on industrial data from the early 1990s; categories need adapting to modern stacks.
- **professional-guidance** (source: nist-ssdf) - Secure development practices include reviewing and testing executable code to find vulnerabilities before release - A framework of outcomes; it does not prescribe techniques or coverage levels.
- **e2-recommendation** - The decision tree, the nine-step procedure, the precedence rules, the treatment of coverage as a diagnostic and the indicators are E2's own synthesis of the sources above and of testing practice; they are recommendations, not external requirements.
