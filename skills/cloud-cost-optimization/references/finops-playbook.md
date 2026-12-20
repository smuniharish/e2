# FinOps playbook and cost queries

Freshness: verify against current provider billing documentation; last reviewed 2026-12. Billing export schemas differ between export versions; adjust column names to the schema you actually have.

## 1. Waste detection checklist

| Resource | Waste signal | Safe action |
|---|---|---|
| Block volumes | Unattached for more than 14 days | Snapshot if owner unknown, then delete after notice period |
| Snapshots and backups | Older than retention policy, orphaned from deleted volumes | Apply lifecycle; keep those required by RPO or legal hold |
| Compute instances | p95 CPU below 10 percent and low network for 14+ days | Confirm purpose; stop, downsize or schedule |
| Non-production environments | Running nights and weekends | Office-hours schedule (roughly 65-70 percent fewer hours) |
| Load balancers | No healthy targets or near-zero requests | Delete after owner confirmation |
| Public IPs | Allocated but unassociated | Release |
| Databases | Low connections and CPU, oversized storage IOPS | Downsize class, move to serverless or burstable tier if latency allows |
| Object storage | Large Standard-class data not read in 30+ days | Lifecycle transition; expiry for temp prefixes; abort incomplete multipart uploads |
| Logs | High ingestion from debug or health-check noise | Filter at source, sampling, shorter hot retention, archive tier |
| NAT / gateways | High data processing charges | Endpoints for storage and registries; review destination of egress |
| Container clusters | Requests far above usage, low node utilisation | Rightsize requests, cluster autoscaler, bin-packing, spot node pools |

## 2. Billing export queries

### Top services and month-over-month change (generic SQL)
```sql
SELECT service,
       SUM(CASE WHEN month = :current THEN cost END) AS current_cost,
       SUM(CASE WHEN month = :previous THEN cost END) AS previous_cost,
       SUM(CASE WHEN month = :current THEN cost END)
         - SUM(CASE WHEN month = :previous THEN cost END) AS delta
FROM billing
WHERE month IN (:current, :previous)
GROUP BY service
ORDER BY delta DESC
LIMIT 20;
```

### Untagged spend share
```sql
SELECT ROUND(100.0 * SUM(CASE WHEN owner_tag IS NULL OR owner_tag = '' THEN cost ELSE 0 END)
       / SUM(cost), 1) AS untagged_pct
FROM billing
WHERE month = :current;
```

### Data transfer breakdown
Filter usage types containing data transfer, inter-zone, inter-region, NAT processing or internet egress, group by source resource and destination type. In AWS legacy CUR the relevant columns are typically `line_item_usage_type`, `line_item_resource_id` and `line_item_unblended_cost`; in GCP billing export use `sku.description` and `cost`; in Azure exports use meter category and meter subcategory. Verify against your export schema.

## 3. Rightsizing procedure
1. Collect CPU, memory, network and disk metrics at 1-5 minute granularity for at least 14 days including a known peak.
2. Compute p95 and max for each; memory must use guest-level metrics (an agent), not hypervisor estimates.
3. Target p95 utilisation around 50-70 percent for latency-sensitive services, higher (70-85 percent) for batch; keep N+1 capacity across zones.
4. Pick the smallest size whose capacity covers p95 / target utilisation and whose max still fits with burst headroom.
5. Prefer changing family generation (newer, often cheaper per unit) before shrinking size.
6. Change in a canary or one instance group first; watch latency percentiles and error SLI for a full traffic cycle.
7. Record before/after cost and SLI; roll back on regression.

Worked example: a service runs 12 instances of 8 vCPU at p95 CPU 22 percent. Target 60 percent -> required vCPU at p95 = 12 x 8 x 0.22 / 0.60 = 35.2 vCPU. With 3 zones and tolerance for one zone loss, the surviving two zones must carry it: 35.2 / (2/3) = 52.8 vCPU total -> 7 instances of 8 vCPU (56 vCPU), rounded to 9 for even zone spread (3 per zone). Savings: 3 of 12 instances (25 percent) with zone-loss tolerance preserved. If the zone-loss constraint were ignored the arithmetic would suggest 5 instances, which would breach the SLO during a zone outage.

## 4. Commitment laddering
- Compute the hourly eligible spend for the last 60-90 days; take the 10th percentile as the stable floor.
- Commit to a portion (for example 60-80 percent) of the floor now; add further tranches monthly or quarterly as usage proves stable, so expiries are staggered.
- Track: coverage (committed-rate usage / eligible usage) and utilisation (used commitment / purchased commitment). Investigate utilisation below 95 percent immediately.
- Before migrations (instance family change, containerisation, region move), prefer flexible commitment types or hold off.

## 5. Spot or preemptible usage rules
- Only for workloads that tolerate termination: stateless web behind a load balancer with on-demand base capacity, batch with checkpoints, CI runners.
- Diversify across several instance types and zones; use capacity-optimised allocation where available.
- Handle the interruption notice: drain, checkpoint, deregister.
- Keep an on-demand floor that meets the SLO if all spot capacity disappears.

## 6. Monthly FinOps review template

| Section | Content |
|---|---|
| Headline | Total spend vs budget and forecast; unit cost vs target |
| Variances | Top 5 increases and decreases with explanation and owner |
| Allocation | Untagged share; shared-cost allocation changes |
| Optimisation | Actions completed with measured savings; pipeline of next actions with estimates |
| Commitments | Coverage, utilisation, upcoming expiries, purchase recommendations |
| Anomalies | Alerts fired, root cause, prevention |
| Risks | Savings that touched reliability or security and their approval |
| Decisions | Items needing owner or finance decision |

## 7. Cost in the engineering workflow
- IaC pull requests show estimated monthly cost delta (for example using an IaC cost estimation tool); reviewers challenge large deltas.
- Architecture decision records include a cost section: unit cost at current and 10x volume, main cost drivers and break-even points.
- Dashboards show cost per service beside SLO and traffic so that teams see efficiency, not only spend.
