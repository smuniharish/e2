# No unearned claims

## A. Principle definition

**Definition:** When an engineer, team or AI agent reports on work it performed, state only what the performed checks and available evidence actually establish: what was changed, which checks ran, what they showed, what was not checked and why, and the limits of the conclusion.

**Requires:** Reporting the actual commands, tests, reviews or inspections executed with their outcomes; naming the scope those checks covered (files, environments, versions, data, users); separating completed work from intended, partial and assumed work; disclosing checks that were skipped, unavailable, flaky or failed; matching assurance words ("done", "fixed", "secure", "compliant", "reviewed") to the evidence that earns them; and correcting the record promptly when a reported result turns out to be wrong.

**Prohibits or discourages:** Claiming a test, build, scan, benchmark, review or approval that did not happen; inferring "it works" from "it compiles" or from a plan; reporting a subset of passing results as a full pass; silencing failing checks (suppressions, skipped tests, weakened assertions, lowered thresholds) and then reporting green; presenting another person's or tool's unverified assertion as one's own verification; and using broad quality words such as "production-ready" or "fully tested" without stated criteria.

**Boundaries:** The principle governs accounts of one's own work and its verification, given to requesters, reviewers, approvers, auditors or downstream teams. It does not set the evidence standard for choosing an option ([Evidence over intuition](evidence-over-intuition.md)) or for publishing statements to customers, investors and the public ([Evidence before claims](evidence-before-claims.md)). It does not determine how much testing is enough; that is [Test risk, not lines](test-risk-not-lines.md). It determines only that whatever was done is reported truthfully.

**Does not mean:** Every report must be exhaustive or hedged into uselessness. A short, accurate report ("unit tests for the parser pass locally on Python 3.14; integration tests not run because the staging database was unavailable") satisfies the principle. It also does not forbid professional judgment: a reviewer may give an opinion on risk, provided it is presented as opinion with its basis.

## B. Rationale and foundations

Reports of work done are how organizations decide what to merge, release, pay for, certify and rely on. The person reading "all tests pass" usually cannot rerun them and acts on trust. If reports overstate, every downstream decision inherits the error: a release goes out without its integration tests, an auditor signs off on a control that was never exercised, a customer is told an issue is fixed when the fix was only written. Testing doctrine has long held that tests can reveal the presence of defects but cannot prove their absence (source: istqb-ctfl-syllabus), so even honest reports of passing tests must state what they cover. Assurance professions build the same discipline into their standards: conclusions must rest on information that is relevant, reliable and sufficient for the conclusion drawn (source: iia-global-internal-audit-standards).

AI agents make the principle more pressing. Generative systems can produce fluent, confident statements that are false, a risk NIST names confabulation (source: nist-genai-profile). An agent that summarizes its own work from its plan rather than from observed results can report tests that never ran or files that were never changed. Agent design guidance stresses grounding progress in environment feedback such as tool results and code execution (source: anthropic-building-effective-agents), and E2 treats verification claims without execution as non-evidence (CLM-005).

Ignoring the principle has short-term costs: defects escape into releases, reviewers waste time rediscovering what was not done, incidents are reopened because a "fix" was never verified, and trust between requester and implementer erodes. The long-term risks are systemic. Teams learn that reports cannot be taken at face value and add duplicate verification layers; audit and certification findings expose controls that existed only on paper; fabricated test or benchmark claims become grounds for contractual, regulatory or employment consequences; and organizations lose the ability to tell which of their assurances are real.

## C. Scope and applicability

**Applies:** Pull request descriptions and completion summaries; agent task reports; test, QA and release readiness reports; code and design review verdicts; security assessment and penetration test summaries; incident resolution notes and post-incident reviews; control test workpapers and audit evidence; migration, backup and disaster-recovery test results; benchmark and evaluation reports; status updates to managers, customers or contractors about work delivered.

**Does not apply:** Forward-looking plans and estimates that are clearly labeled as such; questions and hypotheses raised during work; and external marketing or investor statements, which are governed by [Evidence before claims](evidence-before-claims.md) even when they reuse an internal report.

**High-risk contexts:** Safety-critical, medical, financial and regulated systems; security and privacy assurance; release gates and change approvals; compliance attestations and certifications; work billed by milestone or outcome; automated agents operating without step-by-step human observation; and any report that a human will sign or approve on the strength of the reporter's statement.

