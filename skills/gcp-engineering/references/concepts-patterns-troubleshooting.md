# GCP Engineering: key concepts, implementation patterns, troubleshooting, security, reliability and performance

Detail moved out of [SKILL.md](../SKILL.md) so the skill stays small enough to load in full. Read it when the task needs it.

## Key concepts

- **Resource hierarchy**: organization -> folders (nestable) -> projects -> resources. IAM allow policies and organization policies inherit downward; the project is the unit of API enablement, quota, billing attribution and a strong isolation boundary.
- **IAM model**: principals (users, groups, service accounts, federated identities) receive roles (basic, predefined, custom) on a resource through allow policies; IAM deny policies and principal access boundary policies can further restrict. Avoid basic roles (Owner, Editor, Viewer) for workloads.
- **Service accounts**: identities for workloads. Attach them to resources (VM, Cloud Run service, GKE workload via federation) so credentials come from the metadata server; impersonation (`roles/iam.serviceAccountTokenCreator`) gives short-lived tokens. Downloaded JSON keys are long-lived bearer secrets and the last resort.
- **Workload identity federation**: external workloads (CI systems, AWS, Azure, on-premises OIDC or SAML) exchange their own tokens for Google credentials through a workload identity pool and provider with attribute mappings and conditions. Workload Identity Federation for GKE uses the fixed, Google-managed pool `PROJECT_ID.svc.id.goog`.
- **Organization policy**: constraints (list, boolean, managed and custom) that restrict resource configuration, for example `iam.managed.disableServiceAccountKeyCreation`, `iam.allowedPolicyMemberDomains`, `gcp.resourceLocations`, `compute.vmExternalIpAccess`, `storage.publicAccessPrevention`. Organizations created on or after 3 May 2024 receive a security baseline set of constraints enforced at creation; older organizations must add them.
- **Global VPC**: a VPC network is global; subnets are regional. Shared VPC lets a host project's network be used by attached service projects, separating network administration from workload ownership.
- **Firewall policies**: hierarchical (organization or folder), global network, regional network and Google-managed regional system policies, evaluated alongside legacy VPC firewall rules in a defined order. Rules can target secure tags or service accounts rather than IP ranges.
- **Private access**: Private Google Access lets internal-only VMs reach Google APIs; Private Service Connect exposes Google APIs or producer services through internal endpoints; Cloud NAT is a regional, managed egress NAT with no VM to run.
- **Zones, regions, multi-regions**: zonal resources fail with the zone; regional resources (regional MIGs, regional GKE clusters, Cloud SQL HA, regional buckets) survive a zone loss; multi-region and dual-region services (Cloud Storage, Spanner, Firestore, Bigtable replication) span regions with service-specific consistency.
- **Well-Architected Framework pillars**: operational excellence; security, privacy and compliance; reliability; cost optimization; performance optimization; sustainability.

## Implementation patterns

### Organization policy guardrails (Terraform)
```hcl
resource "google_org_policy_policy" "no_sa_keys" {
  name   = "folders/${var.prod_folder_id}/policies/iam.managed.disableServiceAccountKeyCreation"
  parent = "folders/${var.prod_folder_id}"
  spec {
    rules { enforce = "TRUE" }
  }
}

resource "google_org_policy_policy" "locations" {
  name   = "folders/${var.prod_folder_id}/policies/gcp.resourceLocations"
  parent = "folders/${var.prod_folder_id}"
  spec {
    rules {
      values { allowed_values = ["in:europe-west1-locations", "in:europe-west4-locations"] }
    }
  }
}
```
Confirm constraint names with `gcloud org-policies list --folder=FOLDER_ID` and the constraint reference before applying; some constraints exist in both legacy and managed forms.

### CI with workload identity federation (no keys)
```bash
gcloud iam workload-identity-pools create ci-pool --location=global --project=PROJECT_ID
gcloud iam workload-identity-pools providers create-oidc github \
  --location=global --workload-identity-pool=ci-pool --project=PROJECT_ID \
  --issuer-uri="https://token.actions.githubusercontent.com" \
  --attribute-mapping="google.subject=assertion.sub,attribute.repository=assertion.repository,attribute.ref=assertion.ref" \
  --attribute-condition="assertion.repository=='example-org/infra' && assertion.ref=='refs/heads/main'"
gcloud iam service-accounts add-iam-policy-binding deployer@PROJECT_ID.iam.gserviceaccount.com \
  --role=roles/iam.workloadIdentityUser \
  --member="principalSet://iam.googleapis.com/projects/PROJECT_NUMBER/locations/global/workloadIdentityPools/ci-pool/attribute.repository/example-org/infra"
```
Always set an attribute condition; a provider without one trusts every token the issuer mints, for any repository.

### Workload Identity Federation for GKE (direct principal grant)
```bash
gcloud container clusters update CLUSTER --location=REGION --workload-pool=PROJECT_ID.svc.id.goog
gcloud storage buckets add-iam-policy-binding gs://example-reports \
  --role=roles/storage.objectViewer \
  --member="principal://iam.googleapis.com/projects/PROJECT_NUMBER/locations/global/workloadIdentityPools/PROJECT_ID.svc.id.goog/subject/ns/reports/sa/report-reader"
```
Standard node pools also need `--workload-metadata=GKE_METADATA`; Autopilot clusters have the feature enabled. Enabling the feature grants nothing by itself.

### Read-only checks
```bash
gcloud projects get-iam-policy PROJECT_ID --format=json
gcloud policy-intelligence troubleshoot-policy iam //storage.googleapis.com/projects/_/buckets/example-reports \
  --principal-email=app@PROJECT_ID.iam.gserviceaccount.com --permission=storage.objects.get
gcloud iam service-accounts keys list --iam-account=app@PROJECT_ID.iam.gserviceaccount.com --managed-by=user
gcloud compute networks subnets list --network=shared-prod --project=HOST_PROJECT_ID
gcloud logging read 'protoPayload.status.code=7' --project=PROJECT_ID --limit=20 --freshness=1d
```

See the reference files for the landing-zone layout, firewall and PSC patterns, VPC Service Controls rollout and the data-service selection detail.

## Troubleshooting

- Start authorization issues with the audit log entry (`protoPayload.status`, `protoPayload.authenticationInfo.principalEmail`) and Policy Troubleshooter; for VPC Service Controls denials use the unique identifier in the error with the VPC Service Controls troubleshooter.
- For connectivity, use Connectivity Tests, firewall rules logging and VPC Flow Logs; check effective firewall policy order (hierarchical first, then network policies and VPC rules), routes, Cloud NAT port allocation (the `nat_allocation_failed` metric) and PSC endpoint DNS.
- For GKE workload identity failures, check the Kubernetes namespace and service account name in the principal identifier, the node pool metadata mode and that the application uses Application Default Credentials.
- For Cloud Run latency, inspect startup time, minimum instances, concurrency and CPU allocation before raising memory or CPU.

## Security, reliability and performance

Use CMEK through Cloud KMS where policy or risk requires key control, and treat key availability as a dependency: disabling or destroying a key version makes data unreadable. Separate key administrators from key users. Keep Security Command Center findings routed to owners and review public-exposure findings first. Prefer regional over zonal resources for production. Size machine types and GKE requests from load tests, and check quotas (CPUs per region, IP addresses, Pub/Sub throughput, API rate limits) before scale events.
