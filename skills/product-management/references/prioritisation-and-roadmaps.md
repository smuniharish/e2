# Prioritisation and roadmaps

Worked examples and templates for the product-management workflow steps on sizing, prioritisation, roadmap shaping, metrics and lifecycle. All numbers are fictional.

## 1. RICE worked example

Inputs and units must be fixed before scoring:
- Reach: users or accounts affected per quarter (from usage data, not guesses).
- Impact: effect per user on the goal metric, on an agreed scale such as 3 massive, 2 high, 1 medium, 0.5 low, 0.25 minimal.
- Confidence: 1.0 strong evidence (experiment or consistent data), 0.8 good (multiple qualitative and some quantitative), 0.5 weak (anecdotes, single source); below 0.5 means do discovery first.
- Effort: person-months across all disciplines, estimated by the delivery team.

| Opportunity | Reach | Impact | Confidence | Effort | Score |
|---|---|---|---|---|---|
| A: fix contact-import failures | 2,000 | 2 | 0.8 | 4 | 800 |
| B: guided first project | 500 | 3 | 0.5 | 1 | 750 |
| C: bulk export | 8,000 | 0.5 | 1.0 | 6 | 667 |

Reading the result:
- A and B are within about 7 percent of each other; with guessed impact scores treat them as a tie and break it with strategy, dependencies or learning value. B has weak confidence and low effort, so a time-boxed experiment can raise its confidence cheaply.
- C has the largest reach but low impact per user; check whether it is a must-be gap (customers churn without it) - if so, it becomes a constraint, not a scored item.
- Sensitivity check: if A's effort grows from 4 to 6 person-months its score drops to 533 and it falls behind both B and C. Record which inputs flip the ranking.

```python
def rice(reach, impact, confidence, effort):
    return reach * impact * confidence / effort

items = {"A": (2000, 2, 0.8, 4), "B": (500, 3, 0.5, 1), "C": (8000, 0.5, 1.0, 6)}
for name, args in items.items():
    print(name, round(rice(*args), 1))      # A 800.0, B 750.0, C 666.7
print(round(rice(2000, 2, 0.8, 6), 1))      # 533.3
```

## 2. Cost of delay and weighted shortest job first

Score each component on a shared relative scale (for example a modified Fibonacci 1, 2, 3, 5, 8, 13, 20) by comparing items against each other, not in isolation.

| Item | Business value | Time criticality | Risk reduction / opportunity enablement | Cost of delay | Job size | WSJF |
|---|---|---|---|---|---|---|
| X: partner integration before partner launch event | 8 | 13 | 5 | 26 | 5 | 5.2 |
| Y: new reporting module | 13 | 3 | 3 | 19 | 8 | 2.4 |
| Z: replace deprecated payment library | 3 | 5 | 13 | 21 | 3 | 7.0 |

Order: Z, X, Y. The small risk-reducing item goes first because delay is expensive and it is quick; the large item with high value but low urgency waits. If Y could be split so a valuable slice has job size 3, rescore the slice.

When to prefer it over RICE: when value decays with time (events, contracts, deprecations, seasonal demand) or when risk reduction matters as much as new value.

## 3. Kano classification

Ask each respondent a paired question for each feature:
- Functional: "If the product has X, how do you feel?"
- Dysfunctional: "If the product does not have X, how do you feel?"
- Answers: I like it; I expect it; I am neutral; I can live with it; I dislike it.

Evaluation table (row = functional answer, column = dysfunctional answer):

| Functional \ Dysfunctional | Like | Expect | Neutral | Live with | Dislike |
|---|---|---|---|---|---|
| Like | Q | A | A | A | O |
| Expect | R | I | I | I | M |
| Neutral | R | I | I | I | M |
| Live with | R | I | I | I | M |
| Dislike | R | R | R | R | Q |

A attractive, O one-dimensional (performance), M must-be, I indifferent, R reverse (the respondent prefers absence), Q questionable (contradictory answers; check the item wording).

Worked example: 100 valid responses for "calendar sync": A = 42, O = 30, M = 18, I = 10.
- Better (satisfaction if present) = (42 + 30) / 100 = 0.72.
- Worse (dissatisfaction if absent) = -(30 + 18) / 100 = -0.48.
- Modal category is attractive, but a strong performance component and a meaningful must-be share suggest it is moving toward expected. Segment the responses: must-be answers may concentrate in one segment.

