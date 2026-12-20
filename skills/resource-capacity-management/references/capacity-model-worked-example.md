# Capacity model worked example

A six-person analysis team planning a year by quarter. All figures are illustrative; replace assumptions with local calendars, contracts and historical data.

## 1. Availability per full-time person
| Line | Calculation | Hours |
|---|---|---|
| Gross contracted hours | 52 weeks x 37.5 | 1,950.0 |
| Annual leave | 25 days x 7.5 | -187.5 |
| Public holidays | 8 days x 7.5 | -60.0 |
| Expected absence (historical average) | 5 days x 7.5 | -37.5 |
| Mandatory training and development | 5 days x 7.5 | -37.5 |
| Available hours | | 1,627.5 (83.5 percent of gross) |
| Run work and support | 20 percent of available | -325.5 |
| Meetings, administration | 10 percent of available | -162.75 |
| Plannable project hours per year | | 1,139.25 (58.4 percent of gross) |
| Per quarter (simple quarter split) | 1,139.25 / 4 | 284.8 |

Refinements: use actual calendars per location instead of an even quarterly split (holidays and leave cluster in some periods); pro-rate part-time contracts; include joiners and leavers by date with ramp-up for new starters (for example 50 percent productive in the first month); model leave plans in the periods where people actually take them.

## 2. Skills matrix
Proficiency: 0 none, 1 learning, 2 independent, 3 expert or can teach.

| Person | Process analysis | Data analysis | Requirements | Facilitation | Domain knowledge |
|---|---|---|---|---|---|
| P1 | 3 | 1 | 3 | 2 | 2 |
| P2 | 2 | 3 | 2 | 1 | 1 |
| P3 | 2 | 0 | 3 | 3 | 3 |
| P4 | 1 | 2 | 2 | 2 | 1 |
| P5 | 3 | 1 | 2 | 3 | 2 |
| P6 | 2 | 0 | 2 | 1 | 3 |

Reading: data analysis has only two people at level 2 or above (P2 and P4) and only one expert (P2): a constrained skill and a single point of failure. Domain knowledge expertise sits with P3 and P6. Cross-training candidates: P1 and P5 (level 1 in data analysis).

## 3. Demand versus capacity
Team plannable capacity per quarter = 6 x 284.8 = 1,708.9 hours.

| Quarter | Demand (hours) | Load ratio | Gap (demand - capacity) |
|---|---|---|---|
| Q1 | 1,500 | 0.88 | -208.9 (spare) |
| Q2 | 1,900 | 1.11 | +191.1 (overload) |
| Q3 | 1,300 | 0.76 | -408.9 (spare) |
| Q4 | 1,750 | 1.02 | +41.1 (overload) |
| Year | 6,450 | 0.94 | -385.5 |

The year looks feasible at 94 percent, yet Q2 is 11 percent over. Constrained skill in Q2: data-analysis demand 700 hours against 2 x 284.8 = 569.6 hours, a load ratio of 1.23, which no amount of help from non-data analysts fixes quickly.

Heatmap colour rule (agree locally): below 0.7 grey (under-used, check demand completeness), 0.7-0.9 green, 0.9-1.0 amber (no slack), above 1.0 red (infeasible without action).

Options for Q2, with indicative assessment:
| Option | Effect | Lead time | Cost and risk |
|---|---|---|---|
| Move a non-urgent data workstream (150 hours) to Q3 using spare Q3 capacity | Q2 data load drops to 550 / 569.6 = 0.97 | Immediate, needs sponsor agreement | Delays one benefit by a quarter |
| Cross-train P1 and P5 in Q1 spare time | Adds some data capacity from Q2-Q3 | 1-2 quarters | Training time; productivity ramp |
| Contract a data analyst for Q2 | Adds about 450 hours | Weeks to months | Cost, onboarding, knowledge loss at exit |
| Overtime for P2 and P4 | Adds limited hours | Immediate | Working-time limits, fatigue, error risk; short-term only |
| Descope lower-priority analysis | Removes demand | Immediate | Benefits trade-off decided by portfolio owner |

