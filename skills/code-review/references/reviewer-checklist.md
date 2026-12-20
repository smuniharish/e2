# Reviewer checklist

Work top-down. Stop and send early feedback if a design-level problem would invalidate the rest of the review.

## 1. Context and shape
- [ ] Description states what, why, what is excluded, how it was tested and how to roll back.
- [ ] Linked issue/spec exists for non-trivial behaviour; the change matches it.
- [ ] Change does one thing; formatting, refactoring and behaviour are separate commits or changes.
- [ ] Size is reviewable; generated or mechanical parts are identified.
- [ ] New API is accompanied by at least one real caller in the same change (no unused APIs).

## 2. Design
- [ ] Responsibilities are placed in the right module, layer or service; no logic leaking across boundaries.
- [ ] Interfaces are minimal, hard to misuse, and consistent with existing conventions.
- [ ] No duplicate mechanism for something the codebase already provides.
- [ ] Dependencies added are justified, maintained and licence-compatible.
- [ ] Failure handling strategy is deliberate (retry, fail fast, degrade) and consistent.
- [ ] Change is reversible or the irreversible part is called out.

## 3. Functionality
- [ ] Main path does what the description claims.
- [ ] Boundaries: empty, zero, one, max, off-by-one, overflow, time zones, locale, encoding.
- [ ] Invalid input rejected at the trust boundary with a clear error.
- [ ] Errors propagated or handled, never swallowed; resources released on every path.
- [ ] Idempotency and retries: repeated calls or redelivered messages are safe.
- [ ] Backward compatibility: existing clients, stored data, serialized formats, config keys.
- [ ] User-visible behaviour checked (demo, screenshot, or local run) when it matters.

## 4. Complexity
- [ ] Each function can be understood quickly; deep nesting and long parameter lists are justified.
- [ ] No speculative generality: options, hooks or abstractions without a current user.
- [ ] Control flow is linear where possible; clever code has a reason.
- [ ] Temporary flags or compatibility shims have a removal plan.

## 5. Tests
- [ ] Tests cover the changed behaviour, including negative and boundary cases.
- [ ] Each test would fail if the behaviour broke (reason it through, or run against the old code).
- [ ] Assertions check observable outcomes, not mock interactions only.
- [ ] No sleeps for synchronisation, no order dependence, no reliance on wall-clock time or network without control.
- [ ] Test code is readable; fixtures minimal; no production secrets or personal data.
- [ ] Reported test runs are real (CI link or command output).

## 6. Naming, comments and docs
- [ ] Names say what a thing is or does in domain terms; booleans read as predicates.
- [ ] Comments explain why, constraints, or non-obvious algorithms; no commented-out code.
- [ ] Stale comments and deferred-work markers near the change are updated or removed.
- [ ] README, API docs, changelog, runbooks updated when build, usage or operations change.

## 7. Style
- [ ] Formatter and linter pass; style comments limited to rules the tools do not enforce.
- [ ] Personal preferences labelled as nits.

## 8. Risk-specific prompts

### Security (route deep analysis to `secure-code-review`)
- Untrusted input reaching queries, shell, file paths, templates, deserialisers, URL fetchers or redirects?
- Authorization checked per object and per action on the server, with the caller's identity?
- Secrets, tokens or personal data in code, logs, error messages or test fixtures?
- Cryptography using vetted libraries with safe defaults, no home-made schemes?
- New dependency: provenance, maintenance, known vulnerabilities, install scripts?

### Concurrency
- Shared mutable state protected consistently; lock ordering defined; no blocking calls under locks?
- Check-then-act sequences atomic (database constraint, compare-and-set, transaction)?
- Async code: cancellation, timeouts and unawaited tasks handled?

### Data and migrations
- Migration is backward compatible with the currently deployed code (expand before contract)?
- Long-running or locking operations on large tables avoided or batched?
- Data backfill is idempotent and restartable; rollback path exists?
- Queries use indexes appropriate to filters and ordering; no N+1 patterns in loops?

### APIs and contracts
- Breaking changes to fields, status codes, error formats or semantics avoided or versioned?
- Pagination, limits and timeouts on new endpoints?
- Error responses do not leak internals?

### Infrastructure and configuration
- Least privilege for new roles and policies; no wildcard permissions without reason?
- Network exposure intended (public endpoints, security groups, ingress)?
- Resource requests/limits, health checks and alerts defined?
- Plan output reviewed for unexpected destroy/replace actions?

### Generated or AI-assisted code
- Does the code call APIs, flags or functions that actually exist in the installed versions?
- Are tests meaningful, or do they mirror the implementation and assert mocks?
- Hidden scope creep: unrelated files edited, dependencies added, configuration changed?
- Licence and provenance concerns for large verbatim blocks?

## 9. Final decision
- Approve: code health improves, no blocking issues remain.
- Approve with comments: only minor items remain and the author is trusted to address them, or they are optional.
- Request changes: a defect, security issue, missing required tests, or complexity that worsens code health.
- State explicitly what you did not review and who should.
