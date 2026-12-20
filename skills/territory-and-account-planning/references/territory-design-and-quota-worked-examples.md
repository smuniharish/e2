# Territory design and quota worked examples

All inputs below are illustrative assumptions chosen to show the arithmetic. Replace them with measured data; never present these values as benchmarks. Every number was recomputed in Python.

## 1. Account potential

Potential estimates the spend an account could direct to the offering, regardless of current share. A transparent driver model is easier to defend than an opaque score.

```
potential = units of driver x expected adoption rate x annual price per unit
example: 2,000 employees x 0.6 expected users x 300 per user per year = 360,000 per year
```
Validation steps:
1. Compare potential with actual spend for mature customers; potential must be at or above current spend unless the model is wrong.
2. Check rank correlation between potential and historical bookings across accounts; low correlation means either the model or the coverage is poor - investigate before using it for quotas.
3. Let sellers challenge specific accounts with evidence; record overrides and their reason.
4. Version the model and keep its inputs, so next year's changes are explainable.

## 2. Workload and capacity

Workload is built from the coverage model, not from opinions about how busy people feel.

| Segment | Accounts | Touches per account per year | Hours per touch | Direct hours |
|---|---|---|---|---|
| A strategic | 12 | 40 | 2.0 | 960 |
| B key | 60 | 12 | 1.5 | 1,080 |
| C core | 150 | 4 | 1.0 | 600 |
| Total | | | | 2,640 |

```
travel allowance (assumed 25% of direct hours)   660
total workload                                  3,300 hours
verified selling hours per seller (assumed)     1,100 hours
required sellers                                3,300 / 1,100 = 3.0
```
Verify selling hours from calendars or activity sampling: annual working hours minus leave, training, internal meetings and administration. Show the gap between required and available headcount; it is an input to `workforce-planning`, not something to hide in quotas.

## 3. Balance metrics

| Metric | Formula | Use |
|---|---|---|
| Potential index | territory potential / mean territory potential | Opportunity balance |
| Workload index | territory workload / mean workload | Effort balance |
| Utilisation | territory workload / seller capacity | Feasibility |
| Coefficient of variation | population standard deviation / mean | Overall dispersion |
| Max/min ratio | largest / smallest | Extreme imbalance |
| Disruption | revenue (or accounts, or open pipeline) changing owner / total | Customer and seller impact |

### Before and after rebalancing
```
before                 T1     T2     T3     T4
potential (k)          5,200  3,900  6,100  4,800
workload (h)           1,150    980  1,320  1,010
potential index        1.04   0.78   1.22   0.96
workload index         1.03   0.88   1.18   0.91
CV potential 0.158; CV workload 0.121; max/min potential 1.56
utilisation at 1,100 h capacity: T3 = 1.20 (overloaded), T2 = 0.89

move: accounts with potential 700k, workload 160 h, historical bookings 450k from T3 to T2

after                  T1     T2     T3     T4
potential (k)          5,200  4,600  5,400  4,800
workload (h)           1,150  1,140  1,160  1,010
potential index        1.04   0.92   1.08   0.96
workload index         1.03   1.02   1.04   0.91
CV potential 0.063; CV workload 0.055; max/min potential 1.17
disruption = 450 / 18,000 historical bookings = 2.5%
```
All potential indices now fall within an illustrative plus or minus 15 percent band at a disruption cost of 2.5 percent of bookings. Before approving, check that the moved accounts have no late-stage opportunities, or apply the open-pipeline credit rule.

### Iterative alignment procedure
1. Start from current assignments (continuity is the default).
2. Rank territories by deviation from the tolerance band.
3. Candidate moves: accounts on borders between an over- and an under-loaded territory, uncovered accounts, accounts with weak relationships (few recent touches), accounts without open late-stage deals.
4. Apply the move that most reduces imbalance per unit of disruption; recompute.
5. Stop when all territories are in tolerance or disruption reaches its limit; record any remaining exceptions with reasons.
6. Review the draft with front-line managers for local knowledge; record each judgement-based change.

## 4. Quota allocation

### Blended method
```
plan target                      20,000k
weights                          w = 0.6 potential share, 0.4 history share
territory  potential  history   share = 0.6 x pot/20,000 + 0.4 x hist/18,000   quota
T1         5,200      4,600     0.2582                                         5,164k
T2         3,900      3,800     0.2014                                         4,029k
T3         6,100      5,000     0.2941                                         5,882k
T4         4,800      4,600     0.2462                                         4,924k
sum                                                                            20,000k
```
Quota-to-potential ratios: T1 0.99, T2 1.03, T3 0.96, T4 1.03. Large differences in this ratio indicate that some sellers must capture a much bigger share of their market than others; adjust or document why.

(The quota table uses the pre-rebalancing territories; rerun it after alignment is final.)

### Over-assignment
```
summed quotas set at 110% of plan: 22,000k
if sellers on average attain 91% of quota: 22,000 x 0.91 = 20,020k, about 100% of plan
```
Over-assignment protects the plan against vacancies and misses, but it lowers expected attainment and therefore expected pay. Decide it explicitly, disclose the policy internally, and check the effect on expected payout with `sales-commission-operations`.

### Ramp quota for a new hire
```
full monthly quota 100k
months 1-3: 0%, 25%, 50%; months 4-6: 75%; months 7-12: 100%
first-year quota = 0 + 25 + 50 + 75 + 75 + 75 + 6 x 100 = 900k (vs 1,200k fully ramped)
```
Set ramp schedules from historical time-to-productivity of comparable hires, and make sure the commission plan states how ramp quotas and any draws interact.

### Interim pacing
Split the annual quota into quarterly or half-year targets that reflect seasonality (for example, each quarter's share of historical bookings). Pacing targets tied to interim incentives help keep effort steady; make sure annual and interim targets are consistent so that hitting all interim targets implies hitting the annual one.

## 5. Quota fairness and reasonableness tests

| Test | Pass condition (set by policy) |
|---|---|
| Plan reconciliation | Sum of quotas = plan x (1 + over-assignment), exactly |
| Quota-to-potential dispersion | Ratios within an agreed band; exceptions documented |
| Growth demanded | Quota / last year's bookings per territory within an agreed range, or justified by potential |
| Historical attainability | Distribution of attainment last year under the same method was not extremely skewed |
| Group comparison | No unexplained differences in quota-to-potential or attainment between seller groups |
| Change control | Mid-period changes follow plan terms and are approved |

## 6. Python check

```python
import statistics as st
pots = {"T1": 5200, "T2": 3900, "T3": 6100, "T4": 4800}
hist = {"T1": 4600, "T2": 3800, "T3": 5000, "T4": 4600}
plan, w = 20000, 0.6
P, H = sum(pots.values()), sum(hist.values())
quota = {k: plan * (w * pots[k] / P + (1 - w) * hist[k] / H) for k in pots}
print({k: round(v) for k, v in quota.items()}, round(sum(quota.values())))
vals = list(pots.values())
print("CV potential", round(st.pstdev(vals) / st.mean(vals), 3))
```
