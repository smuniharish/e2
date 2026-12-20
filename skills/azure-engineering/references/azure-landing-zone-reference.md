# Azure landing zone and service reference

Freshness: verify against current Azure documentation; last reviewed 2026-12. SKU names, zone support, region pairs and policy definitions change.

## 1. Management group layout

| Management group | Contains | Typical assignments |
|---|---|---|
| Tenant root | Nothing directly | Keep minimal; break-glass access only |
| Organisation (top intermediate) | All below | Allowed regions, required tags, deny classic resources, activity log export |
| Platform / Identity | Domain controllers or identity infrastructure | Strict RBAC, no public IPs |
| Platform / Management | Log Analytics, automation, monitoring | Retention and diagnostic policies |
| Platform / Connectivity | Hub VNet or Virtual WAN, firewall, DNS, gateways | Network team RBAC; deny public IP outside hub |
| Landing zones / Corp | Internal workloads connected to hub | Deny public network access for PaaS, require private endpoints |
| Landing zones / Online | Internet-facing workloads | WAF required in front of public endpoints |
| Sandbox | Experiments | Budget limits, no peering to corp |
| Decommissioned | Subscriptions pending deletion | Deny all writes |

Subscription vending should create: budget, tags, diagnostic settings, spoke VNet peered to the hub, default NSGs, RBAC groups for the workload team, and Defender plans as required.

## 2. Policy starter set (express as initiatives)

| Intent | Effect | Notes |
|---|---|---|
| Restrict deployment regions | Deny | Include global resource types exemption if needed |
| Require cost-centre and owner tags | Deny or Modify (inherit from resource group) | Modify avoids friction but needs remediation identity |
| Storage: disallow blob public access | Deny | Applies to new and updated accounts |
| PaaS: disable public network access | Deny or Audit first | Audit first in brownfield environments to measure impact |
| Diagnostic settings to central workspace | DeployIfNotExists | Requires managed identity on the assignment with rights to deploy |
| Key Vault purge protection | Audit or Deny | Purge protection cannot be turned off once enabled |
| Allowed VM SKUs in non-production | Deny | Cost guardrail |

Roll out new Deny policies as Audit first, review compliance, fix or exempt, then switch to Deny. Exemptions should carry an expiry date and justification.

## 3. Identity patterns

| Workload | Mechanism | Notes |
|---|---|---|
| App Service, Functions, Container Apps, VMs | System- or user-assigned managed identity | User-assigned when several resources share an identity or identity must pre-exist for role assignment |
| AKS pods | Workload identity (federated credential bound to Kubernetes service account) | Replace older pod identity approaches |
| GitHub Actions, other OIDC CI | Federated credential on app registration or user-assigned identity | Subject pinned to repository and environment or branch |
| Humans | Entra groups with role assignments, PIM eligible assignments for privileged roles | Require MFA through Conditional Access |

Prefer built-in roles: Reader, Contributor, Owner, User Access Administrator for control plane; service data roles (Storage Blob Data Contributor, Key Vault Secrets User, Azure Service Bus Data Sender) for data plane. Custom roles only when no built-in role fits, with assignable scopes kept narrow.

## 4. Network patterns

### Hub-spoke essentials
- Hub hosts firewall, gateways, Bastion, DNS forwarders or Private DNS Resolver.
- Spokes peer to the hub; spoke-to-spoke traffic routes through the firewall via user-defined routes.
- Address spaces planned centrally to avoid overlap with on-premises and other spokes.
- Reserved subnet names exist for some services (for example GatewaySubnet, AzureFirewallSubnet, AzureBastionSubnet); some services require delegated subnets.

### NSG rule practice
- Priorities 100-4096; leave gaps (100, 200, ...) for later insertion.
- Default rules allow VNet-to-VNet and load-balancer probes and deny other inbound internet traffic; add explicit deny rules where intra-VNet traffic must be restricted.
- Use service tags (for example `AzureLoadBalancer`, `Storage.WestEurope`) and application security groups rather than raw IP lists.

### Private DNS zone mapping (common services)
| Service | Private DNS zone |
|---|---|
| Blob storage | privatelink.blob.core.windows.net |
| Azure SQL Database | privatelink.database.windows.net |
| Key Vault | privatelink.vaultcore.azure.net |
| Azure Container Registry | privatelink.azurecr.io |
| PostgreSQL flexible server (private access) | Verify the current zone naming for the chosen networking mode |

Centralise these zones in the connectivity subscription and link them to every VNet that must resolve them; use policy to create DNS records for new private endpoints automatically.

## 5. Resilience patterns
- **Stateless tier**: zone-redundant App Service plan, Container Apps environment or AKS node pools across zones, minimum three instances so losing one zone keeps two thirds of capacity; size so remaining instances absorb peak.
- **Data tier**: zone-redundant HA for Azure SQL and PostgreSQL flexible server; Cosmos DB with zone redundancy and multi-region writes only when conflict handling is designed; storage ZRS or GZRS.
- **Cross-region**: Azure SQL failover groups, Cosmos DB multi-region, storage geo-redundancy (customer-initiated failover), Front Door or Traffic Manager for routing. Confirm whether the chosen region has a pair and whether the service replicates to the pair or to a selectable region.
- **Backups**: Azure Backup vaults with immutability and soft delete for critical data; restore drills recorded with duration and data age.

## 6. Monitoring baseline
- One or a few Log Analytics workspaces per environment or region according to data residency and access boundaries.
- Diagnostic settings for every PaaS resource via policy; activity log exported for long-term retention.
- Application Insights (workspace-based) for request, dependency and exception telemetry; alert rules on SLI ratios rather than raw CPU.
- Control ingestion cost: choose table plans and retention deliberately, filter verbose categories, and alert on daily ingestion volume.

## 7. Five-pillar review questions

| Pillar | Questions |
|---|---|
| Reliability | What happens on zone loss and region loss? Are RTO/RPO tested? What are the disaster thresholds and who declares? |
| Security | Any secrets where managed identity is possible? Any public network access on data services? Who holds Owner and through PIM? |
| Cost optimisation | Is there a cost model and budget? Are non-production environments right-sized and scheduled? Are commitments matched to steady usage? |
| Operational excellence | Is everything deployed through IaC with what-if review? Are alerts actionable and owned? Is safe deployment (slots, revisions, canary) used? |
| Performance efficiency | Has load testing validated SKU choice and scale rules? Are scale-out limits and quotas known? |

Record each finding with severity, owner, decision and date.
