# Capacity planning worksheets

## 1. Forecasting procedure
1. Extract the demand driver at 1-minute or 5-minute resolution for 12+ months if available; derive the daily peak (for example the 99th percentile of 1-minute rates within each day, or the max).
2. Remove known anomalies (outages, bot attacks, one-off events) and record them separately; they may recur.
3. Decompose: trend (growth), weekly seasonality, annual seasonality (holidays, fiscal periods), and residual noise.
4. Fit the trend: compound monthly growth rate g from peak values, g = (peak_now / peak_k_months_ago)^(1/k) - 1. Cross-check with business drivers (users x requests per user).
5. Project organic peak for each month of the horizon: peak_m = peak_now x (1 + g)^m x seasonal_factor_m.
6. Add inorganic events as multiplicative or additive steps with dates, owner and probability; for low-confidence events keep two scenarios.
7. Express uncertainty: p50 forecast and p90 (for example using the spread of historical growth rates or residuals); plan capacity to p90 for tier 1 services and p50 plus fast elasticity for lower tiers.
8. Record assumptions and review monthly against actuals; track forecast error = (actual - forecast) / forecast.

## 2. Load test protocol for saturation
| Step | Detail |
|---|---|
| Environment | Production-like instance types, data volume, caches warmed or cold as in reality, same dependency topology or realistic stubs with production latencies |
| Workload model | Request mix and payload sizes taken from production traffic; think time and session behaviour for user-driven loads |
| Ramp | Increase load in steps (for example 10 percent of expected per-unit capacity per step), hold each step long enough for steady state (5-10 minutes) |
| Measure | Throughput, latency p50/p95/p99, error rate, and USE metrics for CPU, memory, disk, network, connection pools, thread pools, GC, downstream latency |
| Stop criteria | SLO breach (latency or errors), resource exhaustion, or safety limit |
| Result | Knee throughput per unit, saturating resource, behaviour beyond the knee (graceful degradation vs collapse) |
| Repeat | After significant code, dependency or configuration change; include a test with one failure domain removed |

Watch for coordinated omission: closed-loop load generators that wait for responses underreport latency at saturation; prefer open-loop (constant arrival rate) generators for latency measurement.

## 3. Headroom calculator

| Input | Symbol | Example |
|---|---|---|
| Forecast peak demand | D | 7,004 RPS |
| Saturation throughput per unit | C_sat | 400 RPS |
| Utilisation target | u | 0.70 |
| Failure domains | z | 3 |
| Domains that may be lost | f | 1 |
| Deployment surge fraction | s | 0.25 (max surge 25 percent) |

```
C_safe      = C_sat x u                         = 280
N_base      = ceil(D / C_safe)                  = 26
N_per_zone  = ceil(N_base / (z - f))            = 13
N_total     = N_per_zone x z                    = 39
N_quota     = ceil(N_total x (1 + s))           = 49   # quota must allow rolling update surge
headroom    = N_total x C_safe / D - 1          = 56 percent above forecast peak (in normal operation)
```

The large headroom in normal operation is the price of zone-loss tolerance; three or more zones reduce it, and so does accepting degraded (but within SLO) latency during a zone outage by using a higher utilisation target for the failure case.

## 4. Little's Law applications

| Question | Formula | Example |
|---|---|---|
| Connection pool size for a database | pool >= query_rate x avg_query_time | 1,500 qps x 0.008 s = 12 connections (plus headroom, for example 20) per pool aggregate |
| Worker count for a queue consumer | workers >= arrival_rate x avg_processing_time | 300 msg/s x 0.2 s = 60 workers |
| Expected queue wait | W = L / lambda | 6,000 queued / 300 msg/s = 20 s backlog drain at steady rate (if consumers have spare capacity) |
| Maximum sustainable concurrency at a latency target | L = lambda x W | 7,004 RPS x 0.12 s = 840 in flight |

Remember the sum of all pools across instances must stay within the downstream limit (for example database max connections).

## 5. Lead-time table (fill per organisation)

| Capacity type | Typical lead time | Planning action |
|---|---|---|
| Autoscaled instances / pods (warm images) | Seconds to minutes | Set minimum to cover scale-up lag |
| New nodes in a cluster | Minutes | Cluster autoscaler with headroom pods or overprovisioning for burst |
| Cloud quota increase | Hours to weeks, region-dependent | Request at least one planning cycle before need |
| Capacity reservations or specialised instances (GPUs) | Days to months | Reserve early; have alternatives |
| On-premises hardware | Weeks to months | Procurement in budget cycle; keep spare pool |
| Database vertical scaling / re-sharding | Hours to weeks (project) | Trigger at 60-70 percent of max sustainable |
| Third-party rate limit increase | Days to weeks (contract) | Track usage vs limit; negotiate ahead |

Trigger rule: order capacity when forecast(now + lead_time + safety_margin) exceeds current safe capacity.

## 6. Autoscaling policy design checklist
- Metric tracks the bottleneck resource or demand directly.
- Target value derived from the utilisation target, not a default.
- Minimum replicas cover zone loss at the expected low-traffic peak and scale-up lag.
- Maximum replicas >= plan maximum; alert at 80 percent of maximum.
- Scale-up responsive (short windows, larger step allowed); scale-down conservative (stabilisation window minutes).
- Readiness probes and warm-up time configured so new capacity is not sent traffic before ready.
- Pod resource requests set and realistic, since utilisation is computed against requests.
- Cluster or node autoscaling capable of placing the maximum replicas; quotas allow it.
- Scheduled scaling for known events.
- Tested: demand step in staging shows recovery to SLO within the agreed time.

## 7. Quarterly capacity review template

| Section | Content |
|---|---|
| Forecast vs actual | Error per service; explanation of misses |
| Upcoming events | Launches, migrations, seasonal peaks with dates and owners |
| Headroom status | Per service: current peak, safe capacity, headroom percent, months until exhaustion at forecast growth |
| Saturation risks | Services within one lead time of exhausting capacity |
| Quotas and limits | Usage vs limit for each critical quota and third-party rate limit |
| Autoscaling health | Max-replica hits, scaling incidents, flapping |
| Cost | Spend vs plan; cost of headroom; commitment recommendations |
| Actions | Quota requests, procurement, load tests, architecture work |
