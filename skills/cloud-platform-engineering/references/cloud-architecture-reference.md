# Cloud architecture reference

Freshness: verify against current provider documentation; last reviewed 2026-12. Product names and hierarchy limits change.

## 1. Landing zone components

| Component | Purpose | AWS | Azure | Google Cloud |
|---|---|---|---|---|
| Hierarchy | Group tenancy units for policy inheritance | Organizations, OUs, accounts | Management groups, subscriptions, resource groups | Organization, folders, projects |
| Guardrails | Preventive limits on what can be deployed | SCPs, resource control policies, permission boundaries | Azure Policy (Deny, Modify, DeployIfNotExists) | Organization policy constraints |
| Detective controls | Find drift and misconfiguration | AWS Config, Security Hub | Azure Policy compliance, Defender for Cloud | Security Command Center, asset inventory |
| Identity | Federated human access, workload identities | IAM Identity Center, IAM roles | Entra ID, managed identities, PIM | Cloud Identity, service accounts, workload identity federation |
| Central logging | Immutable audit trail | Organization CloudTrail to log-archive account | Activity log and diagnostic settings to Log Analytics | Organization log sinks |
| Network | Shared connectivity and egress control | Transit Gateway, shared VPC via RAM | Hub-spoke or Virtual WAN | Shared VPC, Network Connectivity Center |
| Vending | Create compliant tenancy units on demand | Account factory | Subscription vending | Project factory |

Minimum viable landing zone: separate tenancy units for production and non-production, federated identity with MFA, organisation-wide audit logging to a locked destination, a small set of enforced guardrails (allowed regions, no public storage, no disabling logging), and a vending process that applies all of it automatically.

## 2. Hierarchy design rules
- Organise the hierarchy by policy need (security posture, connectivity, compliance scope), not by org chart, because org charts change more often.
- Keep the hierarchy shallow (three to four levels) so inherited policy is easy to reason about.
- One workload environment per tenancy unit when teams, risk or cost attribution differ; shared units only for genuinely shared platforms.
- Sandbox units disconnected from corporate networks with hard budget alerts.
- A quarantine or decommission unit that denies writes for units being closed.

## 3. Guardrail starter set (cloud-neutral intent)

| Guardrail | Type | Rollout |
|---|---|---|
| Restrict to approved regions | Preventive | Enforce from day one |
| Block public access to object storage by default | Preventive | Enforce; exceptions via separate tenancy unit |
| Prevent disabling audit logging and security services | Preventive | Enforce |
| Require encryption at rest | Preventive or auto-remediate | Mostly default now; verify |
| Require owner and cost-centre tags or labels | Preventive or auto-inherit | Audit first, then enforce |
| Deny creation of long-lived user access keys | Preventive | Enforce with documented break-glass |
| Require private endpoints for data services in internal zones | Preventive | Audit first in brownfield |
| Restrict expensive SKUs in non-production | Preventive | Enforce |

Introduce new preventive guardrails in audit mode, measure impact, remediate or grant time-boxed exceptions, then enforce. Test each guardrail with a deliberately non-compliant deployment in a sandbox.

## 4. Region selection scoring

| Criterion | Weight (example) | Notes |
|---|---|---|
| Residency and legal constraints | Gate | A region failing residency is excluded, not scored |
| Latency to primary users | High | Measure from user locations, not assumptions |
| Service and feature availability | Gate or high | Check every managed service and SKU needed, including zone-redundant variants |
| Number of availability zones | High for tier 1 | Three zones simplify zone-loss capacity |
| Recovery pairing | Medium | Paired or nearby region for DR with acceptable latency and residency |
| Price | Medium | Varies by region; include data transfer |
| Carbon intensity | Low to medium | Where sustainability goals apply |
| Quota and capacity availability | Medium | Especially for GPUs and specialised instances |

## 5. Tenancy patterns for multi-tenant SaaS
- **Silo**: per-tenant tenancy unit or stack; simplest isolation proof; operational overhead grows linearly; automate onboarding fully.
- **Bridge**: shared application tier, per-tenant database or schema; balance of isolation and cost; watch connection counts and migrations across many databases.
- **Pool**: shared everything; tenant ID on every row and every request; enforce tenant context in a single layer (middleware, row-level security) and test cross-tenant access explicitly; manage noisy neighbours with per-tenant quotas and rate limits.
- Tiered models are common: pool for free and small tenants, silo for enterprise.

## 6. Cross-provider pillar review checklist

### Operational excellence
- [ ] All infrastructure and configuration in version-controlled IaC, deployed by pipelines.
- [ ] Safe deployment: progressive rollout, health checks, automatic rollback.
- [ ] Runbooks and alerts owned; on-call defined; post-incident learning.

### Security
- [ ] Federated human identity with MFA; workload identities; no long-lived keys.
- [ ] Least-privilege roles at narrowest scope; privileged access just-in-time.
- [ ] Data encrypted at rest and in transit; key management reviewed.
- [ ] Network exposure minimised; private connectivity to data services.
- [ ] Audit logs centralised and immutable; detection enabled.
- [ ] Build provenance and dependency risks managed.

### Reliability
- [ ] SLOs defined for critical journeys; error budget policy agreed.
- [ ] Zone-loss tolerance proven; region strategy matches RTO/RPO.
- [ ] Backups restorable and tested; dependencies mapped.
- [ ] Timeouts, retries with backoff, load shedding and graceful degradation designed.
- [ ] Quotas and limits known and monitored.

### Performance efficiency
- [ ] Service and size choices based on load tests.
- [ ] Autoscaling tracks the real bottleneck; caching justified by measurements.
- [ ] Data placed close to compute and users.

### Cost optimisation
- [ ] Every resource attributable to an owner; budgets and anomaly alerts.
- [ ] Unit cost metric defined and trended.
- [ ] Usage optimised before commitments; transfer costs reviewed.

### Sustainability
- [ ] Utilisation high enough to avoid idle waste; non-production scheduled off.
- [ ] Efficient instance types and managed services considered.
- [ ] Data retention and replication proportional to need.

Record each unchecked item as a finding with risk level, owner, decision (fix, accept, defer) and date. Re-run the review at major milestones and after significant incidents.

## 7. Decision record template (cloud)
```
Title: <decision>
Context: workload, constraints (residency, RTO/RPO, SLO, budget, skills)
Options considered: <at least two, including the simplest>
Decision: <chosen option>
Pillar impact: reliability / security / cost / operations / performance / sustainability (+, -, 0 with notes)
Lock-in and exit cost: <what it would take to move>
Verification: <tests and evidence that prove the decision works>
Review trigger: <events that reopen the decision>
```
