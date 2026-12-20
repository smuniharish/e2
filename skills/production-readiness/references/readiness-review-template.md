# Production readiness review template

Copy this template into the review document. For each item record a status and an evidence link.

Status values: PASS | BLOCKER (must fix before launch) | FOLLOW-UP (accepted with owner and date) | N/A (with reason).

## 0. Review metadata

| Field | Value |
|---|---|
| Service / change | |
| Owning team | |
| Service tier (1 critical, 2 important, 3 internal/low impact) | |
| Launch type (new service, GA, region, migration, major change) | |
| Target launch date | |
| Expected traffic at launch and in 6 months | |
| Reviewers | |
| Review date | |

## 1. Architecture and dependencies

| # | Item | Status | Evidence |
|---|---|---|---|
| 1.1 | Current architecture diagram with data stores, queues, external dependencies and trust boundaries | | |
| 1.2 | Critical user journeys listed and rated by business criticality | | |
| 1.3 | Each dependency listed with owner, SLO or observed availability, rate limits and quotas | | |
| 1.4 | Single points of failure identified; redundancy across zones (and regions if required by targets) | | |
| 1.5 | Timeouts set on every outbound call, shorter than the caller's deadline | | |
| 1.6 | Retries bounded, with exponential backoff and jitter, only on idempotent or deduplicated operations | | |
| 1.7 | Fallback or graceful degradation defined for each non-critical dependency | | |
| 1.8 | Overload behaviour defined: admission control, rate limiting, load shedding, bounded queues | | |

## 2. Failure mode analysis

For each critical component and dependency fill one row:

| Component | Failure mode (slow, error, down, corrupt, overload) | User-visible effect | Detection (alert/SLI) | Automatic response | Operator response (runbook) | Tested? |
|---|---|---|---|---|---|---|
| | | | | | | |

Items:

| # | Item | Status | Evidence |
|---|---|---|---|
| 2.1 | Top dependency failures injected in a production-like environment; observed behaviour matched design | | |
| 2.2 | Loss of one zone (or node pool) tested or simulated | | |
| 2.3 | Behaviour under dependency latency (not only hard failure) tested | | |

## 3. SLOs, monitoring and alerting

| # | Item | Status | Evidence |
|---|---|---|---|
| 3.1 | SLIs defined for each critical journey (availability, latency, freshness or correctness as relevant) | | |
| 3.2 | SLO targets agreed with product owner; error budget policy agreed | | |
| 3.3 | Burn-rate alerts (fast and slow) configured and tested by injecting the condition | | |
| 3.4 | Pages are actionable and each links to a runbook; non-urgent issues go to tickets | | |
| 3.5 | Dashboards: traffic, errors, latency, saturation per journey and dependency | | |
| 3.6 | Logs structured, with request correlation IDs; traces cover cross-service journeys | | |
| 3.7 | Deploys, config changes and flag flips annotated on dashboards | | |
| 3.8 | Black-box or synthetic probes for critical journeys | | |
| 3.9 | Telemetry excludes secrets and unnecessary personal data | | |

## 4. Capacity and performance

| # | Item | Status | Evidence |
|---|---|---|---|
| 4.1 | Load model: expected peak, growth, burst factor, per-tenant skew | | |
| 4.2 | Load test at expected peak plus agreed headroom on production-like data; latency within SLO | | |
| 4.3 | First bottleneck and its saturation signal identified | | |
| 4.4 | Soak test (several hours) shows stable memory, connections and latency | | |
| 4.5 | Autoscaling configured with tested minimum and maximum bounds; scale-up time known | | |
| 4.6 | Cloud quotas, connection limits and dependency rate limits checked against peak | | |
| 4.7 | Cost per unit of load estimated and acceptable | | |

## 5. Change safety and release

