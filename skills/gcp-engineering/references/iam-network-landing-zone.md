# IAM, network and landing zone (Google Cloud)

Freshness: verify against current Google Cloud documentation; last reviewed 2026-12. Constraint names, release stages, quotas and regional availability change. Google's enterprise foundations blueprint (formerly the security foundations blueprint, with the `terraform-example-foundation` repository) is vendor guidance and a useful baseline, not a requirement.

## 1. Folder and project layout

| Level | Example | Purpose | Typical controls |
|---|---|---|---|
| Organization | `example.com` | Root of inheritance; org-wide policies and sinks | Domain-restricted sharing, no SA keys, resource locations, aggregated log sink, Security Command Center activation |
| Folder: `common` | `prj-c-logging`, `prj-c-billing-export`, `prj-c-scc`, `prj-c-kms` | Shared security and operations services | Only platform groups have access; log buckets locked where required |
| Folder: `network` | `prj-net-host-prod`, `prj-net-host-nonprod`, `prj-net-hub` | Shared VPC host projects, hybrid connectivity, DNS hub | Network admins only; firewall policies owned here |
| Folder: `bootstrap` | `prj-b-seed`, `prj-b-cicd` | Terraform state, deployer service accounts, CI runners | Highly restricted; break-glass access only |
| Folder: `production` | `prj-p-<app>` per workload | Production workloads as Shared VPC service projects | No external IPs, CMEK where required, VPC SC perimeter |
| Folder: `nonproduction`, `development` | `prj-n-<app>`, `prj-d-<app>` | Pre-production and development | Same guardrails; cost-oriented constraints |
| Folder: `sandbox` | Per team | Experiments | Budgets, no peering or Shared VPC attachment to production |

Project factory output: billing link, labels (`env`, `app`, `owner`, `cost-centre`), only needed APIs, no default network, a dedicated workload service account, Shared VPC attachment, a budget and an inventory entry.

Keep the hierarchy shallow (two or three folder levels), record every lower-level policy override with an owner and expiry, and remember that tags (resource manager tags, used for conditional policy and firewall targeting) and labels (billing and inventory) are different features.

## 2. Organization policy baseline

| Constraint | Effect | Notes |
|---|---|---|
| `iam.managed.disableServiceAccountKeyCreation` | Blocks new user-managed SA keys | Enforced by default for organizations created on or after 3 May 2024; legacy form `iam.disableServiceAccountKeyCreation` exists in older setups |
| `iam.disableServiceAccountKeyUpload` | Blocks uploading external public keys to SAs | Part of the same baseline |
| `iam.automaticIamGrantsForDefaultServiceAccounts` | Stops default SAs receiving Editor | Existing grants are not removed; clean them up |
| `iam.allowedPolicyMemberDomains` | Restricts IAM members to listed customer IDs | Breaks public sharing (intended); plan exceptions for public buckets via separate projects |
| `gcp.resourceLocations` | Restricts where location-bound resources are created | Use value groups such as `in:eu-locations`; global resources are not constrained |
| `compute.vmExternalIpAccess` | Denies external IPs on VMs | Allow-list specific instances only when justified |
| `compute.skipDefaultNetworkCreation` | No default network in new projects | Default network has permissive legacy firewall rules |
| `compute.requireOsLogin` | Enforces OS Login for SSH | Pair with IAM roles `roles/compute.osLogin` or `osAdminLogin` |
| `storage.uniformBucketLevelAccess` | Disables object ACLs | Simplifies access review |
| `storage.publicAccessPrevention` | Blocks public bucket access | Verify no legitimate public content first |
| `sql.restrictPublicIp` | Denies public IP on Cloud SQL | Use private services access or PSC |

Rollout: check the effective policy (`gcloud org-policies describe CONSTRAINT --effective --project=PROJECT_ID`), use dry-run or a test folder first and review Policy Denied logs, enforce at folder then organization level with exceptions recorded, and confirm with an intentional violation in a test project.

