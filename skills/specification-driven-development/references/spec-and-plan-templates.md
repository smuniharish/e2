# Spec and plan templates

Use the smallest template that fits the risk (see the sizing table in the skill). Delete sections that do not apply rather than filling them with "N/A".

## 1. Standard specification template

```markdown
# <Feature name> specification
Status: draft | in review | approved
Decision owner: <name/role>   Approved: <date>   Spec version: <n>
Related: <tickets, ADRs, prior specs>

## 1. Problem and outcome
- Affected users / systems:
- Current behaviour (facts, with evidence links):
- Desired outcome (observable):
- Why now (stated reason or labelled assumption):

## 2. Acceptance criteria
AC-1 <name>
  Given ...
  When ...
  Then ...
AC-2 ...

## 3. Non-functional requirements
NFR-1 <quality>: <target> measured by <method> under <condition>

## 4. Global constraints
- Compatibility: <e.g. v1 clients keep working for 6 months>
- Platforms / version floors:
- Data handling: <classification, retention, residency>

## 5. Out of scope
- ...

## 6. Design note
- Chosen approach:
- Alternatives considered and why rejected:
- Interfaces (signatures, endpoints, events, schemas):
- Error model (each error: trigger, response, retry semantics):
- Data changes and migration (expand / migrate / contract steps):
- Observability (metrics, logs, traces that prove the feature works):
- Rollout (flag, canary, cohort) and rollback trigger:

## 7. Risks and open questions
| ID | Question / risk | Owner | Due | Resolution |
```

## 2. Additions for a formal specification
Add these when the change touches public APIs, money, authentication, deletion of data, regulated data or safety:
- Threat model reference and abuse cases expressed as acceptance criteria ("Given a user without role X, When ..., Then 403 and no state change").
- Explicit invariants (for example "sum of ledger entries per account equals balance"), each with a test or monitor.
- Backward-compatibility matrix: old client x new server, new client x old server.
- Migration rehearsal plan and data verification queries.
- Named approvers per area (security, data protection, operations) and the evidence each requires.
- Operational readiness: alerts, runbook entry, on-call owner.

## 3. Acceptance criteria checklist
For each behaviour, consider whether the change makes these cases reachable and add a scenario when it does:

| Case | Example question |
|---|---|
| Main path | What does success look like with typical values? |
| Boundaries | Zero, one, maximum, empty string, exactly at a limit, time-zone and DST edges |
| Invalid input | Malformed, wrong type, too long, unsupported encoding |
| Authorization | Unauthenticated, wrong tenant, insufficient role |
| Dependency failure | Timeout, 5xx, partial response, stale cache |
| Duplicates and retries | Same request twice, client retry after timeout, idempotency key reuse |
| Concurrency | Two users update the same record; read during write |
| State transitions | Action on an already-cancelled/archived entity |
| Observability | Which log/metric proves it happened? |

Good criteria are: concrete (real values), single-trigger, observable from outside the unit, and independent of implementation details.

## 4. NFR catalogue with measurable phrasing

| Quality | Weak | Measurable |
|---|---|---|
| Latency | "fast" | p95 < 250 ms and p99 < 800 ms for POST /checkout at 150 req/s steady state, measured server-side |
| Throughput | "scalable" | sustains 2,000 messages/s per partition with consumer lag < 30 s |
| Availability | "highly available" | 99.9% successful requests per 30-day window, excluding client 4xx |
| Durability | "no data loss" | acknowledged writes survive loss of one availability zone; RPO 5 min, RTO 30 min |
| Resource | "efficient" | resident memory < 512 MiB at peak load per instance |
| Accessibility | "accessible" | meets WCAG 2.2 AA for the new screens, checked with automated scan plus keyboard-only walkthrough |
| Security | "secure" | only role `billing_admin` can issue refunds; every refund produces an audit event with actor and amount |
| Privacy | "GDPR compliant" | personal fields deleted within 30 days of account closure; verified by scheduled job test |
| Operability | "monitorable" | dashboards show rate, errors and duration; alert fires when error ratio > 2% for 10 min |