## 4. Utilisation and queues
For reactive work arriving at random, the waiting time grows non-linearly with utilisation. In the simplest single-server queue model the average wait in queue relative to average service time is rho / (1 - rho):

| Utilisation rho | Wait / service time |
|---|---|
| 0.70 | 2.33 |
| 0.80 | 4.00 |
| 0.90 | 9.00 |
| 0.95 | 19.00 |

Real systems differ (several servers, variable work sizes), but the shape holds: planning reactive teams near 100 percent guarantees long queues.

Little's Law check: the team's request queue holds 24 items on average and completes 4 per week, so the average time a request spends in the system is 24 / 4 = 6 weeks. To get to 3 weeks without changing throughput, cut work in progress to 12 (limit intake, finish before starting); to keep 24 in progress, throughput must double. The law holds for long-run averages in a stable system using consistent units; it does not predict individual item times.

## 5. Working-time check before counting overtime
Many jurisdictions limit average weekly working time, require minimum daily and weekly rest and guarantee paid annual leave. For example, under the European Union working time directive, average weekly working time including overtime may not exceed 48 hours over a reference period (generally up to four months, with permitted extensions), workers are entitled to 11 consecutive hours of daily rest per 24 hours, a weekly uninterrupted rest period, rest breaks when the working day exceeds six hours and at least four weeks of paid annual leave. National laws transpose and vary these, may allow individual opt-outs or derogations, and collective agreements and contracts can be stricter. Freshness: working-time rules change through legislation and case law; last reviewed 2026-12. Confirm the applicable rules with HR or legal advisers.

Worked check with a 17-week reference period and a 40-hour normal week:
- 10 weeks at 52 hours, then 7 weeks at 40 hours: average = (520 + 280) / 17 = 47.06 hours, inside a 48-hour average.
- 14 weeks at 52 hours, then 3 weeks at 40 hours: average = (728 + 120) / 17 = 49.88 hours, above a 48-hour average: not plannable.
- Even within limits, check daily rest (a 12-hour day followed by an 8:00 start leaves less than 11 hours if the day ended after 21:00), fatigue and error risk for safety-relevant work, and whether the person's leave is still being taken.

## 6. Levelling versus smoothing
Project with two analysis activities that both need P2 for 4 weeks starting in week 1; activity X is on the critical path, activity Y has 6 weeks of total float.
- Smoothing: delay Y by 4 weeks (within its float). P2 is no longer overallocated and the finish date is unchanged.
- If Y had only 2 weeks of float, smoothing cannot remove the conflict: levelling would delay Y by 4 weeks and the project finish by 2 weeks, or another qualified person must take Y, or Y is split or descoped. Present these as options; do not silently move the finish date.

## 7. Verification script
Python 3 standard library.

```python
gross = 52 * 37.5
deductions = (25 + 8 + 5 + 5) * 7.5
available = gross - deductions
plannable = available * (1 - 0.20 - 0.10)
quarter = plannable / 4
team = 6 * quarter
print("gross", gross, "available", available, round(available / gross, 3))
print("plannable", plannable, "per quarter", round(quarter, 1), "team", round(team, 1))

demand = {"Q1": 1500, "Q2": 1900, "Q3": 1300, "Q4": 1750}
for q, d in demand.items():
    print(q, d, round(d / team, 3), round(d - team, 1))
print("year", round(sum(demand.values()) / (4 * team), 3))
print("data skill Q2", round(700 / (2 * quarter), 3), "after moving 150", round(550 / (2 * quarter), 3))

for rho in (0.7, 0.8, 0.9, 0.95):
    print("rho", rho, round(rho / (1 - rho), 2))
print("lead time", 24 / 4)
print("avg A", round((10 * 52 + 7 * 40) / 17, 2), "avg B", round((14 * 52 + 3 * 40) / 17, 2))
```

Expected output: gross 1950.0, available 1627.5 (0.835); plannable 1139.25, per quarter 284.8, team 1708.9; load ratios 0.878, 1.112, 0.761, 1.024; year 0.944; data skill 1.229, after moving 0.966; queue ratios 2.33, 4.0, 9.0, 19.0; lead time 6.0; averages 47.06 and 49.88.