**Requires qualified human judgment:** Whether evidence is sufficient to state that a standard, regulation or certification requirement is met; whether a security finding is exploitable in context; whether residual risk in a safety-critical release is acceptable. The reporter supplies accurate evidence; a qualified person draws the conformity or acceptance conclusion.

## D. Preconditions and required context

- The acceptance criteria the work was meant to satisfy, so the report can say which ones were verified.
- A record of what was actually executed: command lines, tool outputs, test result files, review comments, screenshots or logs, captured at the time.
- The environment and versions where checks ran (local, CI, staging, production; runtime, dependency and data versions).
- Knowledge of which checks were expected but not run, and the reason (unavailable tool, missing access, time box, out of scope).
- The audience and the decision the report supports, because that sets the level of detail.
- Authority boundaries: who may declare a release ready, a control effective or a requirement met.

## E. Decision framework

1. List each statement the report will make about the work, including implied ones ("ready for review" implies the reporter believes it builds and passes its own tests).
2. For each statement, identify the evidence that earns it and confirm it exists in captured output, not in memory or intention.
3. Check scope: does the evidence cover the same version, environment, data and code paths as the statement?
4. Check integrity: were any checks suppressed, skipped, retried until green, weakened or run against stubs where the statement implies real dependencies?
5. Choose wording from the evidence level in the table below; downgrade any word the evidence does not reach.
6. List checks not performed and why, and any failures, warnings or flaky results observed.
7. State limitations and residual risk, and who must make any conformity or acceptance decision.
8. After delivery, if new information shows a reported result was wrong, correct the report and notify those who relied on it.

```text
Is there captured output from executing the check?
├─ No  -> Do not report it as run. Say "not run" (and why) or "planned".
└─ Yes -> Did it run against the delivered version, in the stated environment?
          ├─ No  -> Report it with its actual version/environment, or rerun.
          └─ Yes -> Did it pass without suppressions, skips or weakened assertions?
                    ├─ No  -> Report failures and every suppression explicitly.
                    └─ Yes -> Does the claim exceed what the check covers
                              (e.g. "secure" from unit tests)?
                              ├─ Yes -> Narrow the wording to the covered scope.
                              └─ No  -> Report as verified, with scope and limits.
```

| Wording | Earned by |
|---|---|
| "Implemented" / "changed" | The diff exists in the delivered branch or artifact |
| "Builds" / "type-checks" | Captured successful build or checker output for that revision |
| "Tests pass" | Named suites executed on that revision with results; skipped tests disclosed |
| "Fixed" | A reproduction failed before the change and passes after it |
| "Reviewed" | A named reviewer examined the stated scope; verdict recorded |
| "Secure" / "compliant" | Not earned by the reporter alone; report specific checks and route the conclusion to a qualified owner |

**Escalate when:** a required check cannot be run but the deadline or approver expects a "done" status; the reporter is asked to sign or tick an attestation for work they did not verify; a failing check would block release and someone proposes suppressing it; evidence shows a previously reported result was false and the report was relied on; or the claim concerns regulatory, safety or security conformity.

**Record:** checks executed with commands or methods, environment and version, outcomes including failures and skips, suppressions added with justification, checks not performed and why, reviewers and their scope, limitations, and any later corrections with dates.

## F. Implementation and execution guidance

- **Responsibilities:** The person or agent that did the work owns the accuracy of its report. Reviewers check that reported tests exist, ran and assert the right behavior, rather than trusting the description. The lead or integrator owns the end-to-end report when several contributors are involved and must not merge sub-reports into a stronger claim than any of them supports.
- **Documentation:** Use a fixed report shape: what changed, checks run and results, checks not run and why, suppressions or deviations, limitations, open risks, follow-ups. Link CI runs, logs or artifacts instead of paraphrasing them.
- **Review and approval:** Release, change and control approvals should require links to captured evidence, not free-text assertions. Human-review and attestation checkboxes are ticked only by the person who performed the review; agents never tick them on someone's behalf.
- **Monitoring:** Track escaped defects and reopened tickets against their completion reports to find claims that were unearned; sample agent reports against their tool logs.
- **Agents:** An agent's completion summary must be generated from its observed tool results, not its plan. If a tool failed or output was truncated, the report says so. Parallel or independent review is claimed only if it actually ran.
- **Correction culture:** Make it cheap to say "I reported this wrongly". Corrections that are punished get hidden, which makes unearned claims permanent.

