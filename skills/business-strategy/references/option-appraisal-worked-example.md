# Option appraisal worked example

Use this procedure when a strategic decision has two or more viable options whose costs, benefits and risks can at least partly be expressed in money. It is sector-neutral; replace the illustrative numbers with the organization's own data and mandated parameters.

## 1. Longlist to shortlist
1. Restate the objectives as measurable outcomes and list three to six critical success factors (for example strategic fit, value for money, achievability with current capabilities, affordability, acceptable risk).
2. Generate a longlist across several dimensions so that options are genuinely different: scope (what and how much), solution (build, buy, partner, acquire), delivery (in-house, outsourced, phased), timing (now, staged, deferred) and funding.
3. Screen each longlisted option against every objective and success factor with a simple pass / partial / fail grid. Record the reason for each fail.
4. Discard options that fail an objective. Keep business as usual in the shortlist regardless of its score because it is the benchmark; add a do-minimum option when business as usual is not realistically sustainable.
5. Name a preferred way forward provisionally, but do not let it bias the detailed appraisal.

Screening grid template:

| Option | Objective 1 | Objective 2 | Fit | Achievability | Affordability | Risk within appetite | Carry forward? | Reason |
|---|---|---|---|---|---|---|---|---|
| Business as usual | partial | fail | pass | pass | pass | pass | yes (benchmark) | baseline |
| A expand home segment | pass | pass | pass | pass | pass | pass | yes | |
| B enter adjacent segment | pass | pass | pass | partial | pass | partial | yes | capability gap |
| C acquire competitor | pass | pass | partial | fail | fail | fail | no | exceeds funding limit |

## 2. Build incremental cash flows
- Model each option as the difference from business as usual. Business as usual itself must be projected realistically (a declining product is not flat).
- Use real (inflation-removed) values with a real discount rate, or nominal values with a nominal rate; never mix.
- Include capital and operating costs, working capital, transition and change costs, decommissioning, and cannibalisation of existing revenue.
- Exclude sunk costs and financing flows when the discount rate already reflects the cost of capital.
- Use the organization's mandated hurdle or discount rate. Public bodies typically use a government-set social discount rate; private firms commonly use a weighted average cost of capital plus a project risk premium. Freshness: check the currently mandated rate with the finance owner; last reviewed 2026-12.
- Adjust for optimism bias before discounting: raise cost and duration estimates and reduce benefits using the organization's reference-class data from comparable past initiatives. If none exist, state the uplift used and why.

## 3. Worked numbers
Illustrative five-year appraisal at an 8 percent real rate (currency units in millions):

| Year | 0 | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|---|
| A expand home segment | -10.0 | 2.5 | 3.0 | 3.5 | 3.5 | 3.5 |
| B enter adjacent segment | -14.0 | 1.0 | 3.0 | 5.0 | 6.0 | 6.0 |

NPV = sum over t of CF_t / (1 + r)^t

Results produced by the script below:

| Test | A | B |
|---|---|---|
| Base NPV | 2.62 | 1.96 |
| Investment +20 percent | 0.62 | -0.84 |
| Inflows -20 percent | 0.10 | -1.23 |
| Inflows +20 percent | 5.14 | 5.15 |
| Discount rate 6 percent | 3.35 | 3.05 |
| Discount rate 10 percent | 1.95 | 0.97 |

Switching values:
- B matches A only if B's inflows are 4.1 percent above plan. This is well inside normal forecast error for a new segment, so the ranking between A and B is fragile.
- A's NPV reaches zero if its inflows fall to 79.2 percent of plan; a 21 percent shortfall is the margin of safety.

Scenario test (inflow multipliers per scenario):

| Scenario | A multiplier | B multiplier | NPV A | NPV B |
|---|---|---|---|---|
| Steady market | 1.00 | 1.00 | 2.62 | 1.96 |
| Slow adjacency adoption | 1.00 | 0.70 | 2.62 | -2.83 |
| Fast adjacency adoption | 0.95 | 1.35 | 1.99 | 7.55 |

Interpretation:
- A is positive in every scenario: it is the robust option.
- B has the widest range: it loses money in the slow scenario and wins strongly in the fast one. That pattern signals option value: a staged entry (small pilot first, expansion contingent on a demand signpost) can capture much of B's upside while limiting the downside. Appraise the staged variant as an additional shortlisted option rather than choosing between all-or-nothing extremes.
- Record non-monetised effects (strategic learning, brand, regulatory exposure, workforce impact) next to the numbers; do not convert them to money with invented values.

## 4. Verification script
Run with any Python 3 interpreter; it uses only the standard library. Output must match the tables above.

```python
def npv(rate, flows):
    return sum(cf / (1 + rate) ** t for t, cf in enumerate(flows))

def scale(flows, invest=1.0, inflow=1.0):
    return [flows[0] * invest] + [cf * inflow for cf in flows[1:]]

options = {
    "A": [-10.0, 2.5, 3.0, 3.5, 3.5, 3.5],
    "B": [-14.0, 1.0, 3.0, 5.0, 6.0, 6.0],
}
rate = 0.08
for name, flows in options.items():
    print(name, "base NPV", round(npv(rate, flows), 2))
    for label, kw in [("invest +20%", {"invest": 1.2}), ("inflows -20%", {"inflow": 0.8}),
                      ("inflows +20%", {"inflow": 1.2})]:
        print("  ", label, round(npv(rate, scale(flows, **kw)), 2))
    for r in (0.06, 0.10):
        print("   rate", r, round(npv(r, flows), 2))

target = npv(rate, options["A"])
pv_in_b = npv(rate, [0.0] + options["B"][1:])
print("B inflow multiplier to match A:", round((target - options["B"][0]) / pv_in_b, 3))
pv_in_a = npv(rate, [0.0] + options["A"][1:])
print("A inflow multiplier for NPV=0:", round(-options["A"][0] / pv_in_a, 3))

scenarios = {"steady": (1.0, 1.0), "slow adjacency": (1.0, 0.7), "fast adjacency": (0.95, 1.35)}
for s, (ma, mb) in scenarios.items():
    a = npv(rate, scale(options["A"], inflow=ma))
    b = npv(rate, scale(options["B"], inflow=mb))
    print(s, "A", round(a, 2), "B", round(b, 2))
```

## 5. Common appraisal errors
| Error | Effect | Correction |
|---|---|---|
| Comparing options against "do nothing" valued at zero | Every option looks attractive | Model business as usual explicitly |
| Mixing nominal cash flows with a real rate | Overstates NPV | Use one basis consistently |
| Counting sunk costs | Biases toward continuing | Only future incremental flows count |
| Terminal value dominating NPV without disclosure | Hidden fragility | Show NPV with and without terminal value |
| Ignoring cannibalisation | Double-counted revenue | Net out lost existing sales |
| Ranking only by NPV when capital is rationed | Wrong portfolio | Use NPV per unit of constrained resource (see `portfolio-management`) |
| Precision theatre (many decimals) | False confidence | Round, report ranges, show switching values |

## 6. Decision record template
- Decision and owner; date; horizon.
- Objectives and critical success factors.
- Longlist and screening reasons.
- Shortlist appraisal table: NPV, key sensitivities, switching values, scenario results, non-monetised effects, risks and treatments.
- Recommendation and why it beats the next best option.
- Assumptions that must hold, the evidence plan for the weakest assumption, signposts and review date.
- Dissenting views and how they were resolved.
- Approvals obtained and outstanding.
