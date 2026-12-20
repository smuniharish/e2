# Staffing and queueing for support operations

This reference turns a contact forecast into the number of people needed per interval and shows how fragile that number is. All figures below were computed with the code in this file and cross-checked by hand at the boundaries.

## 1. Terms and units
| Symbol | Meaning | Unit |
|---|---|---|
| lambda | arrival rate of contacts in the interval | contacts per second |
| AHT | average handle time (talk or work plus after-contact work) | seconds |
| A | offered load = lambda x AHT | Erlangs (agent-busy equivalents) |
| N | agents logged in and available on the queue | agents |
| T | service-level threshold (for example 20 s) | seconds |
| rho | occupancy = A / N | fraction |

A queue is only stable when N > A. With N <= A the backlog grows without bound in the model, and in practice customers abandon.

## 2. Erlang C formulas (M/M/N queue)
Assumptions: arrivals are Poisson with a constant rate inside the interval, handle times are exponential and independent, service is first-come-first-served, customers never abandon or retry, and the system reaches steady state quickly inside each interval. Real centres violate several of these, so treat results as a planning approximation.

- Erlang B blocking probability via the stable recursion: B(0) = 1; B(k) = A x B(k-1) / (k + A x B(k-1)).
- Probability a contact waits: C(N, A) = N x B(N) / (N - A x (1 - B(N))).
- Service level: SL(T) = 1 - C(N, A) x exp(-(N - A) x T / AHT).
- Average speed of answer: ASA = C(N, A) x AHT / (N - A).
- Occupancy: rho = A / N.

The recursion avoids computing large factorials and stays numerically stable for hundreds of agents.

## 3. Reference implementation (Python 3, standard library)
```python
import math

def erlang_c(n, a):
    """Probability that an arriving contact has to wait (M/M/n, no abandonment)."""
    if n <= a:
        return 1.0
    b = 1.0
    for k in range(1, n + 1):
        b = a * b / (k + a * b)          # Erlang B recursion
    return n * b / (n - a * (1 - b))

def service_level(n, a, aht, t):
    return 1 - erlang_c(n, a) * math.exp(-(n - a) * t / aht)

def asa(n, a, aht):
    return erlang_c(n, a) * aht / (n - a)

def min_agents(a, aht, t, target):
    n = math.floor(a) + 1
    while service_level(n, a, aht, t) < target:
        n += 1
    return n

if __name__ == "__main__":
    a = 240 / 1800 * 300                  # 40 Erlangs
    n = min_agents(a, 300, 20, 0.80)
    print(n, round(service_level(n, a, 300, 20), 3), round(asa(n, a, 300), 1))
    # expected output: 46 0.822 13.3
```

## 4. Worked example
Interval: 30 minutes. Forecast 240 contacts, AHT 300 s, target 80 percent answered within 20 s.

1. lambda = 240 / 1800 = 0.1333 contacts per second.
2. A = 0.1333 x 300 = 40 Erlangs.
3. Try N from 41 upward:

| N | P(wait) | SL(20 s) | ASA (s) | Occupancy |
|---|---|---|---|---|
| 41 | 0.823 | 23.0% | 246.9 | 97.6% |
| 42 | 0.671 | 41.3% | 100.6 | 95.2% |
| 43 | 0.541 | 55.7% | 54.1 | 93.0% |
| 44 | 0.432 | 66.9% | 32.4 | 90.9% |
| 45 | 0.341 | 75.6% | 20.4 | 88.9% |
| 46 | 0.266 | 82.2% | 13.3 | 87.0% |
| 47 | 0.205 | 87.2% | 8.8 | 85.1% |
| 48 | 0.156 | 90.9% | 5.8 | 83.3% |