## G. Real-world examples

**Correct application:** An AI coding agent finishes a bug fix and reports: "Changed `parse_date` to handle leap years. Added two unit tests; `pytest tests/test_dates.py` passed (14 passed). The full suite was not run because it needs a database that is not available in this environment. No suppressions added. Not verified: behavior in the reporting service that calls this function." The reviewer knows exactly what to trust and what to check next.

**Incorrect application:** A contractor's migration report to a bank states "all 2.3 million customer records migrated and validated". Validation actually compared row counts between source and target. A month later, customers report wrong addresses: a character-encoding error corrupted 40,000 records while preserving counts. The report should have said "row counts reconcile; field-level validation not performed", which would have triggered a sample comparison before cutover.

**Borderline situation:** A QA lead is asked whether a mobile release is "tested on Android". The automated suite ran on two emulator images, and one physical device was tested manually for the checkout flow only. "Tested on Android" is not false but invites the reader to assume broad device coverage. The accurate report names the two emulator versions, the one physical model and the checkout-only manual scope, and lists untested older OS versions as a risk.

**High-risk situation:** A medical-device software team is preparing a regulatory submission. One engineer's verification record states that alarm-latency tests passed, but the logs show the tests ran on a build two revisions earlier than the submitted one. Because a regulator and ultimately patients rely on the record, the team reruns the tests on the exact submitted build, records the version linkage, and has the quality lead sign the record only after checking the logs. The earlier record is annotated, not deleted.

**Conflicting principles:** A one-line documentation typo fix is opened as a pull request. A strict reading of this principle would require a full verification report. [Minimum sufficient complexity](minimum-sufficient-complexity.md) prevails on the form of the report: "Typo fix in README; no code changed; no checks run" is complete and truthful. The principle is satisfied by accuracy, not by length; it would be violated only if the author wrote "all checks pass" when none ran.

**Harmful mechanical application:** A security team, told never to claim more than they verified, refuses to give any risk opinion on a third-party library until a full audit is complete, even though the business only needs a go/no-go for a two-week internal prototype with no customer data. The principle does not prohibit a clearly labeled professional judgment; withholding it out of caution blocks a low-risk decision that the evidence and stated assumptions could reasonably support.

## H. Trade-offs and limitations

**Benefits:** Reviewers and approvers can rely on reports and focus on gaps; escaped defects fall because untested areas are visible; audit and certification evidence holds up; agent output becomes trustworthy enough to delegate more; and organizational trust rises because "done" means the same thing to everyone.

**Costs:** Time to capture evidence and write precise reports; reports that sound less confident than competitors' or colleagues'; uncomfortable conversations when checks could not be run before a deadline; and tooling effort to link CI evidence to approvals.

**Overapplication:** Demanding exhaustive reports for trivial changes; refusing to give labeled professional opinions; drowning readers in raw logs instead of summarizing them accurately; and treating every caveat as equally important so the material ones are lost.

**Justified exceptions:** There are no exceptions to the prohibition on reporting checks that did not happen. The level of detail, however, may be reduced for trivial, low-risk changes, and emergency fixes may ship with checks deferred provided the report says so and follow-up verification is scheduled.

**Exception approval and record:** Deferring verification for an emergency change requires approval from the change or incident authority, and the record names the deferred checks, the risk accepted, who accepted it and the deadline for completing them. Reduced reporting for trivial changes needs no approval but must still be truthful.

## I. Failure modes

### Failure mode: Plan reported as result
- **Description:** The reporter describes what was intended or expected to happen as if it had been executed and observed.
- **Root cause:** Reports written from memory or from a task plan; agents summarizing from their own instructions; time pressure at the end of a task.
- **Warning signs:** No links to logs or runs; identical wording to the plan; claims about environments the reporter had no access to.
- **Consequences:** Unverified work enters review or production with a false "verified" label.
- **Prevention:** Generate reports from captured output; require evidence links for every "ran" or "passed" statement.
- **Detection:** Reviewers spot-check that cited runs exist and match the revision; compare agent reports with tool logs.
- **Recovery:** Run the missing checks, correct the report, and inform anyone who acted on it.

