# Evaluation levels

Evaluate to make a decision (continue, change, scale, stop), not to fill a report. Choose levels and designs proportionate to the programme's cost and risk.

## 1. Four-level model with measures
| Level | Question | Good measures | Weak measures |
|---|---|---|---|
| 1 Reaction | Did participants find it relevant and useful, and do they intend to apply it? | Utility items ("I can apply this to my work this month"), confidence, intent to apply, barriers expected | Enjoyment, trainer likeability only |
| 2 Learning | Did knowledge and skill increase? | Pre/post scenario tests, skill demonstrations scored against rubrics, retention test weeks later | Self-reported learning only |
| 3 Behaviour (transfer) | Are people doing things differently on the job? | Observation checklists, system usage data, work-sample audits, manager and peer reports at 30-90 days | Completion counts |
| 4 Results | Did business outcomes change? | Error rates, quality, safety incidents, sales conversion, cycle time, compared with a baseline and a comparison group | Before-after with no control for trends |

Research synthesising many training studies found that the levels are only modestly correlated: positive reactions do not guarantee learning, and immediate learning does not guarantee transfer. Reactions about usefulness relate more strongly to learning and transfer than reactions about enjoyment. Measure the level you need to decide on, rather than inferring it from a lower level.

Some practitioners add a return-on-investment calculation; do so only when results are credibly attributed and costs are complete.

## 2. Evaluation designs (weakest to strongest)
| Design | Description | Main threat |
|---|---|---|
| Post-only | Measure after training | No baseline; cannot show change |
| Pre-post, one group | Measure before and after | Trends, seasonality, other changes coincide |
| Pre-post with interrupted time series | Many measurements before and after | Coinciding changes at the same time |
| Pre-post with comparison group (difference-in-differences) | Change in trained group minus change in similar untrained group | Groups differ in ways that change over time |
| Randomised or staggered rollout | Random or arbitrary order of who gets trained first | Practical constraints; contamination between groups |

Staggered rollout is often the most practical strong design: training capacity is limited anyway, so the later cohorts act as the comparison group for earlier ones.

## 3. Worked difference-in-differences example
A refund-accuracy module was rolled out to site A; site B is trained next quarter.

| Group | Error rate before | Error rate after | Change |
|---|---|---|---|
| Site A (trained) | 6.0% | 3.5% | -2.5 points |
| Site B (not yet trained) | 6.2% | 5.6% | -0.6 points |

Estimated training effect = (-2.5) - (-0.6) = -1.9 percentage points. A naive before-after on site A alone would claim -2.5 points, overstating the effect because errors fell at both sites (for example a policy page fix). Assumption: without training, both sites would have followed parallel trends; check by comparing several pre-period months. Report uncertainty (confidence interval from a regression or bootstrap with a statistician) and sample sizes.

## 4. Designing measures
- **Reaction survey**: 3-6 items; include usefulness, intent to apply and expected barriers; open item "What will you do differently?"
- **Learning assessment**: aligned to objectives; scenario-based for judgement; scored with rubrics; set the pass standard before the pilot.
- **Behaviour**: define the observable behaviour in the objective; collect at 30 and 90 days; prefer existing system data (for example, checklist completion logged in the workflow).
- **Results**: choose measures the programme can plausibly affect within the time window; agree data source and owner before launch.

## 5. Transfer diagnostics
When behaviour does not change, check:
- Did managers know what to reinforce?
- Was there opportunity to use the skill soon after training?
- Did tools, procedures or incentives contradict the training?
- Was the learning level achieved (did people actually learn)?
- Was the skill relevant to the real work?

## 6. Reporting template
1. Programme, audience, dates, cost.
2. Objectives and evaluation plan (set before launch).
3. Results by level with sample sizes and response rates.
4. Design and limitations (attribution, missing data, short time window).
5. Interpretation: what worked, what did not, why.
6. Decision and next actions.

## 7. Cost and value
- Costs: design, delivery, platform, participant time (hours x loaded hourly cost), travel, administration, evaluation.
- Value: only from results-level evidence with attribution; express as a range and state assumptions.
- Example: 200 participants x 3 hours x 50 loaded cost per hour = 30,000 of participant time, often larger than the delivery cost; include it.

## 8. Ethics and privacy
- Tell participants how assessment data will be used; do not repurpose development assessments for disciplinary or pay decisions without notice and legal basis.
- Aggregate results for programme decisions; suppress small groups.
- Avoid evaluation designs that deny mandatory safety or compliance training to a comparison group; use staggered timing within the allowed deadline instead.
