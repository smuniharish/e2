# Schedule and earned value worked example

All figures are illustrative. Run the script at the end to reproduce every number.

## 1. Network and critical path
| Activity | Duration (weeks) | Predecessors |
|---|---|---|
| A Design | 3 | - |
| B Build module 1 | 5 | A |
| C Procure parts | 2 | A |
| D Build module 2 | 4 | C |
| E Integrate | 6 | B, D |
| F Write manuals | 3 | B |
| G Acceptance | 2 | E, F |

Forward pass (earliest start ES, earliest finish EF = ES + duration; ES = largest EF of predecessors). Backward pass (latest finish LF = smallest LS of successors, or project finish; LS = LF - duration). Total float = LS - ES. Free float = smallest ES of successors - EF.

| Activity | ES | EF | LS | LF | Total float | Free float |
|---|---|---|---|---|---|---|
| A | 0 | 3 | 0 | 3 | 0 | 0 |
| B | 3 | 8 | 4 | 9 | 1 | 0 |
| C | 3 | 5 | 3 | 5 | 0 | 0 |
| D | 5 | 9 | 5 | 9 | 0 | 0 |
| E | 9 | 15 | 9 | 15 | 0 | 0 |
| F | 8 | 11 | 12 | 15 | 4 | 4 |
| G | 15 | 17 | 15 | 17 | 0 | 0 |

Project finish: week 17. Critical path: A-C-D-E-G (3 + 2 + 4 + 6 + 2 = 17). B has 1 week of total float but no free float: any slip in B immediately delays F's earliest start, and more than 1 week delays the project. Note that the procurement path, not the larger build, is critical; schedules often surprise intuition.

## 2. Three-point estimates and simulation
| Activity | Optimistic | Most likely | Pessimistic | PERT mean (O + 4M + P) / 6 |
|---|---|---|---|---|
| A | 2 | 3 | 6 | 3.33 |
| B | 4 | 5 | 9 | 5.50 |
| C | 1 | 2 | 4 | 2.17 |
| D | 3 | 4 | 8 | 4.50 |
| E | 4 | 6 | 11 | 6.50 |
| F | 2 | 3 | 5 | 3.17 |
| G | 1 | 2 | 3 | 2.00 |

A Monte Carlo simulation (20,000 runs, triangular distributions with the ranges above, fixed random seed 42) gives:
- mean finish about 20.2 weeks; median about 20.1; 80th percentile about 22.0;
- probability of finishing within 19 weeks about 30 percent; the deterministic most-likely plan of 17 weeks is rarely achieved.

Two effects explain the gap: ranges are skewed to the right (overruns are larger than underruns), and where paths merge (E waits for both B and D) the later of two uncertain paths drives the start, so merge points push the finish later than any single path suggests. Commit to dates at an agreed confidence level (for example the 80th percentile) and hold the difference as schedule contingency owned by the project manager or sponsor according to tolerances. Simulated percentages vary slightly with the seed and number of runs; report them rounded.

## 3. Earned value at a status date
Budget at completion (BAC) 200 (currency thousands). At month 6: planned value PV 120, earned value EV 100 (budgeted value of work actually completed, measured by objective rules such as 0/100 for short packages or milestones with agreed weights), actual cost AC 125.

| Measure | Formula | Value | Reading |
|---|---|---|---|
| Cost variance | EV - AC | -25 | Overspent for work done |
| Schedule variance | EV - PV | -20 | Less work done than planned (in money terms) |
| Cost performance index | EV / AC | 0.80 | 80 cents of value per unit spent |
| Schedule performance index | EV / PV | 0.83 | Progress at 83 percent of planned rate |
| Estimate at completion (cost efficiency continues) | BAC / CPI | 250 | Forecast overrun 50 |
| Estimate at completion (cost and schedule pressure both persist) | AC + (BAC - EV) / (CPI x SPI) | 275 | Pessimistic bound |
| Estimate at completion (remaining work at budget rate) | AC + (BAC - EV) | 225 | Optimistic; justify why performance will change |
| Estimate to complete | EAC - AC | 125 (using EAC 250) | Funds still needed |
| Variance at completion | BAC - EAC | -50 | Overrun at completion |
| To-complete performance index | (BAC - EV) / (BAC - AC) | 1.33 | Remaining work must be done at 1.33 efficiency to hit BAC |