Numbers above are examples of form, not recommended targets. Targets come from the decision owner, SLOs or measured baselines.

## 5. Implementation plan template

```markdown
# <Feature> implementation plan
Goal: <one sentence>
Spec: <path>   Approach: <2-3 sentences>   Stack: <languages, frameworks>

## Global constraints (copied exactly from spec)
- ...

## Risk focus
Up to five inputs or conditions the spec implies but the obvious tests would miss, each with the task that pins it.

## File map
| File | Action | Responsibility |
|---|---|---|
| src/billing/refunds.py | create | refund domain logic |
| src/api/routes/refunds.py | modify | HTTP endpoint |
| tests/billing/test_refunds.py | create | unit tests |

### Task 1: <name> (AC-1, AC-2)
Files: ...
Consumes: ...
Produces: <exact signatures later tasks depend on>
- [ ] Write failing test <name> asserting <values>
- [ ] Run <command>; expect failure because <reason>
- [ ] Implement <signature> in <file>
- [ ] Run <task test command> then <full suite command>; expect pass
- [ ] Commit "<message>"
Checkpoint: <review needed? yes/no>
```

Task rules:
- One task = one reviewable, independently testable deliverable.
- Setup, configuration and documentation fold into the task whose deliverable needs them.
- A step is complete when it leaves exactly one reasonable thing to write; provide bodies only for algorithms the signature and tests do not determine.
- Never write a step that defers a decision: "handle errors", "add validation", "TBD", "write tests for the above".

## 6. Plan self-review checklist
- [ ] Every AC and NFR maps to at least one task and one check.
- [ ] Names, signatures and types match across tasks (search for each produced name).
- [ ] Tasks are ordered so each one's consumed interfaces already exist.
- [ ] Each task has a command and expected result for verification.
- [ ] Risk-focus items each have a pinning test in an owning task.
- [ ] Out-of-scope list is not contradicted by any task.
- [ ] Migration and rollback steps exist where data or contracts change.

## 7. Execution log entry

```text
Task 3 | started 10:42 | test written: test_refund_exceeds_charge_rejected
RED: 1 failed (RefundExceedsCharge not raised) - expected reason
GREEN: implemented check in refunds.issue_refund
Suite: 412 passed, 0 failed
Deviation: none | Commit: "billing: reject refunds above captured amount"
```

Record deviations immediately: what differed from the plan, why, and whether the spec needed amendment.

## 8. Worked example (condensed)

Request: "Customers should be able to cancel subscriptions themselves."

Problem: support handles about 300 cancellation tickets a week manually; customers wait up to 2 days. Success: customers cancel in-app; ticket volume for cancellations drops.

Alternatives:
1. Immediate cancellation with prorated refund - simplest UX, but finance requires refunds to go through approval. Rejected.
2. Cancel at period end, no refund - matches current policy, no finance change. Chosen.
3. Cancellation request routed to support queue - no user benefit. Rejected.

Acceptance criteria (excerpt):
```gherkin
Scenario: Active monthly subscription is cancelled at period end
  Given subscription S-1 is active with current period ending 2026-05-31
  When the owner cancels S-1 on 2026-05-10
  Then S-1 status is "cancel_scheduled" with ends_at 2026-05-31
  And no refund is created
  And a "subscription.cancel_scheduled" event is emitted once

Scenario: Non-owner cannot cancel
  Given user U-2 is a viewer on account A-1
  When U-2 attempts to cancel S-1
  Then the response is 403 and S-1 is unchanged

Scenario: Repeated cancel is idempotent
  Given S-1 is already "cancel_scheduled"
  When the owner cancels S-1 again
  Then the response is 200 with the same ends_at and no second event
```

NFR: cancellation endpoint p95 < 300 ms at expected peak; audit event for every cancellation.
Out of scope: refunds, win-back offers, cancellation of annual plans (phase 2).

Plan outline: Task 1 domain state transition and tests; Task 2 persistence and migration adding `ends_at`; Task 3 API endpoint with authorization; Task 4 event emission with idempotency; Task 5 UI and end-to-end test; checkpoint after Task 2 for migration review.