Practical rules: use the respondents' language for feature names; test 10-20 features per survey at most; exclude Q answers; report category distributions, not only the mode; rerun periodically because attractive features decay into must-be ones.

## 4. Opportunity scoring

For outcome statements gathered in discovery ("minimise the time it takes to confirm an appointment"), ask a representative sample to rate importance and current satisfaction on 1-10 scales (or convert to the share rating 4-5 on a 5-point scale, times 10).

Opportunity = importance + max(importance - satisfaction, 0)

| Outcome | Importance | Satisfaction | Opportunity |
|---|---|---|---|
| Confirm appointment quickly | 8.5 | 3.0 | 14.0 |
| Reduce no-shows | 8.0 | 6.5 | 9.5 |
| Customise reminder wording | 6.0 | 7.0 | 6.0 |

High importance with low satisfaction marks an underserved outcome; low importance with high satisfaction can signal over-serving and room for a simpler, cheaper offer. Treat cut-offs as relative within the study, not universal thresholds.

## 5. Metric tree template

```
Outcome: weekly active teams (definition: teams with >= 3 members completing >= 1 core task in a 7-day window)
|- New activated teams   = sign-ups x activation rate (core task within 7 days)
|- Retained teams        = previous active x weekly retention
|- Resurrected teams     = previously inactive teams returning
Guardrails: p95 page load time, error rate, support contacts per 100 active teams,
            accessibility defects open, complaint rate, opt-out rate
```

For each node record: owner, event definitions, filters, denominator, data source, baseline, target and review cadence. Change a definition only with a dated note and back-calculated history where possible.

## 6. Roadmap formats

| Format | Use when | Risk |
|---|---|---|
| Now / next / later with outcome goals | Default for internal and customer-facing views | Stakeholders want dates; give confidence levels instead |
| Outcome-based quarterly goals | Teams own metrics; strategy is stable | Can hide large dependencies |
| Timeline with dates | Contractual, regulatory or coordinated launches | Becomes a promise; keep only funded, estimated items |
| Theme or portfolio view | Leadership allocation across bets | Too abstract for delivery teams |

Each item shows: problem or opportunity, target segment, outcome metric, confidence (high, medium, low), and whether it is a committed constraint or a bet.

## 7. Release stage exit criteria (example)

| Stage | Audience | Exit criteria |
|---|---|---|
| Internal | Staff accounts | Core tasks completed; no open severity-1 defects; instrumentation verified |
| Limited pilot | Small set of consenting customers | Task success and guardrails at or better than target; support playbook tested |
| Gradual rollout | Increasing share of traffic | Error rate and performance within budget at each step; rollback tested |
| General availability | All eligible users | Documentation, training, pricing and communications ready; owner on call |

## 8. Deprecation checklist

1. Evidence: adoption, revenue linked, support and maintenance cost, security exposure.
2. Affected customers and contracts identified with account owners.
3. Replacement or migration path tested; data export available.
4. Notice period agreed with legal and customer-facing teams; contractual notice honoured.
5. Communication plan: in-product notice, documentation, direct contact for heavy users.
6. Staged switch-off with monitoring and a reversal window.
7. Code, data and infrastructure removed after the reversal window; retention rules applied.

## 9. Backlog audit

Aging backlogs accumulate items that are already done, overtaken or duplicated. Audit them periodically (for example, items untouched for two or more planning cycles) against evidence of delivered work.

| Disposition | Meaning | Evidence required |
|---|---|---|
| Done | The outcome exists in the product | link to the release note, merged change, shipped feature or closed work item, plus a check that it meets the item's intent |
| Superseded | A different decision or item replaced it, or the goal changed | link to the replacing item, decision record or changed goal |
| Duplicate | Another open item covers the same need | link to the surviving item; merge useful detail into it |
| Still needed | The need remains and nothing delivers it | current evidence of the need (customer requests, metrics, commitments) and its fit with the product goal |
| Uncertain | Evidence is missing or conflicting | what was checked and what is missing; route to the item's owner or requester |

- Each disposition cites its evidence; an item without evidence is `Uncertain`, never `Done` by assumption.
- The audit is advisory. **Should:** no item is closed, merged or deleted without a decision by the product owner (or delegated backlog owner); record who decided and when.
- Notify requesters when their item is closed as superseded or duplicate, with the link.
- Re-order the surviving items afterwards; an audit that only shrinks the list without re-ordering has not refined it.
