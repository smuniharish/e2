# Cloud Controls Reference

Freshness: verify CLI flags, policy aliases and service names against current AWS and Azure documentation; last reviewed 2026-12.

## 1. Guardrail catalogue
| Guardrail | Type | AWS (example) | Azure (example) |
|---|---|---|---|
| Block public object storage | Preventive | Account-level S3 Block Public Access, enforced organisation-wide through an S3 policy or SCP denying changes to it; resource control policy (RCP) denying access from principals outside the organisation | Policy deny `allowBlobPublicAccess` true; deny `publicNetworkAccess` enabled for sensitive accounts |
| Protect audit logging | Preventive | SCP denying `cloudtrail:StopLogging`, `cloudtrail:DeleteTrail`, `cloudtrail:UpdateTrail` except from security role | Deny deletion of diagnostic settings and activity log exports via policy and resource locks |
| Restrict regions | Preventive | SCP on `aws:RequestedRegion` with global-service exemptions | Built-in "Allowed locations" policy at management group |
| Require encryption | Preventive or detective | SCP or resource policy denying unencrypted puts; default EBS encryption | Policy requiring encryption settings or customer-managed keys where needed |
| Prevent leaving org | Preventive | SCP denying `organizations:LeaveOrganization` | Management-group hierarchy with restricted owner role |
| Restrict IAM principal creation | Preventive | SCP denying `iam:CreateUser`, `iam:CreateAccessKey` except for an admin role | Restrict app registrations and credential creation via directory settings and roles |
| Require token-based metadata | Preventive | Declarative policy for EC2 setting IMDSv2 as the organisation default, or SCP condition `ec2:MetadataHttpTokens` = `required` on `ec2:RunInstances` | Use managed identities; restrict IMDS access from containers via network policy |
| Detect drift | Detective | Config rules or posture service | Defender for Cloud recommendations, Policy compliance state |

SCPs cap what principals in member accounts can do; RCPs cap what can be done to resources in member accounts (including by outside principals); declarative policies set service configuration baselines (for example EC2 IMDS defaults and block public access for AMIs and EBS snapshots). Neither SCPs nor RCPs apply to the management account, and RCPs do not restrict service-linked roles.

## 2. IAM review procedure
1. Export all roles and policies (customer-managed and inline) per account.
2. Flag: `Action: "*"`, `Resource: "*"` with write actions, `iam:PassRole` on `*`, `sts:AssumeRole` on `*`, policy-modification actions (`iam:Put*Policy`, `iam:Attach*Policy`, `iam:CreatePolicyVersion`), KMS key-policy modification, and data-plane wildcards on sensitive stores.
3. Review trust policies: principals, wildcard principals, missing `sts:ExternalId` for third parties, missing `aws:SourceAccount` or `aws:SourceArn` for service principals; for OIDC federation, confirm `aud` and `sub` conditions are present and specific.
4. Compare granted vs used permissions (last-accessed data, access analysis policy generation) and remove unused services.
5. Azure: review role assignments at management group and subscription scope, Owner and User Access Administrator holders, custom roles with `*` actions, service principals with client secrets, and Privileged Identity Management eligibility vs permanent assignment.
6. Record findings with owner, risk and due date; re-run quarterly or on major change.

Privilege escalation actions to treat as administrator-equivalent: creating or updating policies attached to oneself, `iam:PassRole` to a more privileged role combined with compute creation, updating a role trust policy, creating access keys for other users, updating Lambda or function code that runs with a privileged role, and Azure role assignment write permissions.