4. Minimum N meeting 80/20 is 46.
5. Convert to scheduled heads with shrinkage s (share of paid time unavailable for contacts): scheduled = N / (1 - s). With s = 0.30, 46 / 0.70 = 65.7, so schedule 66.
6. Sanity check with the square-root staffing rule N approx A + beta x sqrt(A): with beta = 1, 40 + 6.3 = 46.3. The rule is a quick plausibility check, not a substitute for the calculation.

## 5. Sensitivity: why plans must be stress-tested
Holding N = 46 and letting reality differ from the forecast:

| Scenario | A | SL(20 s) | ASA (s) |
|---|---|---|---|
| As forecast | 40 | 82.2% | 13.3 |
| Volume or AHT +10% | 44 | 40.2% | 102.5 |

A 10 percent error near the staffing limit halves the service level and multiplies waiting roughly eightfold. Present every plan with at least this +10 percent case, and decide in advance which lever is used (overtime list, deferring offline work, callback offer, overflow to another skill group).

## 6. Pooling and scale
- Two separate queues each with A = 20 need 25 agents each (50 total) to reach 80/20. One pooled queue with A = 40 needs 46. Pooling saves agents because idle capacity in one queue can absorb peaks in the other.
- Doubling load from A = 40 to A = 80 needs 88 agents, not 92. Larger pools run at higher occupancy for the same service level.
- The cost of pooling is skill breadth. Use skills-based routing with overflow rather than fully separate queues when specialist knowledge is needed.

## 7. Abandonment, retrials and blended work
- Erlang C ignores customers who hang up. With material abandonment, observed waits are shorter than Erlang C predicts and observed service level may look better than the model while some demand is silently lost. Use an abandonment-aware model (Erlang A, which adds exponential patience) or discrete-event simulation, and report abandonment rate alongside service level.
- Retrials inflate apparent volume: count unique customers as well as contacts.
- Chat with concurrency (an agent handles several chats) breaks the one-agent-one-contact assumption; simulate, or model effective AHT per concurrent slot only after measuring how handle time stretches with concurrency.
- Email and web forms are deferred work. Size them by workload: required agents = (arrivals x AHT) / (productive minutes per agent). Example: 1,200 emails per day x 8 min = 9,600 min; an 8-hour shift with 30 percent shrinkage gives 336 productive min; 9,600 / 336 = 28.6, so 29 agents, before any backlog recovery.
- Little's Law (L = lambda x W) links backlog to age for stable systems: 1,200 arrivals per day with a target average time in system of 0.5 day implies a steady backlog of about 600 open items. A backlog well above that signals the age target is being missed even if daily throughput looks fine.

## 8. Forecasting inputs
- Forecast per channel per 15 or 30 minute interval, from history with weekly and annual seasonality, known events (releases, billing runs, outages, holidays) and marketing calendar.
- Measure accuracy per interval with weighted absolute percentage error: sum of |actual - forecast| divided by sum of actual. Track bias separately (sum of actual - forecast).
- Re-forecast intraday when the first intervals deviate beyond tolerance; publish the trigger and the actions in advance.
- Measure shrinkage by category (planned: breaks, training, meetings, coaching; unplanned: absence, system outages) and by interval, not as one annual number.

## 9. Sustainability checks
- Very high occupancy leaves no time to recover between difficult contacts and makes service level collapse under small surges; plan a ceiling agreed with team leads and review burnout indicators (absence, attrition, QA trend).
- Schedules must respect working-time rules, rest breaks and contracted hours, which are jurisdiction-specific; confirm locally.
- Do not use queueing results as individual productivity targets.

## 10. Verification checklist
- [ ] Offered load recomputed by hand for one interval.
- [ ] Minimum N reproduced with the code and the next-lower N shown to miss target.
- [ ] Shrinkage applied with measured, category-level values.
- [ ] +10 percent volume or AHT scenario reported with the chosen mitigation.
- [ ] Abandonment, concurrency and deferred work handled with an appropriate model rather than plain Erlang C.
- [ ] Forecast accuracy and bias tracked and fed back into the next plan.
