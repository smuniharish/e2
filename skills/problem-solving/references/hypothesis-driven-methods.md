# Hypothesis-driven methods

Templates and procedures for turning a vague problem into a tested explanation and a verified fix. Use them selectively: a small problem may need only a problem statement and two hypotheses; a cross-team problem may need all of them.

## 1. Problem statement template

| Field | Guidance | Example |
| --- | --- | --- |
| Object | what is affected | nightly billing export |
| Defect or gap | what is wrong or missing, observable | finishes after 07:00 on 9 of the last 20 runs |
| Expected | the standard or target | finishes by 05:00 |
| Extent | how much, how often, trend | median 06:40, worst 08:15, worsening since September |
| Impact | who is hurt and how | finance close delayed; two late invoices last month |
| Success criterion | measurable end state | finishes by 05:00 on 19 of 20 runs for a month |

Check: does the statement contain a cause ("because the database is slow") or a solution ("we need more workers")? Move those to the hypothesis log.

## 2. Is / is-not grid

| Dimension | Is (where the problem occurs) | Is not (comparable cases where it does not) | Distinction | Change near onset |
| --- | --- | --- | --- | --- |
| What | billing export job | usage export job on same scheduler | billing reads invoice lines table | invoice lines table grew after new product launch |
| Where | production | staging (same code) | staging has 2% of data | - |
| When | since early September, worse on month-end | before September | volume | launch on 1 September |
| Extent | runtime grows with invoice count | - | super-linear growth | - |

A good hypothesis explains every "is" and every "is not". If a candidate cause would also hit the "is not" cases, it is weak.

## 3. Issue trees

Two kinds:
- **Diagnostic (why) tree:** root is the problem; branches are possible causes, split by a clear logic (for example time = queue wait + compute + I/O; or revenue = customers x orders per customer x value per order).
- **Solution (how) tree:** root is the goal; branches are ways to achieve it, each sized with data.

Rules:
- Branches at the same level should not overlap and should together cover the parent (mutually exclusive, collectively exhaustive). Use arithmetic decompositions where possible because they are exhaustive by construction.
- Stop splitting when a leaf can be tested or sized directly.
- Attach data to each leaf; prune leaves that data shows are small.

Example (diagnostic, arithmetic split): export runtime = time waiting for the scheduler + time reading data + time transforming + time writing. Measurements: wait 2 min, read 95 min, transform 12 min, write 6 min -> focus on reading.

## 4. Hypothesis log

| Field | Content |
| --- | --- |
| Id and statement | H3: the read query does a full scan because the new product type bypasses the date index |
| Mechanism | how the cause produces the symptom |
| Evidence for / against | observations with source and time |
| Prediction | what we would see if true and if false |
| Test | cheapest discriminating test; read-only first |
| Cost and risk of test | time, access, production risk |
| Status | open, supported, rejected, parked |
| Result | what was observed, by whom, when |

Ordering tests: estimate for each candidate test how much it would shift belief between the leading hypotheses, then divide by its cost. Run the best ratio first. Read-only observations (logs, metrics, query plans, configuration diffs) usually beat experiments; experiments beat production changes.

Hypothetico-deductive loop:
1. Observe and record facts.
2. Propose hypotheses that explain all facts.
3. Deduce predictions that differ between hypotheses.
4. Test the predictions.
5. Reject contradicted hypotheses; refine survivors; add new ones if none survive.
6. Stop when one hypothesis explains all facts, has predicted a new observation correctly, and its fix is verified.

## 5. Bisection

When a known-good state and a known-bad state exist (versions, commits, configuration sets, input files, dates), test the midpoint and recurse into the half containing the transition. n candidates need about log2(n) tests.

Preconditions:
- A reliable, automatable test that says good or bad. Flaky tests need repeats per step and a rule for "inconclusive" (skip that candidate).
- Monotonicity: once bad, stays bad. If not, bisection finds a transition, not necessarily the first one.

