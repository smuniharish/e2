# Progressive Delivery and Rollback

Most production incidents follow a change. Progressive delivery limits how many users a bad change can reach and how long it stays there.

## 1. Canary releases

A canary is a partial, time-limited deployment of a change, evaluated against a control before the rollout continues. It is effectively an experiment: the canary population receives the new version, a comparable control population receives the current version, and the decision is based on the difference.

### Design
| Decision | Guidance |
|---|---|
| Population | Random share of requests or users; include all request types; avoid only internal traffic unless that is the first ring |
| Control | Same size, started at the same time on fresh instances, so warm-up, time of day and noisy neighbours affect both equally |
| Metrics | Error rate, latency percentiles, saturation (CPU, memory), business signals (checkout success, login success), and crash or restart counts; pick a few that would reveal user harm |
| Thresholds | Set before the rollout; relative to control (for example error-rate difference under 0.1 percentage points, p99 ratio under 1.10) |
| Duration | Long enough to collect the minimum sample and cover relevant cycles (batch jobs, cache expiry, daily peaks for risky changes) |
| Stages | For example 1% -> 5% -> 25% -> 50% -> 100%, holding at each |
| Action on failure | Automatic halt and rollback, then page; human approval needed only to continue after a failure, never to stop |

### Is there enough traffic?
To detect an error-rate increase from 0.5% to 1.0% with reasonable power, each group needs on the order of a few thousand requests; to detect 0.5% to 0.6% needs on the order of a hundred thousand or more. Work it out with a two-proportion power calculation for the actual baseline and the smallest harmful change (see the statistical analysis skill). If traffic is too low, lengthen the hold, use a bigger canary share, or rely on synthetic checks and rings instead.

### Limits
- Canaries catch problems visible in per-request metrics. They miss slow data corruption, problems only at full scale (capacity, coordination), and issues in rarely used paths.
- Stateful changes (schemas, message formats, caches) leak across canary and control; design those changes to be compatible in both directions.
- Client-side releases (mobile, desktop, firmware) cannot be pulled back once installed; use staged rollout percentages plus server-side flags and kill switches.

## 2. Blue/green

Two complete environments; one serves traffic. Deploy to the idle one, test it, switch the router, keep the old one ready to switch back.

- Rollback is a router switch, typically seconds.
- Requires capacity for both (temporarily) and a data layer compatible with both versions.
- Long-running connections and in-flight jobs need draining.
- Combine with a canary by shifting traffic gradually rather than all at once.

## 3. Rings

Expose to progressively larger, more diverse audiences: team -> company -> early-adopter customers -> one region -> all regions. Each ring has an entry criterion (previous ring healthy for a defined period) and an owner who can halt. Make sure rings are representative: an internal ring that uses only the newest devices will not find problems on old ones.

## 4. Feature flags

Flags separate deployment (code is in production) from release (users see behaviour).

Types and lifetimes:
| Type | Purpose | Lifetime |
|---|---|---|
| Release flag | Hide unfinished or newly deployed features; gradual exposure | Days to weeks; remove after full rollout |
| Experiment flag | A/B tests | Duration of experiment |
| Ops flag / kill switch | Turn off expensive or risky paths under stress | Long-lived, documented, tested |
| Permission flag | Entitlements per customer or plan | Long-lived; arguably configuration |

Practices:
- Every flag has an owner, a purpose, a default and an expiry or review date.
- Default to the safe behaviour if the flag service is unavailable; cache flag values locally.
- Test both states of every active flag in CI for the code paths that matter; limit the number of interacting flags.
- Audit flag changes like deployments: who changed what, when; changes to production flags go through the same review and staged exposure.
- Remove release flags promptly; dead flags hide untested code paths.

## 5. Database and data changes

Rollback is easy for stateless code and hard for data. Use expand-and-contract (also called parallel change):

1. **Expand:** add the new column, table or field in a backward-compatible way (nullable, with defaults). Old code ignores it.
2. **Migrate:** deploy code that writes both old and new forms and reads the old; backfill existing data in batches.
3. **Switch reads:** deploy code that reads the new form (still writing both). Verify.
4. **Contract:** stop writing the old form; later, remove it.

Each step is a separate release that can be rolled back individually. Never deploy a migration that the currently running version cannot work with. Back up or snapshot before destructive steps and test restore.

Message formats and APIs follow the same rule: consumers must accept both old and new forms before producers switch.

## 6. Rollback

- **Decide in advance.** The release plan states the rollback trigger, the procedure, the expected duration and who can execute it without further approval.
- **Practise.** Execute rollback in staging regularly and occasionally in production during low-risk windows; an untested rollback is a hope, not a plan.
- **Prefer the fastest safe lever:** disable flag (seconds) > shift traffic back (seconds to minutes) > redeploy previous digest (minutes) > restore data (hours).
- **Roll forward** only when rollback is unsafe and the fix is small, reviewed and passes the normal pipeline. Rushed, unreviewed fixes are a common cause of second incidents.
- After any rollback, keep the faulty version from being re-promoted automatically, and run a review.

## 7. Release readiness review

A short, evidence-based checkpoint, scaled to risk. Questions:

| Area | Evidence |
|---|---|
| Change scope | What changed, risk classification, linked requirements and approvals |
| Testing | Required suites green on the exact digest; performance and security checks where relevant |
| Compatibility | API and schema diffs reviewed; migrations follow expand-and-contract |
| Integrity | Signature, provenance and SBOM verified |
| Observability | Dashboards and alerts for the new behaviour exist; canary metrics defined |
| Rollout | Stages, thresholds, holds, owners; time window avoids freezes and peak events unless justified |
| Rollback | Procedure, trigger and last successful rehearsal date |
| People | On-call aware; support and customer communication prepared for user-visible changes |
| Obligations | Regulatory, contractual or change-advisory approvals obtained where required |

Outcome: go, go with conditions (recorded), or no-go with reasons. Record the decision with the artefact digest.

## 8. Metrics that show whether the release process works

Track delivery throughput (how often and how quickly changes reach production, and how fast failed deployments are recovered) together with instability (the share of deployments causing failures or needing unplanned rework). Use them to improve the system, not as individual targets; see the delivery and quality skills for definitions and pitfalls.

Freshness: delivery performance research currently describes five delivery metrics across throughput and instability; last reviewed 2026-12.
