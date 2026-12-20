# SLOs, error budgets and overload

## 1. SLI specification vs implementation

Write the specification as a user-observable outcome, then pick one or more implementations.

| Specification | Implementation option | Captures | Misses | Cost |
|---|---|---|---|---|
| Proportion of checkout requests that succeed within 800 ms | Load balancer access logs | Requests reaching your edge, including those failing in the app | Failures before your edge (DNS, client network, CDN misroutes) | Low |
| Same | Application server metrics | Precise server-side timing and error classes | Requests rejected by proxies, crashes before metrics emit | Low |
| Same | Synthetic probes from several external locations | End-to-end path including DNS and TLS | Real user diversity; low volume makes ratios noisy | Medium |
| Same | Client-side telemetry (browser or mobile) | True user experience | Clients that cannot report (offline, crashed), sampling bias | High |

Rules:
- Define "valid" events explicitly (exclude health checks, requests rejected for invalid input with 4xx where the client is at fault, but include 429s caused by your own capacity problems).
- Latency SLIs use a threshold ("faster than 300 ms") so they remain good/valid ratios; set one or two thresholds (for example 300 ms for 90 percent, 1 s for 99 percent) rather than averages.
- For pipelines use freshness (proportion of records processed within N minutes of arrival), correctness (proportion of outputs passing validation) and coverage (proportion of expected inputs processed).
- For storage use durability proxies (proportion of reads returning the latest committed data, restore drill success) in addition to availability.

## 2. Choosing SLO targets
1. Measure the SLI for several weeks before committing.
2. Ask what level users notice: support tickets, churn, abandonment correlated with SLI dips.
3. Check dependencies: a hard dependency at 99.9 percent caps you near 99.9 percent unless you degrade gracefully around it. Serial hard dependencies multiply: 0.999 x 0.999 x 0.9995 ~= 0.9975.
4. Pick the window: rolling 28 or 30 days is common; calendar windows reset abruptly and encourage end-of-window behaviour.
5. Set the target a little below current performance if users are satisfied, so the budget is spendable on change; tighten only with evidence that users need it.
6. Review quarterly; record why the target changed.

Budget in time for full outages over 30 days (43,200 minutes):

| SLO | Error budget | Full-outage minutes per 30 days |
|---|---|---|
| 99 percent | 1 percent | 432 |
| 99.5 percent | 0.5 percent | 216 |
| 99.9 percent | 0.1 percent | 43.2 |
| 99.95 percent | 0.05 percent | 21.6 |
| 99.99 percent | 0.01 percent | 4.32 |

For request-based SLIs, convert to allowed bad requests: 99.9 percent of 50 million monthly requests allows 50,000 bad requests; an incident that fails 20,000 requests consumes 40 percent of the budget.

## 3. Error budget policy template
```
Service: <name>    SLOs: <list>    Window: rolling 30 days
Owners: product <name>, engineering <name>, SRE/on-call lead <name>

When budget remaining > 0 and burn normal:
  - Normal release cadence. Reliability work prioritised by normal planning.
When a single incident consumes > 20 percent of the budget:
  - Postmortem required with at least one high-priority corrective action.
When the budget is exhausted (remaining <= 0):
  - Freeze feature releases except security and reliability fixes until the
    rolling window is back above 0 or a corrective action plan is approved.
  - Next planning cycle allocates engineering time to top reliability risks.
When budget is exhausted by a dependency or an out-of-scope cause:
  - Document; escalate to the dependency owner; do not freeze unless the
    service could reasonably have mitigated it (for example by degrading).
Disputes: escalate to <named role>, decision recorded.
Review: this policy is reviewed every <period>.
```

## 4. Burn-rate arithmetic

Definitions:
```
budget            = 1 - SLO
burn_rate         = observed_bad_ratio / budget
budget_consumed   = burn_rate x alert_window / slo_window
time_to_exhaust   = slo_window / burn_rate
threshold_ratio   = burn_rate x budget          # the bad-event ratio to alert on
```

Derive the burn rate that corresponds to consuming a chosen fraction of budget within a window:
```
burn_rate = fraction_consumed x slo_window / alert_window
```

Worked example for a 99.9 percent SLO over 30 days (720 hours):

| Intent | Fraction of budget | Long window | Burn rate | Bad-ratio threshold | Short window (1/12) | Action |
|---|---|---|---|---|---|---|
| Fast burn | 2 percent | 1 h | 0.02 x 720 / 1 = 14.4 | 14.4 x 0.001 = 1.44 percent | 5 min | Page |
| Medium burn | 5 percent | 6 h | 0.05 x 720 / 6 = 6 | 0.6 percent | 30 min | Page |
| Slow burn | 10 percent | 3 days (72 h) | 0.10 x 720 / 72 = 1 | 0.1 percent | 6 h | Ticket |

Interpretation: at burn rate 14.4 the whole budget would be gone in 720 / 14.4 = 50 hours; a total outage (bad ratio 100 percent) is burn rate 1,000 and exhausts the budget in 43 minutes, and the 1-hour alert fires once its 1-hour average crosses 1.44 percent, which takes under a minute of total outage.

Why two windows: the long window guarantees the event is budget-significant (precision); the short window, about one twelfth of the long one, confirms the burn is still happening so the alert stops soon after recovery (reset time).

