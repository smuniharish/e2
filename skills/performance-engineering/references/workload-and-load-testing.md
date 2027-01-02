# Workload Modelling and Load Testing

A load test answers a question only if its workload resembles the traffic the question is about. This reference covers building the workload model, choosing the generator model, avoiding coordinated omission and planning each test type.

## 1. Workload model template

Fill this in from production telemetry (access logs, traces, metrics) before writing any script. Mark each row as measured, estimated or assumed.

| Element | What to capture | Typical source |
|---|---|---|
| Arrival process | Mean and peak arrival rate, peak-to-mean ratio, burstiness within a minute | Request-rate metrics at 1 s or 10 s resolution |
| Request mix | Share of each endpoint or operation, read/write ratio | Access logs grouped by route |
| Payloads | Size distribution (median, p95, max) per operation | Logs, gateway metrics |
| Key distribution | How many distinct users, tenants, products; skew (top 1% of keys' share of traffic) | Logs, database statistics |
| Data volume | Table sizes, index sizes, object counts at the target date | Database and storage metrics, growth forecast |
| Cache state | Hit ratios by layer in steady state; behaviour after cold start | Cache metrics |
| Sessions | Steps per session, think time distribution, login frequency | Analytics, traces |
| Background load | Batch jobs, replication, backups, compaction running at the same time | Schedulers, ops calendar |
| Dependencies | Which downstream services are real, stubbed or simulated, with their latency profile | Architecture docs, traces |

Write the target as a set of scenarios, for example: "weekday peak: 1,200 req/s, 70% product reads, 20% search, 8% cart, 2% checkout, 5% of products receive 60% of reads; catalogue at 2 million items; cache warm".

Common mistakes:
- Replaying one endpoint at a fixed rate when production mixes 30 endpoints with different costs.
- Uniform random keys, which spread load evenly and hide hot partitions and lock contention on popular rows.
- A test database with a few thousand rows where production has hundreds of millions, so every query plan and cache behaves differently.
- Ignoring the daily peak: the mean rate tells little about the five busiest minutes.

## 2. Open and closed generators

In a **closed** model, a fixed number of virtual users each send a request, wait for the response, think, and repeat. Throughput is bounded by users / (response time + think time). When the system slows down, the generator automatically sends less. That self-throttling is accurate for a fixed pool of workers but wrong for internet traffic, where new users keep arriving whether or not earlier ones are being served.

In an **open** model, requests start on a schedule set by an arrival rate, independent of responses. When the system slows down, concurrency rises (Little's law) and queues build, which is exactly what production experiences.

Rules of thumb:
- Public APIs, web front ends, event consumers fed by external producers: open model.
- Batch processors with N workers, a connection-pooled client with a fixed pool, call centres with a fixed number of agents: closed model.
- Mixed: model each population separately.

Open-model generators need enough pre-allocated workers to sustain the rate at the worst expected latency. By Little's law, workers needed is roughly rate x worst latency; at 1,200 req/s and 2 s worst-case latency, about 2,400 concurrent workers. If the generator cannot allocate them it drops or delays iterations; a test that reports dropped iterations is not a valid pass.

Example arrival-rate scenario in a scripted load tool (verify option names against the installed version):
```javascript
export const options = {
  scenarios: {
    ramp: {
      executor: 'ramping-arrival-rate',
      startRate: 100, timeUnit: '1s',
      preAllocatedVUs: 500, maxVUs: 3000,
      stages: [
        { target: 1200, duration: '10m' },   // ramp to peak
        { target: 1200, duration: '30m' },   // hold
        { target: 0, duration: '2m' },
      ],
    },
  },
  thresholds: {
    http_req_duration: ['p(99)<300'],
    http_req_failed: ['rate<0.001'],
    dropped_iterations: ['count<1'],
  },
};
```
A fixed-rate peak hold with a request function (verify option names against the installed version):
```javascript
import http from 'k6/http';
export const options = {
  scenarios: {
    peak: { executor: 'constant-arrival-rate', rate: 1200, timeUnit: '1s',
            duration: '30m', preAllocatedVUs: 400, maxVUs: 2000 },
  },
  thresholds: { http_req_duration: ['p(99)<300'], http_req_failed: ['rate<0.001'] },
};
export default function () { http.get(`${__ENV.BASE_URL}/checkout/quote`); }
```

Do not add a fixed sleep at the end of each iteration in an arrival-rate scenario; the executor already controls pacing, and a sleep only occupies workers.

Freshness: executor names and threshold syntax follow the tool's current documentation; last reviewed 2026-12.

## 3. Coordinated omission

When a tester sends request i+1 only after response i arrives, a 2-second stall delays every request that should have been sent during those 2 seconds. Those requests are never sent, so their (large) waiting time is never recorded. The tester "coordinates" with the system under test and omits the worst samples.

The fix is to record latency from the **intended** start time: the time the request would have been sent under the planned schedule. The demonstration below was executed (Python 3.14): 10,000 requests are planned every 10 ms; ten of them take 2 seconds.

```python
import math, random
random.seed(7)
interval_ms = 10.0
service = [1.0] * 9990 + [2000.0] * 10
random.shuffle(service)

naive = list(service)              # closed loop: only service time is seen
corrected, clock = [], 0.0
for i, s in enumerate(service):
    intended = i * interval_ms
    start = max(clock, intended)   # a stall delays later sends
    clock = start + s
    corrected.append(clock - intended)

def pct(data, p):
    d = sorted(data)
    return d[max(0, math.ceil(p / 100 * len(d)) - 1)]

for p in (50, 99, 99.9):
    print(p, pct(naive, p), round(pct(corrected, p)))
```
Observed output:

| Percentile | Naive (ms) | Corrected (ms) |
|---|---|---|
| p50 | 1 | 1 |
| p99 | 1 | 3,198 |
| p99.9 | 2,000 | 3,531 |

Only 0.1% of requests stalled, yet about 2% of planned requests waited behind a stall. The naive p99 says "1 ms"; users would see seconds.

Checks for any latency data set:
- Does the tool record from intended start, or use an open model? If not, treat tails as lower bounds.
- Is the reported request count close to rate x duration? A shortfall means the generator backed off.
- Are histograms recorded with enough range and precision for the tail (for example, high dynamic range histograms)?
- Are percentiles computed from merged histograms, not averaged across generators or intervals?

## 4. Test plans by type

Choosing the test by question:

| Question | Test | Shape | Pass criteria example |
|---|---|---|---|
| Do we meet the objective at expected peak? | Load | Ramp to peak arrival rate, hold 15-60 min | p99 and error rate within objective over the hold |
| Where is the knee and how does it fail? | Stress / breakpoint | Increase rate in steps until objectives break | Knee identified; failure is graceful (shedding, 429/503), not collapse |
| Can it absorb a sudden burst? | Spike | Jump from baseline to several times peak for minutes | Recovers within N minutes without manual action |
| Does it degrade over time? | Soak / endurance | Realistic load for 4-24 h | Flat memory, latency and error trends; no resource exhaustion |
| Is this commit slower? | Benchmark gate | Repeated micro or macro runs | CI for change excludes the tolerance ([regression gates](profiling-and-flame-graphs.md#5-statistical-regression-gates)) |
| How does throughput scale with nodes or threads? | Scalability | Measure X(N) at N = 1, 2, 4, 8... | USL fit; N* above planned size with margin |

### Load test
- Purpose: confirm objectives at expected peak.
- Shape: ramp over 5-15 minutes (lets autoscaling and caches react realistically), hold at peak for at least 15-30 minutes, ramp down.
- Pass: percentile thresholds and error rate over the hold window only; no dropped iterations; resource utilisation below planned headroom.

### Stress or breakpoint test
- Purpose: find the knee (where latency rises sharply) and the failure mode.
- Shape: steps of 10-20% above peak, each long enough to reach steady state (several minutes), until objectives fail or errors climb.
- Record at each step: throughput achieved vs offered, latency percentiles, errors by type, saturation signals (queue lengths, pool waits, CPU run queue, GC time).
- Pass: knee is above peak with the agreed margin; beyond the knee the system sheds load (fast rejections, 429/503) and recovers once load falls. Collapse - throughput falling as offered load rises, with timeouts cascading - is a finding even if the knee is high.

### Spike test
- Purpose: check bursts, cold caches and autoscaling lag.
- Shape: baseline, then a step to 3-10x peak for a few minutes, then back.
- Pass: errors bounded during the spike, recovery to baseline latency within the agreed time without manual action.

### Soak or endurance test
- Purpose: expose slow resource leaks and time-dependent behaviour.
- Shape: 60-80% of peak for 4-24 hours (longer if the release cycle is long and leaks are suspected).
- Watch: resident memory, heap after full GC, file descriptors, threads, connection counts, disk usage, log volume, queue depth, latency trend. Fit a trend line; a steady upward slope is a defect even when objectives still pass.

### Scalability test
- Purpose: learn how throughput changes with nodes, threads or partitions.
- Shape: measure maximum sustainable throughput at N = 1, 2, 4, 8, 16 and fit the Universal Scalability Law (see [capacity-math.md](capacity-math.md)).

## 5. Environment and hygiene

- Record versions (build, runtime, kernel, database), instance types, configuration flags and data snapshot ids with every run.
- Warm up (JIT, caches, connection pools) and exclude the warm-up from results, unless cold start is the question.
- Run the generator outside the system under test, in the same region, and monitor its CPU, network and dropped iterations.
- Disable or account for autoscaling when measuring a fixed size; enable it when testing elasticity.
- Stub third-party dependencies with a latency model drawn from production traces; never load-test someone else's service.
- Repeat each run at least three times; report the spread. If run-to-run variation exceeds the effect being tested, fix the environment before drawing conclusions.
- Get authorisation, set rate caps and keep a stop switch for any test on shared infrastructure.

## 6. Reporting template

1. Question and objective.
2. Workload model with evidence and assumptions.
3. Environment and versions; differences from production.
4. Test shape and generator model; generator health.
5. Results: percentiles with counts, throughput offered vs achieved, errors by type, saturation signals; charts over time.
6. Interpretation: knee, bottleneck, failure mode, confidence.
7. Limits: what was stubbed, what traffic shapes were not tested.
8. Actions and owners.