```python
from typing import Callable, Sequence


def first_bad(candidates: Sequence[str], is_bad: Callable[[str], bool]) -> tuple[str, int]:
    """Return the first bad candidate and the number of tests, given candidates[0] good and candidates[-1] bad."""
    lo, hi = 0, len(candidates) - 1  # invariant: candidates[lo] good, candidates[hi] bad
    tests = 0
    while hi - lo > 1:
        mid = (lo + hi) // 2
        tests += 1
        if is_bad(candidates[mid]):
            hi = mid
        else:
            lo = mid
    return candidates[hi], tests


versions = [f"v1.{i}" for i in range(200)]
broken_from = 137
culprit, tests = first_bad(versions, lambda v: int(v.split(".")[1]) >= broken_from)
assert culprit == "v1.137"
assert tests <= 8  # ceil(log2(199)) == 8
print(culprit, "found in", tests, "tests")
```

The same procedure works for configuration: split the differing settings into halves, apply one half to the good environment, observe, and recurse. Version control systems offer built-in bisection commands that automate this over commits.

## 6. Cause-and-effect categories

For a cause-and-effect (fishbone) diagram, brainstorm causes under categories, then turn the most plausible into hypotheses. Software-oriented categories:
- Code and configuration (recent changes, feature flags, defaults)
- Data (volume, shape, quality, new values)
- Infrastructure and dependencies (capacity, network, third-party services, versions)
- Process (deployment, review, scheduling, handoffs)
- People and knowledge (training, on-call coverage, documentation)
- Measurement (is the metric itself wrong, sampled or delayed?)
- Environment (time of day, region, season, external events)

The diagram is for generating candidates; it proves nothing until candidates are tested.

## 7. Five whys: use with care

Asking "why" repeatedly can move from symptom to deeper causes, but:
- Each answer must be supported by evidence, not plausibility.
- Real problems branch; follow each branch rather than forcing one chain.
- Stopping at "human error" is a sign the chain stopped too early; ask what made the error likely and undetected.
- Different people produce different chains for the same problem; compare and test.

## 8. Improvement cycle for recurring problems

| Phase | Key questions | Typical outputs |
| --- | --- | --- |
| Define | What is the problem, for whom, and what is the target? | charter, problem statement, scope, success criterion |
| Measure | How big is it now, and can we trust the measurement? | baseline, data collection plan, measurement-system check |
| Analyse | Which causes explain most of the variation? | is/is-not, cause map, tested hypotheses, Pareto of causes |
| Improve | Which change moves the metric, and does it hold in a pilot? | solution options, pilot results, rollout plan |
| Control | How do we keep the gain and notice regression? | monitoring, alert thresholds, updated procedures, owner |

## 9. Closing the loop

- Compare the outcome with the success criterion over a period long enough to cover normal variation.
- Check for side effects on neighbouring metrics.
- Record the final explanation, the evidence, the rejected hypotheses and what would have found it faster.
- Add a test, alert or check that would detect recurrence.

## 10. Staying on the real goal
- **Goal-substitution guard**: write the original goal at the top of the working log. If you switch to an easier proxy (a narrower scope, a passing test instead of working behaviour, a workaround instead of a fix), say so explicitly in the report, with the reason and what remains of the original goal. Never present the proxy result as the original outcome.
- **Progress standard**: classify each step's result as outcome progress (the goal metric moved), causal progress (a hypothesis was confirmed or eliminated with evidence) or directional progress (a signal suggests the direction but proves nothing). Only the first two count as progress in a status report.
- **Stop local tweaking**: after two or three attempts that change details without producing outcome or causal progress, stop tweaking. Step back to the problem statement, the is/is-not grid or the issue tree, and choose a test that can discriminate between hypotheses.
- **Feasibility tiers**: report honestly which tier the goal is in: achievable with the current approach; achievable with named extra resources, access or time; achievable only in reduced form (state the reduction); or not achievable with the evidence so far (state what would change that).
