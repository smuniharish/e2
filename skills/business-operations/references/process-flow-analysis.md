# Process flow analysis

Procedure and worked example for steps 4 to 8 of the business-operations workflow.

## 1. Data collection plan
| Measure | Definition | Source | Minimum sample |
|---|---|---|---|
| Demand | Items arriving per day (or hour), by variant | Case system, inbox, order log | 4-8 weeks to see weekly pattern; a year for seasonality |
| Effort per item | Hands-on minutes per step, excluding waiting | Time study, system activity logs | 30 items per step and variant |
| Available time | Paid time minus breaks, meetings, training, absence, other duties | Rosters, time records | Current period |
| WIP | Items started but not finished, counted at the same time daily | Case system snapshot | 10 daily snapshots |
| Lead time | Request received to customer outcome delivered | Timestamps | 50 completed items |
| First pass yield | Share of items passing a step without rework or return | Rework flags, returns | 100 items |
| Rework destination | Which step redoes the work | Case history | Same sample |

Record start and end event definitions in writing; most disagreements about lead time are definition disagreements.

## 2. Formulas
| Quantity | Formula |
|---|---|
| Takt time | available minutes per period / demand per period |
| Step capacity per period | people x available minutes / minutes per item |
| Step load including same-step rework | demand / FPY (each failed pass returns to the same step until it passes) |
| Utilisation | load / capacity |
| Rolled throughput yield | product of step FPYs |
| Lead time (Little's Law) | average WIP / average throughput |
| Process cycle efficiency | value-added minutes / (lead time in working minutes) |
| Single-queue waiting approximation | average wait about (u / (1 - u)) x service time, for random arrivals and service |

Caveats: the queueing approximation is for intuition and ranking, not precise prediction; pooled teams with several servers wait less than the single-queue figure at the same utilisation, and high variability in arrivals or effort makes waits longer. When decisions are expensive or variability is extreme, simulate.

## 3. Worked example
Approval process; demand 120 items per day; 420 available minutes per person per day.

| Step | Minutes per item | People | FPY | Capacity per day | Load incl. rework | Utilisation |
|---|---|---|---|---|---|---|
| Intake | 3 | 1 | 0.98 | 140.0 | 122.4 | 0.87 |
| Verify | 6 | 2 | 0.90 | 140.0 | 133.3 | 0.95 |
| Approve | 4 | 1 | 0.95 | 105.0 | 126.3 | 1.20 |
| Fulfil | 5 | 2 | 0.99 | 168.0 | 121.2 | 0.72 |

- Takt = 3.5 minutes per item.
- RTY = 0.83: only 83 percent of items pass every step first time.
- Observed WIP 600 items gives lead time 5.0 working days.
- Value-added time 18 minutes; PCE = 18 / (5 x 420) = 0.86 percent. Over 99 percent of lead time is waiting.

Options:

| Option | Effect | Utilisation after | Comment |
|---|---|---|---|
| Add one approver | Approve capacity 210 | Approve 0.60; verify stays 0.95 | Necessary (approve is over 1.0) but not sufficient |
| Raise verify FPY from 0.90 to 0.97 by fixing input quality at intake | Verify load 123.7 | Verify 0.88 | Cheapest if the cause of verify failures is known |
| Add a third verifier | Verify capacity 210 | Verify 0.63 | Costly; still pays for rework |
| Cap WIP at 240 items once flow is balanced | Lead time 2.0 days at same throughput | n/a | Little's Law: lower WIP at constant throughput shortens lead time |

Recommended sequence: add the approver (step is overloaded), fix verify input quality (root cause of rework) and then cap WIP to convert the capacity gain into shorter lead time. Re-measure before adding a verifier.

Single-queue intuition for the waits: u / (1 - u) is 1.3 at 0.57, 4.0 at 0.80, 7.3 at 0.88 and 19.0 at 0.95.

## 4. Verification script
Python 3 standard library only; output must match the tables.

```python
from math import prod

avail = 420
demand = 120
steps = {
    "intake": (3, 1, 0.98),
    "verify": (6, 2, 0.90),
    "approve": (4, 1, 0.95),
    "fulfil": (5, 2, 0.99),
}
print("takt minutes", avail / demand)
for name, (ct, ppl, fpy) in steps.items():
    cap = ppl * avail / ct
    load = demand / fpy
    print(name, "capacity", round(cap, 1), "load", round(load, 1), "utilisation", round(load / cap, 3))
print("RTY", round(prod(f for _, _, f in steps.values()), 4))
wip = 600
lead_days = wip / demand
va = sum(ct for ct, _, _ in steps.values())
print("lead time days", lead_days, "PCE %", round(100 * va / (lead_days * avail), 2))
for u in (0.57, 0.8, 0.88, 0.95):
    print("u", u, "u/(1-u)", round(u / (1 - u), 1))
print("verify FPY .97 util", round((demand / 0.97) / (2 * avail / 6), 3))
print("verify 3 people util", round((demand / 0.90) / (3 * avail / 6), 3))
print("approve 2 people util", round((demand / 0.95) / (2 * avail / 4), 3))
print("lead time at WIP 240", 240 / demand)
```

## 5. Future-state design heuristics
- Move the decision to where the information is created; every handoff adds a queue and a chance of loss.
- Separate simple and complex variants into different streams when effort differs by a factor of three or more.
- Reduce batch sizes: daily batching of items that could flow individually adds up to a day of waiting per batch point.
- Make quality checks at the source mistake-proof (mandatory fields, validation rules, checklists) rather than inspecting later.
- Level the load across the day or week where demand allows.
- Keep a visible WIP limit per step; stop starting, start finishing.
- After any change, recompute utilisation for every step: the bottleneck moves.

## 6. Swimlane modelling conventions
- One pool per organization; one lane per role or system inside it; message flows only between pools.
- Every model has a single clear start event per trigger and explicit end events for every outcome (approved, rejected, withdrawn).
- Label activities verb-object ("Verify identity"); label gateway outgoing flows with the condition.
- Use exclusive gateways for either-or decisions and parallel gateways for work that genuinely runs concurrently; close every split with a matching join.
- Show rework as an explicit loop back to the step that redoes the work, annotated with the observed rework rate.
- Annotate queues with average waiting time and WIP so the diagram shows where time goes.
- Keep the level of detail consistent within one diagram; push task detail into SOPs.
