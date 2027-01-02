# Requirement templates

Templates and checks for writing requirements that can be built and verified. Adapt identifiers, attributes and wording to the organisation's conventions; consistency within a project matters more than any single format.

## 1. Structured sentence patterns

Each pattern has optional preconditions, at most one trigger, one system name and one or more responses. Keep the system name consistent across the set.

| Pattern | Template | Use for | Example |
| --- | --- | --- | --- |
| Ubiquitous | The [system] shall [response]. | always-true behaviour or property | The audit log shall record the acting user's identifier for every change to an invoice. |
| State-driven | While [state], the [system] shall [response]. | behaviour that holds during a state | While the warehouse is in stock-take mode, the inventory service shall reject reservations for affected locations. |
| Event-driven | When [trigger], the [system] shall [response]. | response to an event | When a password reset is requested, the identity service shall send a single-use link valid for 30 minutes. |
| Optional feature | Where [feature is included], the [system] shall [response]. | product variants and configurable features | Where multi-currency support is enabled, the checkout shall display prices in the customer's selected currency. |
| Unwanted behaviour | If [unwanted condition], then the [system] shall [response]. | errors, failures, abuse, invalid input | If an uploaded file exceeds 25 MB, then the upload service shall reject it and state the size limit. |
| Complex | While [state], when [trigger], the [system] shall [response]. | combinations | While the account is locked, when a login attempt is made, the identity service shall reject it without revealing whether the password was correct. |

Guidance:
- Use "shall" for mandatory, "should" for desirable (if the organisation distinguishes them), and avoid "will" and "must" as requirement keywords unless your template defines them.
- Write in active voice with the system as the subject.
- Put numbers with units and tolerances in the requirement or in a referenced, versioned table.
- Unwanted-behaviour requirements are usually the most often missing; walk through each interface and ask "what if it is late, wrong, missing, duplicated, too large or malicious?"

## 2. Requirement attributes