## 3. Exposure-check commands
AWS (example):
```bash
# account-level public access block
aws s3control get-public-access-block --account-id 123456789012
# active external or public access findings
aws accessanalyzer list-findings --analyzer-arn "$ANALYZER_ARN" \
  --filter '{"status": {"eq": ["ACTIVE"]}}'
# security groups open to the internet
aws ec2 describe-security-groups \
  --filters Name=ip-permission.cidr,Values=0.0.0.0/0 \
  --query 'SecurityGroups[].{id:GroupId,name:GroupName}'
# snapshots shared publicly
aws ec2 describe-snapshots --owner-ids self --restorable-by-user-ids all
# IAM credential report (key ages, MFA)
aws iam generate-credential-report && aws iam get-credential-report --query Content --output text | base64 -d
# require IMDSv2 on an instance
aws ec2 modify-instance-metadata-options --instance-id i-0abc --http-tokens required --http-put-response-hop-limit 1
```
Azure (example; Resource Graph requires the `resource-graph` CLI extension):
```bash
# storage accounts allowing anonymous blob access
az storage account list --query "[?allowBlobPublicAccess==\`true\`].{name:name,rg:resourceGroup}"
# NSG rules allowing inbound from anywhere
az graph query -q "Resources
| where type =~ 'microsoft.network/networksecuritygroups'
| mv-expand rule = properties.securityRules
| where rule.properties.direction == 'Inbound' and rule.properties.access == 'Allow'
| where rule.properties.sourceAddressPrefix in ('*', 'Internet', '0.0.0.0/0')
| project name, resourceGroup, ruleName = rule.name, ports = rule.properties.destinationPortRange"
# owners at subscription scope
az role assignment list --all --query "[?roleDefinitionName=='Owner'].{who:principalName,scope:scope}"
```
Run these from a read-only security audit role. Compare results with the documented list of intended public endpoints.

## 4. Detection catalogue mapped to adversary techniques
| Behaviour | Technique (enterprise matrix) | Log source | Alert logic |
|---|---|---|---|
| Use of root or global administrator | Valid Accounts: Cloud Accounts (T1078.004) | Control-plane audit log | Any interactive root sign-in or API call |
| New access key or credential on existing identity | Account Manipulation: Additional Cloud Credentials (T1098.001) | Audit log | Key or secret created outside automation role |
| Logging disabled or modified | Impair Defenses: Disable or Modify Cloud Logs (T1562.008) | Audit log | Stop, delete or update trail or diagnostic settings |
| Metadata credential theft | Unsecured Credentials: Cloud Instance Metadata API (T1552.005) | Threat detection service | Instance credentials used from outside the instance |
| Bulk download from storage | Data from Cloud Storage (T1530) | Data-access logs | Volume or object count anomaly per principal |
| Data copied to another account | Transfer Data to Cloud Account (T1537) | Audit log | Snapshot or image shared, replication to unknown account |
| Enumeration bursts | Cloud Infrastructure Discovery (T1580) | Audit log | Many describe or list calls from a new principal or IP |
| Crypto-mining | Resource Hijacking: Compute Hijacking (T1496.001) | Billing and compute metrics | Unexpected GPU or large instance launches |
Verify technique identifiers against the current matrix release when publishing detections.

## 5. Encryption and key policy checklist
- [ ] Default encryption at rest enabled for block, object, database and backup services.
- [ ] Customer-managed keys where classification requires; key policy separates administrators (manage, no decrypt) from users (encrypt or decrypt, no manage).
- [ ] Key deletion protected by waiting period and alerting; rotation enabled where supported.
- [ ] Cross-account key grants documented and limited.
- [ ] Resource policies deny non-TLS requests (for example `aws:SecureTransport` false -> deny).
- [ ] Backups encrypted and stored in a separate account or vault with restricted deletion.

## 6. Landing-zone checklist
- [ ] Organisation hierarchy with separate security, log-archive, shared-network, production and non-production units.
- [ ] Identity provider federation, MFA, no long-lived human keys, break-glass tested.
- [ ] Guardrails from section 1 applied and tested.
- [ ] Organisation-wide audit logging to immutable storage; threat detection enabled in all regions.
- [ ] Network baseline: private subnets, controlled egress, private endpoints, no default open rules.
- [ ] Posture tooling enabled with routing of findings to owners.
- [ ] IaC pipeline with scanning and policy-as-code; console write access limited.
- [ ] Incident runbooks and forensic roles provisioned.