## 3. Identity patterns

| Caller | Pattern | Avoid |
|---|---|---|
| Human engineer | Group membership -> predefined role at folder or project; just-in-time elevation for privileged roles | Direct user bindings; Owner at organization |
| Workload on Compute Engine, Cloud Run, GKE | Attached dedicated service account, or Workload Identity Federation for GKE | Default compute service account; keys in images or Secret Manager |
| CI system (GitHub Actions, GitLab, Azure DevOps) | Workload identity pool + OIDC provider + attribute condition pinned to repository and branch or environment | Unconditioned providers; JSON keys in CI secrets |
| Workload in AWS or Azure | Workload identity federation with AWS or OIDC/SAML provider | Cross-cloud key files |
| Admin automation | Service account impersonation (`--impersonate-service-account`) with `roles/iam.serviceAccountTokenCreator` on that SA only | Token Creator at project level (lets the caller impersonate every SA) |
| Third party | Their own identity granted narrowly, with domain restriction exceptions recorded | Sharing your service account keys |

IAM review procedure:
1. Export bindings: `gcloud asset search-all-iam-policies --scope=organizations/ORG_ID --query="policy:roles/owner OR policy:roles/editor"`.
2. Replace basic roles with predefined roles; use the role recommender (`gcloud recommender recommendations list --recommender=google.iam.policy.Recommender ...`) to find excess permissions.
3. Look for project-level `roles/iam.serviceAccountUser` or `roles/iam.serviceAccountTokenCreator`; scope them to individual service accounts.
4. Add IAM conditions for time-limited access (`request.time < timestamp("2027-01-31T00:00:00Z")`) or resource name prefixes.
5. Consider IAM deny policies for high-risk permissions that must never be granted below a level (for example deleting log buckets).
6. Verify with Policy Troubleshooter for representative allowed and denied calls.

## 4. Network design

### Shared VPC topology
- One host project per environment (production, non-production) holding the VPC; workloads live in service projects attached to it. Network admins hold `roles/compute.networkAdmin` and `roles/compute.securityAdmin` in the host; service project teams receive `roles/compute.networkUser` on specific subnets only.
- A hub project can hold hybrid connectivity (Cloud Interconnect or HA VPN with Cloud Router) and connect to environment VPCs through Network Connectivity Center or VPC peering; remember peering is non-transitive.
- Plan IP ranges centrally. GKE VPC-native clusters need secondary ranges for Pods and Services; Pod ranges are consumed in per-node blocks, so small ranges exhaust quickly.

### Firewall policy layering
| Layer | Owner | Typical rules |
|---|---|---|
| Hierarchical policy at organization | Security team | Deny known-bad ranges, allow Google health-check ranges, `goto_next` for everything else |
| Hierarchical policy at environment folder | Platform team | Environment-wide denies (for example no SSH from the internet); IAP TCP forwarding range allowed for admin access |
| Global network firewall policy | Network team | Service-to-service allows using secure tags as source and target |
| VPC firewall rules (legacy) | Avoid for new work | Migrate to network firewall policies |

Enable firewall rules logging on deny rules and sensitive allows; check hit counts before removing rules.

### Egress and private access
- Cloud NAT per region and VPC for internal-only VMs and GKE nodes; watch port allocation and `nat_allocation_failed` under high connection fan-out.
- Private Google Access per subnet lets VMs without external IPs reach Google APIs; inside VPC Service Controls, resolve APIs to `restricted.googleapis.com`.
- Private Service Connect endpoints give an internal IP for Google APIs or a producer's published service. Managed databases use private services access or PSC depending on the service.

