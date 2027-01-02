# Queueing and Scalability Arithmetic

Simple laws predict where a system will saturate before any test is run, and they catch impossible measurements afterwards. All code here was executed with Python 3.14; numbers are illustrative.

## 1. Little's law

L = λW. The mean number of items in a system (L) equals the mean arrival rate (λ) times the mean time each spends in it (W). It needs only a stable system observed over a window long enough that items in flight at the edges do not matter. It applies to any boundary: a whole service, one thread pool, one connection pool, one queue.

Uses:
- **Size pools.** 1,200 requests/s, each making 1.5 database calls of 40 ms: 1,200 x 1.5 x 0.040 = 72 connections busy on average. A pool of 50 will queue; the average says nothing about bursts, so add headroom from the peak-to-mean ratio.
- **Size generators.** An open-model load generator at 1,200 req/s facing 2 s worst-case latency needs about 2,400 concurrent workers.
- **Sanity-check telemetry.** If a dashboard shows 300 requests in flight, 1,200 req/s and 50 ms mean latency, one of the numbers is wrong (1,200 x 0.05 = 60, not 300).
- **Queue time from queue length.** A queue holding on average 5,000 messages drained at 500 messages/s means about 10 s of waiting.

Quick check of the same numbers (executed):
```python
rate, latency = 1200.0, 0.250            # req/s, mean seconds in system
print(rate * latency)                    # Little's law: 300 requests in flight
print(1200 * 1.5 * 0.040)                # 1.5 DB calls/request at 40 ms -> 72 busy connections
print(1200 * 0.0025 / 8)                 # utilisation law: 2.5 ms CPU/request on 8 cores -> 0.375
```
A 50-connection pool cannot serve 72 average concurrent queries: the pool is the predicted bottleneck before any test runs.

## 2. Utilisation law and response time near saturation

U = X x S: utilisation equals throughput times service demand per request at that resource. With 2.5 ms of CPU per request on 8 cores at 1,200 req/s, U = 1,200 x 0.0025 / 8 = 0.375.

Maximum throughput of a resource is 1 / S per server. The resource with the largest total service demand per request is the bottleneck; it bounds throughput for the whole system no matter how fast everything else is.

Response time grows non-linearly with utilisation. For the simplest single-server queue with random arrivals and service times, mean response time is R = S / (1 - U):

| Utilisation | R with S = 10 ms |
|---|---|
| 0.50 | 20 ms |
| 0.80 | 50 ms |
| 0.90 | 100 ms |
| 0.95 | 200 ms |
| 0.99 | 1,000 ms |

Real systems differ in detail (multiple servers, different distributions), but the shape holds: the last 10-20% of utilisation costs most of the latency, and tail percentiles grow faster than the mean. For latency-sensitive resources, set utilisation targets well below 1 and verify with measurement. Burstier arrivals or more variable service times make the curve steeper.

## 3. Universal Scalability Law

Relative capacity at N (threads, nodes, clients):

C(N) = N / (1 + α(N - 1) + βN(N - 1))

- α (contention): the fraction of work that is serialised - a global lock, a single leader, a shared queue. With β = 0 this reduces to Amdahl's law and throughput approaches 1/α asymptotically.
- β (coherency): the cost of keeping shared state consistent - cache-line bouncing, cross-node coordination, distributed locks, gossip. Each pair of participants adds cost, so throughput reaches a peak and then **falls**.
- Peak at N* = sqrt((1 - α) / β).

Throughput X(N) = X(1) x C(N).

### Fitting from measurements

Measure maximum sustainable throughput at several N, including N = 1. With C(N) = X(N) / X(1), the model linearises to

N / C(N) - 1 = α(N - 1) + βN(N - 1)

which is a least-squares problem in two unknowns with no intercept. Executed example:

```python
import math

def usl(n, lam, alpha, beta):
    return lam * n / (1 + alpha * (n - 1) + beta * n * (n - 1))

def fit_usl(points):
    x1 = dict(points)[1]
    rows = [(n - 1, n * (n - 1), n / (x / x1) - 1) for n, x in points if n != 1]
    s11 = sum(a * a for a, b, y in rows); s12 = sum(a * b for a, b, y in rows)
    s22 = sum(b * b for a, b, y in rows)
    t1 = sum(a * y for a, b, y in rows); t2 = sum(b * y for a, b, y in rows)
    det = s11 * s22 - s12 * s12
    return x1, (t1 * s22 - t2 * s12) / det, (s11 * t2 - s12 * t1) / det

measured = [(1, 950), (2, 1810), (4, 3260), (8, 5150), (16, 6600), (32, 6200)]
lam, alpha, beta = fit_usl(measured)
n_star = math.sqrt((1 - alpha) / beta)
print(round(alpha, 4), round(beta, 5), round(n_star, 1), round(usl(n_star, lam, alpha, beta)))
```
Observed: α = 0.0478, β = 0.00244, N* = 19.8, predicted peak about 6,700 req/s. Fitted values at N = 2, 4, 8, 16, 32 were 1,805, 3,240, 5,165, 6,600 and 6,200 - within 1% of measurements.

Interpretation:
- About 5% serialisation limits the curve early; at 32 workers coherency costs make throughput lower than at 16.
- Plans that assume 32 workers deliver 32 x 950 = 30,400 req/s are off by a factor of five.
- To scale further, reduce α (shard the lock, remove the single queue) or β (avoid cross-worker shared writes). Measuring which term dominates tells you which kind of fix will help.

### Caveats
- Fit to steady-state maximum throughput at each N, not to a single latency-bounded run.
- Use at least 4-6 distinct N values spanning the region you plan to operate in. Projections far beyond the largest measured N are guesses.
- Negative α or β usually means noisy data, a warm-up artefact, or a super-linear effect (for example, aggregate cache growing with nodes). Investigate rather than reporting the fit.
- Use a proper non-linear fit with confidence intervals for decisions with material cost; the linearised fit is a quick check.

## 4. Fan-out and tail latency

If a request waits for k independent backend calls and each exceeds its p99 with probability 0.01, the probability that at least one exceeds it is 1 - 0.99^k. For k = 20 that is about 18%; for k = 100 about 63%. Mitigations: reduce fan-out, set per-call deadlines, use hedged or backup requests carefully (they add load), and set backend objectives at a higher percentile than the front-end objective.

## 5. Checklist for a capacity statement

- Workload model and the arrival rate the statement applies to.
- Bottleneck resource and its service demand per request.
- Utilisation target and the latency it implies, verified by a load test.
- Scaling model (USL fit or measured curve) with its valid range of N.
- Headroom for peak-to-mean ratio, failures (losing a zone or node) and growth.
- Hand the result to the capacity planning process for forecasting and procurement.