| Attribute | Purpose |
| --- | --- |
| Identifier | unique, stable, never reused (for example REQ-PAY-014) |
| Statement | the requirement text |
| Type | functional, quality (with characteristic), constraint, interface |
| Source and rationale | stakeholder, regulation or goal it comes from, and why |
| Priority | agreed scheme (must, should, could, won't now) |
| Owner | who answers questions and approves changes |
| Status | proposed, approved, implemented, verified, deferred, rejected |
| Verification method | test, analysis, inspection, demonstration |
| Acceptance criteria | concrete pass conditions |
| Trace links | parent goal or need, design elements, tests, evidence |
| Version and change history | when and why it changed |

## 3. Quality checklist for a single requirement

| Characteristic | Question | Typical fix |
| --- | --- | --- |
| Necessary | What breaks or which goal fails if it is removed? | delete or trace to a goal |
| Appropriate | Is it at the right level (system vs component) and free of unneeded design? | move or restate as need |
| Unambiguous | Could two engineers implement it differently and both claim compliance? | define terms, quantify |
| Complete | Are conditions, actors, data and units all stated? | add the missing parts |
| Singular | Does it state exactly one thing (no "and", "or", lists of behaviours)? | split |
| Feasible | Can it be achieved within known constraints and technology? | adjust target or escalate |
| Verifiable | Is there a finite, objective way to show it is met? | add measurable criterion |
| Correct | Does it reflect the stakeholder's real need? | validate with source |
| Conforming | Does it follow the agreed template and vocabulary? | rewrite to template |

Words that usually signal ambiguity: fast, quick, efficient, user-friendly, easy, intuitive, flexible, robust, secure (alone), scalable, appropriate, adequate, as much as possible, minimal, support (without detail), etc., and/or, TBD.

## 4. Quantified quality requirement

| Field | Example (performance) | Example (usability) |
| --- | --- | --- |
| Name | REQ-SRCH-PERF-01 search latency | REQ-ONB-USE-02 first-task success |
| Scale | server-side time from request receipt to last byte of search results | share of first-time users completing account setup without help |
| Meter | p95 from production tracing, per calendar day, excluding health checks | moderated test with 12 representative users per release |
| Baseline | 1.4 s (last quarter) | 58% |
| Target | 0.8 s | 85% |
| Constraint (worst acceptable) | 1.2 s | 70% |
| Condition | up to 300 requests per second, catalogue up to 2 million items | on supported browsers, with screen readers included in the sample |

For critical quality requirements, also write a scenario: source of stimulus, stimulus, environment, artefact, response and response measure (see `architecture-engineering`).

## 5. Acceptance criteria

- Given/When/Then: Given a precondition, When an action or event, Then an observable outcome. Use concrete values.
- Cover: the main path, boundaries (exactly at limits, just over), invalid input, failure of dependencies, permissions (allowed and denied), and non-functional checks where relevant.
- Each criterion should be independently checkable and should not describe UI mechanics unless they are the requirement.
- Rule-based criteria (checklists) suit non-behavioural properties: "All monetary amounts are stored as integer minor units".

## 6. Traceability matrix

| Goal / need | Requirement | Design element | Test | Evidence | Status |
| --- | --- | --- | --- | --- | --- |
| G1 Reduce failed payments | REQ-PAY-001 | payment-gateway adapter, timeout config | T-PAY-001 load test | report 2026-11-20 | verified |
| G1 | REQ-PAY-002 | retry UI, cancellation handler | T-PAY-002 simulator timeout | CI run 8812 | verified |
| G2 Fraud control | REQ-PAY-003 | manual review queue | T-PAY-003 | - | implemented |

Gap checks:
- Requirement without a goal or source: possible gold plating.
- Goal without requirements: missing scope.
- Requirement without a test or evidence: unverified.
- Test without a requirement: either missing requirement or unnecessary test.

## 7. Runnable requirement and trace checker

```python
import re

VAGUE = re.compile(
    r"\b(fast|quick|efficient|user[- ]friendly|easy|intuitive|flexible|robust|scalable|"
    r"appropriate|adequate|as much as possible|minimal|etc\.?|and/or|tbd)\b",
    re.I,
)
PATTERNS = [
    ("complex", re.compile(r"^While .+, when .+, the .+ shall .+\.$")),
    ("state-driven", re.compile(r"^While .+, the .+ shall .+\.$")),
    ("event-driven", re.compile(r"^When .+, the .+ shall .+\.$")),
    ("optional-feature", re.compile(r"^Where .+, the .+ shall .+\.$")),
    ("unwanted-behaviour", re.compile(r"^If .+, then the .+ shall .+\.$")),
    ("ubiquitous", re.compile(r"^The .+ shall .+\.$")),
]
ID = re.compile(r"^[A-Z]+(-[A-Z]+)*-\d{3}$")


def check(req_id: str, text: str) -> list[str]:
    issues = []
    if not ID.match(req_id):
        issues.append("identifier does not match the scheme")
    if text.lower().count(" shall ") != 1:
        issues.append("must contain exactly one 'shall'")
    if m := VAGUE.search(text):
        issues.append(f"vague term: {m.group(0)!r}")
    if not any(p.match(text) for _, p in PATTERNS):
        issues.append("does not follow a structured pattern")
    return issues


def pattern_of(text: str) -> str:
    return next((name for name, p in PATTERNS if p.match(text)), "none")


reqs = {
    "REQ-PAY-001": "When a customer submits a payment, the payment service shall return an authorisation result within 2 seconds.",
    "REQ-PAY-002": "If the card issuer does not respond within 5 seconds, then the payment service shall cancel the attempt.",
    "REQ-PAY-003": "The system shall be fast and shall support many users.",
    "pay4": "While the fraud service is unavailable, the payment service shall hold orders above EUR 1000.",
}
report = {rid: check(rid, t) for rid, t in reqs.items()}
assert report["REQ-PAY-001"] == [] and pattern_of(reqs["REQ-PAY-001"]) == "event-driven"
assert report["REQ-PAY-002"] == [] and pattern_of(reqs["REQ-PAY-002"]) == "unwanted-behaviour"
assert "must contain exactly one 'shall'" in report["REQ-PAY-003"]
assert any("vague" in i for i in report["REQ-PAY-003"])
assert report["pay4"] == ["identifier does not match the scheme"]

traces = {"REQ-PAY-001": ["T-PAY-001"], "REQ-PAY-002": ["T-PAY-002"], "REQ-PAY-003": [], "pay4": []}
goals = {"REQ-PAY-001": "G1", "REQ-PAY-002": "G1", "REQ-PAY-003": None, "pay4": "G2"}
unverified = sorted(r for r, t in traces.items() if not t)
orphans = sorted(r for r, g in goals.items() if g is None)
assert unverified == ["REQ-PAY-003", "pay4"] and orphans == ["REQ-PAY-003"]
for rid, issues in report.items():
    print(rid, issues or "ok")
print("unverified:", unverified, "orphans:", orphans)
```

Such a checker catches form, not meaning: a perfectly formed requirement can still be wrong or unnecessary. Use it before human review, not instead of it.

## 8. Issue template (defect or change request)

Use one template for reported problems so triage can reproduce, judge impact and decide. A report may turn out to be a defect, a misunderstanding, a duplicate or a change request; the template records what was observed, not a verdict.

```
Title: <component>: <observed behaviour> when <condition>   (short, specific, searchable)
Type: defect | change request | question        Reporter, role, date:
Environment and version: <build or commit, platform, configuration, data set, feature flags>
Context: <what the user or test was doing; related requirement or test id>

Steps to reproduce:
1. <minimal, numbered steps from a known starting state>
2. ...
Reproducibility: always | intermittent (<n> of <m> attempts) | once

Expected result: <what should happen, citing the requirement, acceptance criterion or documentation>
Actual result: <what happened; exact error text, logs, screenshots or recordings, with secrets and personal data removed>

Impact: <who is affected, how many or how often, what they cannot do, workaround if any,
         data, security, safety, financial or compliance consequence>
Severity (degree of impact):            Priority (urgency to fix, set by the owner):
Links: <requirement, test case, duplicates searched, related incidents>
```

- Every issue states impact, even when small ("cosmetic; no workaround needed"); an issue without impact cannot be prioritised.
- Keep severity (impact) and priority (when to fix) separate; the reporter proposes severity, the owner sets priority.
- Search for duplicates before filing and link what was found.
- Expected results cite a source; if none exists, the issue is probably a requirement gap or change request and is triaged as such.
- Security vulnerabilities go through the private disclosure route, not a public tracker.