Interpretation: a TCPI of 1.33 after a CPI of 0.80 is not credible; report a forecast range of 250-275, explain causes, and present recovery options or a change request to the sponsor. Check schedule on the critical path as well, because SPI in money terms can hide a late critical activity behind early non-critical work.

## 4. Risk expected values
| Risk | Probability | Cost impact | Expected value |
|---|---|---|---|
| Supplier delivers parts late, causing rework | 0.3 | 40 | 12 |
| Integration test fails, needing redesign | 0.1 | 150 | 15 |
| Exchange-rate movement on imported parts | 0.5 | 10 | 5 |
| Total | | | 32 |

The sum of expected values (32) is a starting point for cost contingency, not a guarantee: with only three risks the actual outcome will be 0, 10, 40, 150 or a combination. For material decisions, simulate risks together with estimate uncertainty and set contingency at the chosen confidence level. Low-probability, high-impact risks (here the redesign) need a specific response plan, not only contingency money.

## 5. Verification script
Python 3 standard library only.

```python
import random, statistics

acts = {"A": (3, []), "B": (5, ["A"]), "C": (2, ["A"]), "D": (4, ["C"]),
        "E": (6, ["B", "D"]), "F": (3, ["B"]), "G": (2, ["E", "F"])}
ES, EF = {}, {}
for a in acts:  # dictionary is in topological order
    d, preds = acts[a]
    ES[a] = max([EF[p] for p in preds], default=0)
    EF[a] = ES[a] + d
T = max(EF.values())
succ = {a: [b for b in acts if a in acts[b][1]] for a in acts}
LS, LF = {}, {}
for a in reversed(list(acts)):
    LF[a] = min([LS[s] for s in succ[a]], default=T)
    LS[a] = LF[a] - acts[a][0]
for a in acts:
    ff = min([ES[s] for s in succ[a]], default=T) - EF[a]
    print(a, ES[a], EF[a], LS[a], LF[a], "TF", LS[a] - ES[a], "FF", ff)
print("finish", T)

BAC, PV, EV, AC = 200, 120, 100, 125
CPI, SPI = EV / AC, EV / PV
print("CV", EV - AC, "SV", EV - PV, "CPI", CPI, "SPI", round(SPI, 3))
print("EAC", BAC / CPI, "EAC2", round(AC + (BAC - EV) / (CPI * SPI), 2), "EAC3", AC + BAC - EV)
print("TCPI", round((BAC - EV) / (BAC - AC), 3))

random.seed(42)
tri = {"A": (2, 3, 6), "B": (4, 5, 9), "C": (1, 2, 4), "D": (3, 4, 8),
       "E": (4, 6, 11), "F": (2, 3, 5), "G": (1, 2, 3)}  # low, mode, high
runs = []
for _ in range(20000):
    d = {k: random.triangular(lo, hi, mode) for k, (lo, mode, hi) in tri.items()}
    ef = {}
    for a in acts:
        ef[a] = max([ef[p] for p in acts[a][1]], default=0) + d[a]
    runs.append(ef["G"])
runs.sort()
print("mean", round(statistics.mean(runs), 2), "P50", round(runs[10000], 2),
      "P80", round(runs[16000], 2), "P(<=19)", sum(r <= 19 for r in runs) / len(runs))
print("risk EV", sum(p * i for p, i in [(0.3, 40), (0.1, 150), (0.5, 10)]))
```

Observed output: critical activities A, C, D, E, G with zero float; B total float 1; F total and free float 4; finish 17; CV -25, SV -20, CPI 0.8, SPI 0.833; EAC 250, 275 and 225; TCPI 1.333; mean about 20.2, P50 about 20.1, P80 about 22.0, P(<=19) about 0.30; risk expected value 32.
