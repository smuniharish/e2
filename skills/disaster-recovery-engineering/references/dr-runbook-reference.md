# DR runbook and drill reference

## 1. Dependency mapping worksheet

| Component | Type (compute, data, network, identity, secret, external) | Location scope (zonal, regional, global, external) | Recovery mechanism | RTO contribution | RPO contribution | Owner | Tested on |
|---|---|---|---|---|---|---|---|
| Example: orders DB | data | regional | async replica in secondary region, PITR 7 days | 15 min promotion | lag (alert at RPO/2) | data team | |
| Example: identity provider | identity | external/global | vendor multi-region; break-glass local accounts | n/a | n/a | security | |
| Example: container registry | artifact | regional | replication to secondary | 0 if replicated | n/a | platform | |

Questions per row: can it be recovered without the failed region? Who has credentials in an emergency? Does it have its own RTO/RPO that caps ours?

Commonly forgotten dependencies: DNS hosting and registrar access, TLS certificates and their issuance path, KMS keys, secrets stores, feature flag service, CI/CD runners and artifact storage, observability backend, paging tool, status page, email/SMS providers, payment and other third-party APIs, VPN or bastion access for operators, documentation location (runbooks must be readable when the primary is down).

## 2. Failover runbook template

```
Title: <service> regional failover to <secondary>
Version / last tested: <date> / <drill id>
Objectives: RTO <x> min, RPO <y> min
Declaration authority: <role>, deputy <role>
Communication: incident channel <name>, status page owner <role>, stakeholder list <link>

Phase 0 - Detect and assess (target <= N min)
  0.1 Confirm impact via SLO dashboards and independent probes from outside the region.
  0.2 Check provider health status; record evidence.
  0.3 Apply declaration criteria: <e.g. primary unavailable > 15 min with no ETA, or data corruption confirmed>.

Phase 1 - Declare
  1.1 Authority declares DR; timestamp recorded.
  1.2 Freeze deployments and non-essential changes.

Phase 2 - Fence primary
  2.1 Block writes to primary data stores (revoke app credentials, set read-only, remove from routing).
  2.2 Confirm fencing: write attempt to primary fails.

Phase 3 - Recover data tier
  3.1 Record replication lag at fencing time (= data loss estimate).
  3.2 Promote secondary datastore(s) in dependency order.
  3.3 Verify writable with a canary write; verify recent records present.

Phase 4 - Recover compute and edge
  4.1 Scale secondary to production capacity (pre-raised quotas).
  4.2 Shift traffic (DNS / global load balancer / anycast config).
  4.3 Verify through external probes and SLI dashboards.

Phase 5 - Validate and communicate
  5.1 Run smoke tests for critical journeys.
  5.2 Publish status update with known data-loss window.
  5.3 Start reconciliation backlog for transactions in the loss window.

Phase 6 - Stabilise
  6.1 Confirm backups now running from the new primary.
  6.2 Hand over to normal incident management; schedule failback planning.
```

Each step lists owner, exact command or console path, expected output and timebox, with an escalation branch if the expectation is not met.

## 3. Failback runbook essentials
1. Rebuild or resynchronise the original primary as a replica of the current primary; do not reuse stale state.
2. Verify replication healthy and lag near zero.
3. Schedule failback in a low-traffic window with business approval; announce.
4. Fence the current primary, promote the original, shift traffic, verify, as in failover.
5. Reconcile any writes that landed in the old primary before fencing during the original disaster (identify by timestamp or log sequence and replay or compensate).
6. Restore normal replication direction and backup schedule.

## 4. Drill planning

| Level | What | Frequency (guide, set by tier) | Production impact |
|---|---|---|---|
| L1 | Restore single backup to isolated environment, integrity check | Monthly for tier 1 | None |
| L2 | Component failover (database promotion, AZ evacuation) in staging | Quarterly | None |
| L3 | Full regional failover of a production-like copy | Semi-annually | None |
| L4 | Production game day: controlled failover with real traffic | Annually or after major change for tier 1 | Planned, approved |
| Tabletop | Walk through declaration, communication and decision points | Quarterly | None |

Drill plan contents: hypothesis (for example "orders service fails over within 30 minutes with under 1 minute data loss"), scope and blast radius, abort criteria, rollback plan, participants and observers, business approval, communication to customers if user-visible, data to capture.

## 5. Drill evidence record

| Field | Value |
|---|---|
| Drill ID, date, level | |
| Hypothesis | |
| Start (declaration) and end (service validated) times | |
| Phase durations | detect / decide / fence / data / compute / traffic / validate |
| Achieved RTO vs target | |
| Data loss window measured vs RPO | |
| Runbook deviations | steps that were wrong, missing or ambiguous |
| Defects found | with owner and due date |
| Abort or rollback triggered? | |
| Sign-off | |

## 6. Ransomware-specific recovery considerations
- Assume production credentials are compromised: restore into a clean account or subscription with newly issued credentials.
- Identify the last known-good recovery point before the compromise (malware dwell time may be days); retention must exceed plausible dwell time.
- Scan restored data and images before reconnecting to networks.
- Coordinate with security incident response and legal before restoring systems that may hold evidence.

## 7. Objective-setting worked example

| Journey | Impact after 1 h | After 4 h | After 24 h | Data loss tolerance | Tier | RTO | RPO |
|---|---|---|---|---|---|---|---|
| Checkout | Revenue loss, high | Contractual penalties | Severe reputational | Orders must not be lost | 1 | 30 min | 1 min |
| Product search | Degraded conversion | Moderate | High | Index can be rebuilt | 2 | 2 h | 24 h (rebuild) |
| Internal reporting | None | Low | Moderate | Re-run from source | 3 | 24 h | 24 h |

Checkout at RPO 1 minute requires continuous replication; RTO 30 minutes rules out restore-from-backup for the order store, so warm standby or pilot light with pre-provisioned capacity is the minimum. Search can use backup-restore or rebuild from the source of truth.
