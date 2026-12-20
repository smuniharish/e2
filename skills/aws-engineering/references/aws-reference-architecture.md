# AWS reference architecture and checks

Freshness: verify against current AWS documentation; last reviewed 2026-12. Service limits, prices and feature names change and vary by region.

## 1. Landing-zone account layout

| OU | Accounts | Purpose | Typical SCP guardrails |
|---|---|---|---|
| Root | Management account only | Billing, Organizations, delegated-admin assignment | None on workloads (SCPs do not affect it); restrict who can log in |
| Security | Log archive, security tooling (audit) | Immutable logs, GuardDuty/Security Hub/Config aggregator delegated admin | Deny deleting log buckets and trails; deny disabling security services |
| Infrastructure | Network hub, shared services | Transit Gateway, central egress, DNS resolver rules, CI runners | Region restriction; deny IGW creation outside approved accounts |
| Workloads/Prod | One account per workload or bounded domain | Production | Region restriction, deny root-user actions, deny disabling encryption defaults |
| Workloads/NonProd | Dev, test, staging per workload | Pre-production | Same as prod plus cost-oriented denies (expensive instance families) |
| Sandbox | Per-developer or per-team | Experiments with budget caps | Hard budget alerts, no connectivity to prod networks |
| Suspended | Accounts pending closure | Quarantine | Deny all except read for audit |

Account vending should create: baseline IAM roles, Config recorder, CloudTrail participation, default EBS encryption, S3 account-level Block Public Access, budget, mandatory tags and VPC from a template.

## 2. VPC template (three-AZ production)

| Tier | Subnets | Route to internet | Contents |
|---|---|---|---|
| Public | /24 per AZ | Internet gateway | ALB/NLB, NAT gateways only |
| Private (app) | /20 per AZ or larger for EKS pod IPs | NAT gateway in same AZ | Compute: EC2, ECS tasks, EKS nodes/pods, Lambda ENIs |
| Isolated (data) | /24 per AZ | None | RDS, ElastiCache, internal endpoints |

Rules of thumb:
- Plan CIDRs centrally (for example with IPAM) so VPCs never overlap; overlapping ranges block future peering and Transit Gateway routing.
- EKS with the VPC CNI consumes one VPC IP per pod; size app subnets for peak pods, or use prefix delegation or a secondary CIDR.
- Gateway endpoints for S3 and DynamoDB on every private and isolated route table. Interface endpoints for ECR (api and dkr), STS, CloudWatch Logs, Secrets Manager, KMS and SSM when workloads should not need NAT or when NAT data processing cost is material.
- Endpoint policies can restrict which buckets or principals are reachable through the endpoint; combine with bucket policies using `aws:SourceVpce`.

### Security groups vs NACLs
| Property | Security group | Network ACL |
|---|---|---|
| Attached to | ENI (instance, task, endpoint) | Subnet |
| State | Stateful (return traffic allowed) | Stateless (return rule needed) |
| Rule types | Allow only | Allow and deny, evaluated in number order |
| References | Other security groups, prefix lists, CIDRs | CIDRs only |
| Primary use | Service-level least privilege | Coarse subnet guardrail |

## 3. IAM condition keys worth knowing

| Key | Use |
|---|---|
| `aws:PrincipalOrgID` | Restrict resource-policy access to principals in your organization |
| `aws:SourceVpce` / `aws:SourceVpc` | Require access through a specific endpoint or VPC |
| `aws:SecureTransport` | Deny non-TLS requests |
| `aws:RequestedRegion` | Region restriction in SCPs (exempt global services carefully) |
| `aws:PrincipalArn` | Exempt break-glass or pipeline roles in deny statements |
| `aws:SourceAccount` / `aws:SourceArn` | Confused-deputy protection when a service calls on your behalf |
| `sts:ExternalId` | Third-party cross-account role assumption |
| `aws:MultiFactorAuthPresent` | Require MFA for sensitive human actions |
| `aws:ResourceTag/<key>`, `aws:PrincipalTag/<key>` | Attribute-based access control |

Policy review procedure:
1. List every `Action` with wildcards; replace with the specific actions observed (CloudTrail or IAM last-accessed data) unless a managed policy is justified.
2. Replace `"Resource": "*"` with ARNs or ARN patterns where the service supports resource-level permissions.
3. Add conditions from the table for network, organization and TLS constraints.
4. Run IAM Access Analyzer policy validation and fix security warnings.
5. For resource policies (S3, KMS, SQS, SNS, Lambda), check for `Principal: "*"` without restrictive conditions.
6. Simulate representative allowed and denied calls before deployment.

## 4. Resilience patterns
- **Multi-AZ stateless tier**: ALB across three AZs, Auto Scaling group or ECS service with capacity spread; minimum capacity sized so that losing one AZ leaves enough capacity (with three AZs, each AZ must carry 50 percent of peak to tolerate one loss).
- **Data tier**: RDS Multi-AZ or Aurora with replicas in other AZs; DynamoDB is regional and multi-AZ by design; global tables for multi-region active-active with last-writer-wins conflict semantics.
- **Static stability**: pre-provision capacity in each AZ rather than relying on scaling during an AZ event, because control-plane actions may be impaired during the event.
- **Backups**: AWS Backup plans with vault lock where immutability is required, copies to a separate account and region; test restores on a schedule.
- **Multi-region**: Route 53 failover or latency routing with health checks; replicate data (Aurora Global Database, DynamoDB global tables, S3 replication); keep deploy pipelines able to target the secondary region independently.

## 5. Quota and limit checks before launch
- EC2 On-Demand vCPU quota per instance family group in each region.
- Elastic IPs, NAT gateways per AZ, VPCs per region, ENIs per region.
- Lambda concurrent executions per region (shared across functions unless reserved).
- API Gateway, Step Functions, KMS request rates for high-throughput paths.
- EBS volume and snapshot counts, S3 request rates per prefix for hot keys.
Use Service Quotas and CloudWatch usage metrics to alarm at 80 percent of each quota on the critical path.

## 6. Telemetry baseline
- Organization trail (management and data events where needed, for example S3 object-level for sensitive buckets) delivered to a log-archive bucket with Object Lock or restrictive policy.
- AWS Config recorder in all used regions, aggregator in the audit account, conformance packs for baseline controls.
- CloudWatch: alarms on SLI-derived metrics (ALB 5xx ratio, target response time percentiles, queue age) rather than only CPU.
- VPC flow logs for regulated or high-risk VPCs; Route 53 Resolver query logs where DNS exfiltration is a concern.

## 7. Six-pillar review question set

| Pillar | Questions to answer with evidence |
|---|---|
| Operational excellence | Is everything deployed through IaC and pipelines? Are runbooks and alarms owned? Is there a rollback path for each change type? |
| Security | Which principals can reach production data? Any long-lived keys? Are logs immutable and monitored? Is data encrypted with reviewed key policies? |
| Reliability | What happens if one AZ fails? If a dependency is throttled? Are backups restorable within RTO? Are quotas sufficient for peak? |
| Performance efficiency | Were instance, storage and database choices load-tested? Are caches and read replicas justified by measurements? |
| Cost optimisation | Are all resources tagged and owned? Utilisation of compute and commitments? NAT and inter-AZ data transfer reviewed? |
| Sustainability | Is utilisation high enough? Are idle environments scheduled off? Are more efficient instance types or managed services usable? |

Record each finding as high or medium risk, owner, decision (fix, accept, defer) and due date.