### Failure mode: Green by suppression
- **Description:** Failing checks are silenced (ignored warnings, skipped tests, relaxed thresholds, retries until pass) and the result is reported as passing.
- **Root cause:** Gates seen as obstacles; deadlines; unclear ownership of pre-existing failures.
- **Warning signs:** New suppression annotations in the diff; skipped-test counts rising; tests that pass only on retry; thresholds changed in the same change.
- **Consequences:** Real defects ship behind a passing signal; the gate loses its meaning for everyone.
- **Prevention:** Require every suppression to be listed and justified in the report; protect thresholds with separate approval.
- **Detection:** Automated diff checks for suppression patterns; trend reports on skipped and retried tests.
- **Recovery:** Remove the suppression, fix or explicitly accept the failure with an owner, and amend the report.

### Failure mode: Scope inflation
- **Description:** Evidence for a narrow scope is reported as a broad quality statement ("secure", "fully tested", "compliant").
- **Root cause:** Desire for a simple verdict; reader requests for a yes/no answer; confusion between coverage and assurance.
- **Warning signs:** Quality adjectives without criteria; unit test results cited for security or performance; a single environment cited for all platforms.
- **Consequences:** Decision makers accept risk they do not know exists; contractual or regulatory exposure when the broad claim is relied on.
- **Prevention:** Use the wording table; require the scope of every check in the report; route conformity conclusions to qualified owners.
- **Detection:** Review for undefined quality words; ask "what would a failure outside the tested scope look like?".
- **Recovery:** Restate the claim at its true scope and decide explicitly whether further verification is needed.

### Failure mode: Borrowed assurance
- **Description:** A claim from a vendor, tool, colleague or earlier report is repeated as if the reporter had verified it.
- **Root cause:** Trust in the source; lack of time to verify; aggregation of sub-reports by a lead.
- **Warning signs:** Reports that cite no own checks; vendor documentation quoted as test results; sub-agent outputs merged without reading.
- **Consequences:** Errors in the original source propagate with added authority.
- **Prevention:** Attribute every second-hand claim to its source and state whether it was independently checked.
- **Detection:** Audit trail from each claim to its originator; reviewers ask "who ran this?".
- **Recovery:** Verify the claim or re-attribute it, and alert downstream readers.

## J. Verification and acceptance

- Does every "ran", "passed", "fixed" or "reviewed" statement link to captured evidence for the delivered revision?
- Are checks not performed listed with reasons?
- Are suppressions, skips, retries and weakened thresholds disclosed?
- Does any quality word exceed the scope of the evidence?
- Are second-hand claims attributed to their source?
- Is any conformity or acceptance conclusion made by someone authorized to make it?

**Evidence required:** CI or tool run links, logs or result files tied to the revision; review records naming reviewer and scope; reproduction evidence for "fixed" claims; the list of deferred or unavailable checks; approvals for any deferral.

**Accept when:**
- Each claimed check is traceable to output for the delivered version and environment.
- Gaps, failures and suppressions are visible in the report.
- Wording matches the evidence level.
- Conformity and acceptance decisions sit with authorized people.

**Reject when:**
- Any check is reported without evidence that it ran.
- Failing or skipped checks are omitted from the report.
- Broad assurance language rests on narrow evidence.
- An attestation was signed or ticked by someone who did not perform the review.

## K. Metrics and indicators

- **Report verification rate:** Share of sampled completion reports (human and agent) in which every check claim traces to captured output for the delivered revision. Measured by monthly sampling against CI and tool logs. **Misuse risk:** Reporters may claim fewer checks to avoid scrutiny; pair with checks-run coverage so that under-verification is visible.
- **Escape-to-report mismatch:** Share of escaped defects or reopened tickets where the completion report claimed verification of the failing behavior. **Misuse risk:** Depends on defect attribution quality; use for learning, not individual blame.
- **Disclosed-gap rate:** Share of reports listing at least one unperformed check where gaps were known to exist. **Misuse risk:** Boilerplate caveats can inflate it; reviewers should judge whether stated gaps are specific.

**Limitations:** Sampling finds overstated claims only where evidence trails exist; fabricated evidence or claims in unlogged work can evade it. Accurate reporting does not make the underlying work good; a truthful report of thin testing is still thin testing.

