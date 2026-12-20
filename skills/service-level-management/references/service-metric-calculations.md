# Service metric calculations

Tested calculation patterns for service level reporting. All code was run with Python 3.14 using only the standard library; adapt the measurement specification before reusing it.

## 1. Downtime allowances

Allowed downtime = (1 - target) x window length.

| Target | 30-day window | 365-day year |
|---|---|---|
| 99% | 7 h 12 min | 3.65 days |
| 99.5% | 3 h 36 min | 1.83 days |
| 99.9% | 43.2 min | 8.76 h |
| 99.95% | 21.6 min | 4.38 h |
| 99.99% | 4.32 min | 52.56 min |

Calendar months vary from 28 to 31 days; compute per actual month when credits depend on it.

## 2. Request-based and time-based availability

```python
def request_availability(good: int, valid: int) -> float:
    if valid == 0:
        raise ValueError("no valid events: report as no data, not 100%")
    return good / valid

def time_availability(minutes_in_period: int, bad_minutes: int, excluded_minutes: int = 0) -> float:
    counted = minutes_in_period - excluded_minutes
    return (counted - bad_minutes) / counted

june = 30 * 24 * 60
assert round(time_availability(june, 50), 5) == 0.99884
assert round(time_availability(june, 50, excluded_minutes=120), 5) == 0.99884
assert round(request_availability(999_120, 1_000_000), 5) == 0.99912
```

Note: excluding maintenance removes minutes from the denominator, and bad minutes inside the excluded window should not be counted; specify both in the agreement.

## 3. Error budget and burn rate

Error budget for the window = (1 - SLO) x valid events. Burn rate = observed error rate / (1 - SLO). A burn rate of 1 consumes the budget exactly at the end of the window; a burn rate of 14.4 sustained for 1 hour consumes 2% of a 30-day budget.

```python
def burn_rate(error_ratio: float, slo: float) -> float:
    return error_ratio / (1 - slo)

def budget_consumed(rate: float, hours: float, window_days: float = 30) -> float:
    return rate * hours / (window_days * 24)

assert round(burn_rate(0.0144, 0.999), 1) == 14.4
assert round(budget_consumed(14.4, 1), 3) == 0.02
assert round(budget_consumed(6, 6), 3) == 0.05
```

Burn-rate alerting uses a fast window (page when a large share of budget would be spent quickly) and a slow window (ticket when the budget is trending to exhaustion); tune thresholds to the service and confirm with `observability-engineering`.

Example error budget policy actions:
- Budget remaining > 50%: normal release cadence.
- 0-50%: prioritize reliability items in the next iteration; extra release review.
- Exhausted: freeze non-critical changes except reliability and security fixes until budget recovers or the owner records an exception.

## 4. Latency percentiles

Compute percentiles from all events in the window (or from merged histograms), never by averaging per-minute percentiles.

```python
import statistics

def percentile(values, p: float) -> float:
    # inclusive method interpolates between data points
    qs = statistics.quantiles(values, n=100, method="inclusive")
    return qs[int(p) - 1]

lat_ms = [120] * 900 + [450] * 80 + [2500] * 20
assert percentile(lat_ms, 95) == 450.0
assert percentile(lat_ms, 99) == 2500.0

def share_under(values, threshold_ms: float) -> float:
    return sum(v <= threshold_ms for v in values) / len(values)

assert share_under(lat_ms, 500) == 0.98      # "98% of requests within 500 ms"
```

Threshold-based SLIs ("share of requests under 500 ms") are easier to aggregate and budget than percentile targets.

## 5. Composite availability

Serial dependencies (all must work): multiply availabilities. Parallel redundant components (any one suffices, failures independent): 1 - product of unavailabilities.

```python
from math import prod

def serial(*a: float) -> float:
    return prod(a)

def parallel(*a: float) -> float:
    return 1 - prod(1 - x for x in a)

chain = serial(0.9999, 0.9995, 0.999)
assert round(chain, 5) == 0.9984            # below a 99.9% SLA
redundant_identity = parallel(0.999, 0.999)
assert round(serial(0.9999, 0.9995, redundant_identity), 5) == 0.9994
```

Independence is an assumption; shared failure domains (same region, same deployment pipeline, same identity provider) make real availability lower than the formula.

## 6. Support target attainment

```python
from datetime import datetime, timedelta

def met_response(opened: datetime, responded: datetime, target: timedelta, paused: timedelta = timedelta()) -> bool:
    return (responded - opened - paused) <= target

tickets = [
    (datetime(2026, 11, 3, 9, 0), datetime(2026, 11, 3, 9, 50), timedelta()),
    (datetime(2026, 11, 3, 10, 0), datetime(2026, 11, 3, 11, 30), timedelta(minutes=40)),
    (datetime(2026, 11, 4, 8, 0), datetime(2026, 11, 4, 9, 30), timedelta()),
]
hits = [met_response(o, r, timedelta(hours=1), p) for o, r, p in tickets]
assert hits == [True, True, False]
assert round(sum(hits) / len(hits), 3) == 0.667
```

Business-hours clocks need a calendar of working hours and holidays per support region; use a tested library or the ticketing tool's calculation, and document which.

## 7. Service credit tiers

```python
TIERS = [(0.999, 0.0), (0.99, 0.10), (0.95, 0.25), (0.0, 0.50)]   # (lower bound, credit share)

def credit(availability: float, monthly_fee: float, cap_share: float = 0.5) -> float:
    for lower, share in TIERS:
        if availability >= lower:
            return round(min(share, cap_share) * monthly_fee, 2)
    raise ValueError("availability must be between 0 and 1")

assert credit(0.9995, 20_000) == 0.0
assert credit(0.9985, 20_000) == 2_000.0
assert credit(0.97, 20_000) == 5_000.0
assert credit(0.90, 20_000) == 10_000.0
```

Floating-point boundary values (e.g. exactly 0.999) should be computed from integer counts or rounded consistently per the agreement before comparison.

## 8. Report checklist

- Period, window type and time zone.
- SLI values with numerator and denominator counts.
- Exclusions applied with evidence references.
- Data gaps and how they were treated.
- Incidents affecting the period, reconciled to SLI impact.
- Credits calculated and status of approval.
- Trend over previous periods and remaining error budget.