Alert rule shape (PromQL style; adapt names):
```yaml
- alert: CheckoutErrorBudgetFastBurn
  expr: |
    (service:sli_errors:ratio_rate1h > (14.4 * 0.001)
      and service:sli_errors:ratio_rate5m > (14.4 * 0.001))
    or
    (service:sli_errors:ratio_rate6h > (6 * 0.001)
      and service:sli_errors:ratio_rate30m > (6 * 0.001))
  labels:
    severity: page
- alert: CheckoutErrorBudgetSlowBurn
  expr: |
    service:sli_errors:ratio_rate3d > 0.001
      and service:sli_errors:ratio_rate6h > 0.001
  labels:
    severity: ticket
```
Suppress the lower-severity alert while a higher-severity one fires to avoid duplicate notifications. Avoid `for:` durations on these rules; the windows already provide persistence.

For a different SLO, keep burn rates and windows and change the budget multiplier (for example 0.0005 for 99.95 percent). For a 28-day window recompute burn rates with 672 hours or keep the same rates and accept slightly different budget fractions.

### Low-traffic services
With 10 requests per hour, one failure is a 10 percent hourly error ratio, burn rate 100 for a 99.9 percent SLO, which pages immediately. Options:
- Add synthetic traffic so the denominator is meaningful.
- Aggregate related low-volume services or endpoints into one SLO for alerting.
- Require a minimum number of bad events (for example at least 5 failures) in addition to the ratio.
- Lengthen windows or lower the SLO if a single failure is genuinely tolerable; if every failure matters, alert on each failure through a different, non-SLO mechanism.

### Validating alerts
Replay the last 6-12 months of SLI data through the rules: list incidents that consumed more than 2 percent of budget and confirm each would have paged; list pages and confirm each corresponded to such an incident. Record precision and recall, detection time and reset time.

## 5. Load shedding and overload handling

### Admission control
- Per-client and global rate limits at the edge; reject with HTTP 429 (client over quota) or 503 (server overloaded) plus Retry-After.
- Concurrency limits per instance (maximum in-flight requests) sized from load tests: limit ~= throughput at SLO knee x target latency (Little's Law). Adaptive limiters adjust this from observed latency.
- Reject before doing expensive work (parsing large bodies, database calls).

### Prioritisation
Tag requests with criticality (for example critical, default, sheddable, batch). Under overload shed sheddable and batch first; protect critical paths such as checkout, login and health of the control plane. Propagate criticality to downstream calls.

### Queues and deadlines
- Bound every queue; when full, reject new work rather than growing latency for everyone.
- Propagate deadlines (remaining time budget) on each call; downstream services drop requests whose deadline has passed.
- Consider serving newest-first (LIFO) under sustained overload for interactive work, because the oldest requests' callers have likely given up.

### Retries
- Exponential backoff with jitter; a small cap on attempts (for example 2-3) and only for idempotent operations or with idempotency keys.
- Retry budget: limit retries to a fraction (for example 10 percent) of normal requests per client, so a failing dependency sees at most 1.1x load rather than 3x.
- Retry at one layer only; retries at every layer multiply (3 layers x 3 attempts = 27x).
- Client-side adaptive throttling: each client tracks requests and accepted requests over a recent window (for example two minutes) and rejects locally with probability max(0, (requests - K x accepts) / (requests + 1)); K = 2 is a common starting point, and lower K throttles more aggressively. This spares the backend from processing requests that are doomed anyway.

### Circuit breakers and bulkheads
- Open the breaker when the failure ratio over a window exceeds a threshold; probe with limited requests in half-open state.
- Separate connection pools and thread pools per dependency so one slow dependency cannot exhaust shared resources.

### Graceful degradation patterns
| Pattern | Example | Requirement |
|---|---|---|
| Serve stale | Return cached product data when inventory service is slow | Cache with staleness bound shown or acceptable |
| Partial response | Search results without personalised ranking | UI handles missing sections |
| Feature switch-off | Disable recommendations under load | Feature flags with automatic triggers |
| Reduced quality | Lower-resolution images, fewer results | Quality levels defined in advance |
| Queue for later | Accept order, process payment confirmation asynchronously | Idempotent processing and user communication |

Degradation modes must be tested regularly; untested fallbacks often fail when first needed.

### Overload test acceptance (worked numbers)
Service capacity at SLO knee: 1,000 RPS. Test at 2,000 RPS offered load:
- Goodput (successful within SLO) stays at or above about 900 RPS (not collapsing to near zero).
- Rejected requests receive fast 429/503 responses (for example under 50 ms), not timeouts.
- Critical-class requests success ratio stays above its SLO while sheddable traffic absorbs the rejections.
- After load returns to 800 RPS, latency returns to normal within a minute without restarts.
- Upstream retry traffic stays within the retry budget (offered load does not self-amplify beyond about 2,200 RPS).

## 6. Health checks and overload
- Liveness checks only verify the process can make progress; do not include dependency checks, or a dependency outage restarts every instance.
- Readiness checks may reflect local overload (stop receiving new traffic) but must not cause all instances to go unready together; cap the fraction removed or fail open.
- Drain gracefully (stop accepting, finish in-flight) on shutdown and deploy.