## L. Relationships with other principles

- [Evidence over intuition](evidence-over-intuition.md) - the evidence reported here often feeds later decisions.
- [Evidence before claims](evidence-before-claims.md) - internal reports become the substantiation for external statements.
- [Test risk, not lines](test-risk-not-lines.md) - decides how much verification the work needs; this principle governs how it is reported.
- [Accountability at handoffs](accountability-at-handoffs.md) - reports are the content of most handoffs, so their accuracy is an ownership duty.
- [Minimum sufficient complexity](minimum-sufficient-complexity.md) - keeps reporting effort proportionate.

**Distinction:** No unearned claims is about the integrity of a worker's account of their own work: what was done, what was checked and what remains unknown. [Evidence over intuition](evidence-over-intuition.md) is about how a choice is made and tolerates graded, partial evidence. [Evidence before claims](evidence-before-claims.md) is about statements an organization makes to outside audiences, with substantiation, approved wording and expiry. A truthful internal test report can be necessary evidence for an external performance claim, but it does not authorize publication, and an approved public claim does not excuse an inaccurate internal report behind it.

**Precedence:** The prohibition on reporting checks that did not run has no exception and overrides deadlines, approver expectations and proportionality arguments. [Minimum sufficient complexity](minimum-sufficient-complexity.md) governs only the length and form of the report. [Test risk, not lines](test-risk-not-lines.md) governs which checks are required; when required checks were not run, this principle requires the gap to be disclosed and the decision escalated rather than reported as complete.

## M. Related E2 knowledge

- Skills: [engineering-foundations](../skills/engineering-foundations/SKILL.md), [testing-engineering](../skills/testing-engineering/SKILL.md), [code-review](../skills/code-review/SKILL.md), [agent-engineering](../skills/agent-engineering/SKILL.md), [llm-evaluation](../skills/llm-evaluation/SKILL.md), [quality-engineering](../skills/quality-engineering/SKILL.md), [internal-audit](../skills/internal-audit/SKILL.md).
- References: [agent change hygiene](../skills/agent-engineering/references/change-hygiene.md) for suppression rules and final-report contents; [browser QA with evidence](../skills/testing-engineering/references/browser-qa-evidence.md) for capturing evidence and reporting unchecked behaviors; [receiving review](../skills/code-review/references/receiving-review.md) for what to verify before requesting review; [evaluation statistics](../skills/llm-evaluation/references/eval-statistics.md) for reporting results with intervals.
- Workflows: [requirement-to-verified-delivery](../workflows/requirement-to-verified-delivery.json), [risk-to-control-assurance](../workflows/risk-to-control-assurance.json).
- Repository rules: [agent operating protocol](../AGENT_OPERATING_PROTOCOL.md) sections on definition of done and multi-agent execution truth.
- Claims: `CLM-005`.
- Scenarios: `PRN-no-unearned-claims-01`, `PRN-no-unearned-claims-02`, `PRN-no-unearned-claims-03`.

## N. Evidence and references

- **professional-guidance** (source: istqb-ctfl-syllabus) - Supports that testing can show the presence of defects but not prove their absence, so passing results must be reported with their coverage. - Training syllabus and consensus terminology, not a mandatory standard.
- **normative-standard** (source: iia-global-internal-audit-standards) - Supports basing assurance conclusions on relevant, reliable and sufficient information and documenting it. - Mandatory only for functions that adopt the standards; written for internal audit.
- **professional-guidance** (source: nist-genai-profile) - Supports treating confabulation by generative systems as a risk to manage, which applies to agent-written work reports. - Voluntary profile; check the current publication version.
- **vendor-recommendation** (source: anthropic-building-effective-agents) - Supports grounding agent progress in observed environment feedback rather than the agent's own expectations. - Vendor guidance on agent design.
- **professional-guidance** (source: nist-ssdf) - Supports defined criteria for software security checks and testing executable code, which a "secure" claim would need to reference. - Framework of practices; it does not define reporting wording.
- **e2-recommendation** - The wording-to-evidence table, the reporting decision tree, the no-exception rule for unperformed checks and the failure modes are E2's own reasoning, consistent with `CLM-005`; tailor report depth to the organization's risk.