| # | Item | Status | Evidence |
|---|---|---|---|
| 5.1 | Builds and deploys automated and reproducible; no manual production steps | | |
| 5.2 | Rollback executed and timed in a production-like environment | | |
| 5.3 | Risky behaviour behind feature flags with a tested kill switch; flag defaults safe | | |
| 5.4 | Configuration validated before rollout and rolled out progressively | | |
| 5.5 | Progressive rollout stages, health gates and abort criteria defined | | |
| 5.6 | Health checks: readiness reflects ability to serve; liveness does not depend on downstream services | | |
| 5.7 | Graceful shutdown drains in-flight work within the termination grace period | | |
| 5.8 | Disruption budgets and replica spread configured for planned maintenance | | |

## 6. Data safety

| # | Item | Status | Evidence |
|---|---|---|---|
| 6.1 | Schema and data migrations follow expand-contract; old and new versions run against both schemas | | |
| 6.2 | Large backfills are throttled, resumable and observable | | |
| 6.3 | Backups configured, encrypted, monitored for success, retained per policy | | |
| 6.4 | Restore performed from real backups; measured recovery time and recovery point meet targets | | |
| 6.5 | Data classification done; retention and deletion requirements implemented | | |
| 6.6 | Integrity checks or reconciliation for critical data | | |

## 7. Security and privacy

| # | Item | Status | Evidence |
|---|---|---|---|
| 7.1 | Threat model current for the launched scope | | |
| 7.2 | Authentication and authorisation reviewed, including service-to-service | | |
| 7.3 | Secrets in a managed store; none in code, images or logs | | |
| 7.4 | Dependency and image vulnerability scans clean or triaged | | |
| 7.5 | Least-privilege IAM / RBAC for workloads and operators | | |
| 7.6 | Public endpoints have rate limits and abuse controls | | |
| 7.7 | Privacy review completed where personal data is processed | | |

## 8. Operations and ownership

| # | Item | Status | Evidence |
|---|---|---|---|
| 8.1 | Owning team named; on-call rotation staffed and trained (shadow shifts done) | | |
| 8.2 | Escalation paths documented, including dependency teams | | |
| 8.3 | Runbooks for every paging alert, rollback, failover, restore and common support requests | | |
| 8.4 | Support team briefed; known issues and workarounds documented | | |
| 8.5 | Incident process known to the team; communication channels ready | | |
| 8.6 | Disaster recovery plan aligned with recovery targets and exercised | | |

## 9. Launch plan

| # | Item | Status | Evidence |
|---|---|---|---|
| 9.1 | Launch timeline avoids freeze windows and low-staffing periods | | |
| 9.2 | Go/no-go meeting scheduled with decision owner | | |
| 9.3 | Communication plan: internal announcement, customer notice, status page readiness | | |
| 9.4 | Heightened watch period staffed after each stage | | |
| 9.5 | Rehearsal or dry run completed for tier 1 launches | | |
| 9.6 | Success metrics and post-launch review date set | | |

## 10. Gap register

| ID | Item ref | Description | Classification | Risk if not fixed | Owner | Due | Ticket |
|---|---|---|---|---|---|---|---|
| G-1 | | | BLOCKER / FOLLOW-UP | | | | |

## 11. Decision record

| Field | Value |
|---|---|
| Decision | GO / GO WITH CONDITIONS / NO-GO |
| Conditions | |
| Accepted risks (with accountable owner) | |
| Approvers and date | |
| Re-review trigger (date or change) | |

## Tier guidance

| Section | Tier 1 | Tier 2 | Tier 3 |
|---|---|---|---|
| Architecture and dependencies | Full | Full | 1.2, 1.5, 1.6 |
| Failure mode analysis | Full with injection tests | Table plus top-dependency tests | Table only |
| SLOs and alerting | Full | Full | 3.1, 3.4 |
| Capacity | Full including soak | 4.1-4.3, 4.6 | 4.6 |
| Change safety | Full | Full | 5.1, 5.2 |
| Data safety | Full including restore drill | Full including restore drill if stateful | 6.3 |
| Security and privacy | Full | Full | 7.3, 7.4 |
| Operations | Full | Full | 8.1, 8.3 |
| Launch plan | Full with rehearsal | 9.2-9.4 | 9.2 |
