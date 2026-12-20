# Lifecycle cost and reliability math

Implementation detail for the `facilities-asset-management` skill. Numbers are verified by calculation; replace with real data.

## 1. Availability

```text
Inherent availability A = MTBF / (MTBF + MTTR)
```

Example: MTBF 1,200 h, MTTR 8 h: A = 1,200 / 1,208 = 0.99338 (99.34 percent), about 8 hours of downtime per 1,208 hours. Halving MTTR to 4 h gives 1,200 / 1,204 = 0.99668; doubling MTBF to 2,400 h gives 2,400 / 2,408 = 0.99668 as well. Both levers work; choose by cost. Operational availability also includes logistic and administrative delays (waiting for parts, permits, technicians), so it is lower.

MTBF from data = total operating time / number of failures. With few failures the estimate is uncertain; state the number of failures and the observation period.

## 2. Failure-finding interval for hidden failures

For a protective device that fails randomly and whose failure is hidden, a common approximation is:

```text
Failure-finding interval (FFI) = 2 x (1 - required availability) x MTBF of the protective device
```

Example: device MTBF 40 years, required availability 0.99: FFI = 2 x 0.01 x 40 = 0.8 years (about 9.6 months). Required availability itself comes from the tolerable probability of a multiple failure (protected function fails while the device is failed). The approximation assumes random failures, a perfect test and negligible test time; adjust if the test itself can cause failure or is imperfect.

## 3. Weibull interpretation

```text
R(t) = exp(-(t / eta)^beta)
```

| Shape beta | Pattern | Strategy implication |
|---|---|---|
| < 1 | Early-life (infant mortality) | Improve installation, commissioning, burn-in; time-based replacement makes it worse |
| About 1 | Random | Time-based replacement gives no benefit; use condition monitoring or run-to-failure |
| > 1 (often 2 to 4) | Wear-out | Time-based replacement can work if most items survive to the replacement age |

Example: beta 3, eta 10,000 h: R(5,000) = exp(-(0.5)^3) = exp(-0.125) = 0.8825, so about 88 percent survive to 5,000 h. Fit the distribution with adequate failure and suspension (still running) data, not failures alone; use `reliability-engineering` or `statistical-analysis` for fitting.

## 4. Repair-or-replace by equivalent annual cost

```text
Capital recovery factor (CRF) = i (1 + i)^n / ((1 + i)^n - 1)
Equivalent annual cost (EAC)  = capital x CRF + annual operating and maintenance cost (- salvage x sinking-fund factor if material)
```

Example, discount rate 7 percent, new asset life 15 years:
- CRF = 0.07 x 1.07^15 / (1.07^15 - 1) = 0.10979.
- New asset: 320,000 x 0.10979 + 48,000 = 35,134 + 48,000 = 83,134 per year.
- Keep old asset: 95,000 per year (maintenance, downtime losses, energy penalty).
- Replacing saves about 11,866 per year on these assumptions.

Checks before deciding:
- Is the old asset's cost rising? Compare with the EAC of keeping it one more year (marginal cost) rather than its average.
- Include downtime, safety and service risk, energy and emissions, and disposal cost.
- Test sensitivity: discount rate, life, operating cost of the new asset; find the break-even capital cost (here (95,000 - 48,000) / 0.10979, about 428,000).
- Use the organisation's approved discount rate and capital process (`financial-planning-analysis`).

## 5. Work management KPIs

| KPI | Definition | Example |
|---|---|---|
| Ready backlog (weeks) | Planned, ready work hours / weekly craft hours available | 1,260 / (6 technicians x 35 h) = 6.0 weeks |
| PM compliance | PM work orders completed within the allowed window / PM work orders due | Report also the window used |
| Planned work ratio | Planned and scheduled hours / total maintenance hours | Rising ratio usually means less firefighting |
| Schedule compliance | Scheduled jobs completed in the week / scheduled jobs | Break-ins tracked separately |
| Reactive (emergency) share | Emergency work hours / total hours | Investigate high-criticality assets driving it |
| Mean time to repair | Total repair time / number of repairs | Split into diagnose, wait, repair, test |
| Maintenance cost as share of replacement value | Annual maintenance cost / asset replacement value | Compare only within similar asset classes |

A ready backlog that keeps rising means capacity is below demand; either add capacity, remove low-value tasks or accept the risk explicitly.

## 6. Renewal planning

1. Group assets by class, age, condition and criticality.
2. Estimate remaining life from condition scores and deterioration curves, not age alone.
3. Forecast renewals by year; price at replacement cost.
4. Compare with funding; identify deferred renewals and the risk they create (criticality of deferred assets).
5. Present scenarios (fully funded, constrained, minimal) with risk and service consequences, so decision-makers accept residual risk knowingly.

## 7. Data quality minimums

- Unique asset tag and location for every maintainable item above a stated value or criticality threshold.
- Parent-child hierarchy consistent with how work is planned.
- Failure codes on every corrective work order.
- Operating hours or cycles recorded for usage-based tasks.
- Condition scores with date, assessor and method.
