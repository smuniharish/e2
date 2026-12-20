# Capacity, S&OP and scheduling

Implementation detail for the `production-planning` skill. Numbers are verified by calculation.

## 1. Rough-cut capacity planning

Key resource: 2 machines, 8 hours per shift, 1 shift, 5 days, utilisation 0.85, efficiency 0.95.

```text
Available capacity = 2 x 8 x 5 x 0.85 x 0.95 = 64.6 hours per week
Load per unit: product A 0.12 h, product B 0.18 h
```

| Week | MPS A | MPS B | Load (h) | Load / capacity |
|---|---|---|---|---|
| 1 | 300 | 150 | 36.0 + 27.0 = 63.0 | 98% |
| 2 | 320 | 150 | 38.4 + 27.0 = 65.4 | 101% |
| 3 | 280 | 200 | 33.6 + 36.0 = 69.6 | 108% |
| 4 | 360 | 180 | 43.2 + 32.4 = 75.6 | 117% |

Total 4-week load 273.6 h against 258.4 h capacity: levelling alone cannot fix it (15.2 h short). Options in order of typical preference: build ahead in weeks before the overload if inventory is acceptable, overtime (15.2 / (0.85 x 0.95), about 19 machine-hours at the same utilisation and efficiency), alternate routing, subcontract, or move MPS quantities with customer agreement. Record the cost and service impact of each.

Utilisation (share of time the resource is scheduled to work) and efficiency (standard hours produced per hour worked) should come from history, not ideal values.

## 2. Capacity requirements planning

CRP repeats the load calculation for every work centre using released and planned orders, routing times and lead-time offsets. It shows when, not only how much, load arrives. Use it to:
- spot periods above capacity and move orders within slack;
- identify where queues will grow;
- confirm overtime or extra shifts in time to staff them.

## 3. S&OP monthly cycle

| Step | Owner | Output |
|---|---|---|
| Data gathering | Planning | Actuals, forecast accuracy, inventory, backlog |
| Demand review | Sales and marketing | Unconstrained demand plan by family, assumptions, risks |
| Supply review | Operations | Constrained supply plan, capacity gaps, options |
| Financial reconciliation | Finance | Plan in revenue, cost, inventory value; gaps to budget |
| Pre-meeting | Cross-functional | Scenarios and recommendations |
| Executive meeting | Leadership | Decisions, one agreed plan, open issues with owners |

Planning strategies at family level:
- **Chase**: output follows demand; costs of hiring, overtime and idle time.
- **Level**: steady output; inventory builds before peaks or backlog grows.
- **Hybrid**: level base with flexible capacity for peaks.

## 4. Dispatching rules on one job set

Four jobs waiting at time 0 on one resource:

| Job | Processing time | Due date |
|---|---|---|
| J1 | 6 | 8 |
| J2 | 2 | 6 |
| J3 | 8 | 18 |
| J4 | 3 | 15 |

| Rule | Sequence | Mean flow time | Mean tardiness | Max tardiness | Tardy jobs |
|---|---|---|---|---|---|
| FCFS | J1, J2, J3, J4 | 12.25 | 1.5 | 4 | 2 |
| SPT | J2, J4, J1, J3 | 9.25 | 1.0 | 3 | 2 |
| EDD | J2, J1, J4, J3 | 10.0 | 0.25 | 1 | 1 |

Example detail for EDD: completions J2 at 2, J1 at 8, J4 at 11, J3 at 19; only J3 is late by 1. SPT minimises mean flow time for a single resource; EDD minimises the maximum lateness.

**Critical ratio** at time 0 = (due date - now) / remaining work: J1 8/6 = 1.33, J2 6/2 = 3.0, J3 18/8 = 2.25, J4 15/3 = 5.0. Lowest ratio goes first; a ratio below 1 means the job cannot finish on time without acceleration. Recompute the ratio as time passes.

With several resources, rules interact; test them by simulation on real routings before adopting.

## 5. Constraint management (drum-buffer-rope)

1. Identify the constraint: the resource with the highest load relative to capacity, persistent queues in front, or starved resources after it.
2. Exploit it: no idle time at breaks, quality checks before it, minimal changeovers, best operators.
3. Subordinate everything else: release material at the pace the constraint can consume (rope), keep a time buffer of work in front of it (buffer), schedule the constraint in detail (drum).
4. Elevate it: add capacity only after exploitation.
5. Repeat when the constraint moves.

An hour lost at the constraint is lost for the whole plant; an hour saved at a non-constraint is often a mirage.

## 6. OEE calculation

| Item | Value |
|---|---|
| Planned production time | 480 min |
| Downtime (breakdowns, changeovers) | 60 min |
| Run time | 420 min |
| Ideal cycle time | 0.5 min per unit |
| Units produced | 700 |
| Good units | 680 |

```text
Availability = 420 / 480                 = 0.875
Performance  = (700 x 0.5) / 420          = 0.8333
Quality      = 680 / 700                  = 0.9714
OEE          = 0.875 x 0.8333 x 0.9714    = 0.7083 (about 70.8%)
```

Equivalently, OEE = good units x ideal cycle time / planned time = 680 x 0.5 / 480 = 0.7083. Track losses by category (breakdowns, setups, minor stops, reduced speed, start-up rejects, process defects) and attack the largest. Do not compare OEE across sites with different definitions of planned time or ideal cycle time.

## 7. Schedule performance measures

| Measure | Definition |
|---|---|
| Schedule adherence | Orders (or quantity) completed in the scheduled period and sequence / scheduled |
| On-time completion | Orders completed by due date / orders due |
| Plan stability | MPS changes within frozen and slushy fences / MPS lines |
| Manufacturing lead time | Release to completion, median and spread |
| WIP | Units or value in process; with throughput gives flow time by Little's law |