### Load balancer selection
| Traffic | Prefer | Notes |
|---|---|---|
| Public HTTP(S), global anycast, multi-region backends | Global external Application Load Balancer | Cloud Armor, Cloud CDN, managed certificates; serverless NEGs for Cloud Run |
| Public HTTP(S) that must stay in one region | Regional external Application Load Balancer | Regional data residency of termination |
| Internal HTTP(S) between services | Internal Application Load Balancer (regional or cross-region) | Proxy-only subnet required |
| TCP/UDP preserving client IP, high throughput | Passthrough Network Load Balancer (external or internal) | No TLS termination; backends see client IP |
| TCP with TLS offload or global TCP proxying | Proxy Network Load Balancer | Client IP via PROXY protocol if needed |

## 5. VPC Service Controls rollout
1. Inventory projects holding sensitive data and the services they use (BigQuery, Cloud Storage, Cloud SQL, and others).
2. Create an access policy at the organization and a perimeter in dry-run mode containing those projects and restricted services.
3. Route Google API DNS to `restricted.googleapis.com` from inside the perimeter's networks.
4. Collect dry-run violation logs for at least a full business cycle; for each legitimate flow, add an ingress or egress rule with explicit identities and resources, or an access level (IP range, device policy).
5. Enforce; keep a perimeter bridge or rule change process for new legitimate flows; monitor denials by `vpcServiceControlsUniqueIdentifier`.
- Perimeters protect API access to data; they complement IAM and do not replace it.

## 6. Logging, audit and security operations
- Audit log types: Admin Activity (always written, cannot be disabled), Data Access (disabled by default except BigQuery; enable per service through audit configs), System Event (Google-initiated changes), Policy Denied (security policy violations). Audit log entries are immutable.
- Create an organization-level aggregated sink (`--include-children`) to a log bucket in the central logging project; set retention to the regulatory requirement and lock the bucket only after review because locking is irreversible.
- Route a copy to BigQuery for analysis or Pub/Sub for a SIEM. Never exclude audit logs needed for investigations.
- Activate Security Command Center at the organization and route high and critical findings to owners; start with public buckets, open firewalls and service account keys.

## 7. Cost controls
- Enable Cloud Billing export to BigQuery (standard and detailed usage cost) into a dedicated project at setup, so analysis has history from day one.
- Budgets alert but do not cap spend; for automated action, route notifications to Pub/Sub and a reviewed, tested handler.
- Committed use discounts come as resource-based (specific machine resources in a region) and spend-based (including Compute flexible commitments and service-specific commitments) for one or three years; buy only after usage is stable and track utilisation.
- Labels drive allocation; enforce them in the project factory and IaC modules.

## 8. Landing-zone review questions

| Pillar | Evidence to collect |
|---|---|
| Operational excellence | Projects and policies created only through IaC? Break-glass process tested? Runbooks linked from alerts? |
| Security, privacy and compliance | Any user-managed SA keys? Basic roles on workloads? Perimeters enforced around sensitive data? Data Access logs enabled where needed? |
| Reliability | Regional resources for production? Zone-loss test done? Cross-region backups restorable within RTO? Quotas reviewed for peak? |
| Cost optimization | Billing export queried regularly? Budgets per project? Commitment utilisation reviewed? Idle resources removed? |
| Performance optimization | Machine types and GKE requests from load tests? Load balancer and region placement near users? |
| Sustainability | Regions chosen with carbon data where latency allows? Idle non-production scheduled off? |

Record each finding with risk, owner, decision and due date.

## Failure recovery

- Org policy or VPC Service Controls change breaks workloads: roll back by reverting the policy in version control and re-applying; for new perimeters and constraints, use dry-run mode first and review violations before enforcement.
- Partial Terraform apply: do not hand-edit resources; read the plan and state, fix the cause, re-run plan and apply, and import or remove state entries only with review.
- Irreversible or hard-to-reverse actions need explicit approval and a tested alternative: locking bucket retention, destroying CMEK key versions (data becomes unreadable), promoting a Cloud SQL replica (breaks replication), deleting projects or datasets beyond their recovery window, and disabling audit logs.
