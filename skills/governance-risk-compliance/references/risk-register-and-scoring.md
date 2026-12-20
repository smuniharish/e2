# Risk register and scoring

Practical method for setting risk criteria, writing and rating risks, linking them to appetite and indicators, and avoiding the common distortions of risk matrices. Adapt every scale and threshold to the organization's approved criteria; the values below are illustrative.

## 1. Set criteria before anyone scores

Agree and approve, in this order:
1. **Objectives in scope** (entity, function, project or product) and the time horizon for the assessment.
2. **Consequence categories** relevant to those objectives: typically financial, legal and regulatory, customer or patient harm, health and safety, operational disruption, data and privacy, reputation and stakeholder trust, environmental.
3. **Anchored scales** for each category. Anchors must be observable, not adjectives.
4. **Likelihood scale** with a frequency anchor and a probability anchor for the horizon, so rare-event and recurring-event risks can both be placed.
5. **Evaluation rules**: band thresholds, override rules, who must be informed at each band, maximum time to decide treatment.
6. **Acceptance authority matrix**: which role may accept which residual band and for how long.

### Example consequence scale (adapt the money figures to entity size)
| Level | Financial | Legal/regulatory | Customer | Safety | Operational |
|---|---|---|---|---|---|
| 1 Minimal | < 0.1% of annual profit | Internal policy breach, no external duty | Single complaint, resolved | No injury | Disruption < 1 hour, no customer impact |
| 2 Minor | 0.1-0.5% | Minor reportable matter, no sanction expected | Small group affected, remediated | First-aid injury | < 1 day for a non-critical service |
| 3 Moderate | 0.5-2% | Regulator enquiry, possible warning | Hundreds affected or service credits | Medical treatment | Critical service degraded within tolerance |
| 4 Major | 2-10% | Formal investigation, material fine possible | Thousands affected, compensation | Serious injury | Impact tolerance at risk of breach |
| 5 Severe | > 10% | Licence or authorisation at risk, criminal exposure | Widespread harm, loss of trust | Fatality or permanent disability | Impact tolerance breached |

Rate consequence by the **worst credible** outcome across categories, and record which category drove it.

### Example likelihood scale (12-month horizon)
| Level | Descriptor | Frequency anchor | Probability anchor |
|---|---|---|---|
| 1 | Rare | Not expected in 10+ years | < 5% |
| 2 | Unlikely | Once in 5-10 years | 5-20% |
| 3 | Possible | Once in 2-5 years | 20-50% |
| 4 | Likely | About once a year | 50-80% |
| 5 | Almost certain | Several times a year | > 80% |

Use internal loss and incident data, near misses, external events in peer organizations and control-test results to justify the level; record confidence (high, medium, low) beside each rating.

## 2. Register fields

| Field | Rule |
|---|---|
| Risk ID and title | Stable ID; title is a short noun phrase |
| Objective affected | Link to a real objective or obligation |
| Cause / event / consequence | One statement each; avoid "failure to" phrasing that restates a control |
| Category and taxonomy level | Two levels are usually enough (e.g. Operational > Payments fraud) |
| Owner | One accountable person with authority over treatment |
| Inherent likelihood, consequence, score, band | Using approved criteria, assuming no controls |
| Key controls | IDs from the control matrix; mark untested ones |
| Residual likelihood, consequence, score, band | After current, evidenced controls only |
| Appetite and tolerance | The relevant statement and whether residual is within it |
| Velocity | Time from trigger to full impact (hours, days, months) |
| Interdependencies | Other risks that amplify or share causes |
| Treatment decision | Avoid, reduce, share, accept, pursue; with rationale |
| Actions | Description, owner, due date, cost, expected effect on rating |
| Target rating | Expected residual after actions |
| KRIs | Metric, source, thresholds (green, amber, red) |
| Acceptance | Approver role, date, conditions, expiry |
| Confidence and evidence | Data used, assumptions, date of last review |

## 3. Worked example

Context: a mid-sized online retailer pays about 900 suppliers monthly. Supplier bank details are changed by the accounts-payable team on request by email.

- Statement: Because supplier bank detail changes are accepted by email without independent verification (cause), a fraudster impersonating a supplier may redirect a payment (event), causing direct loss, supplier dispute and possible reporting duties (consequence).
- Inherent: likelihood 4 (two attempted impersonations last year in the sector peer group and one internal near miss); consequence 4 (single payment runs up to 3% of annual profit). Score 16, band High.
- Controls: C-031 call-back to a number held on file, not in the request; C-032 second-person approval of master-data changes; C-033 report of changed bank details reviewed before each payment run.
- Control testing: C-031 tested on 25 changes, 2 without call-back evidence, so treated as partially effective.
- Residual: likelihood 3 (because C-031 had exceptions), consequence 4. Score 12, band Medium, which is above the approved tolerance of Low for fraud loss.
- Treatment: reduce. Move bank detail changes into a supplier portal with verified identity and automatic hold; retrain; KRI "changes paid within 5 days without call-back evidence" with red threshold at 1.
- Target: likelihood 2, consequence 4, score 8, still Medium because consequence is unchanged; add payment-value limit for first payment after change to reduce consequence to 3 (score 6, Low).

## 4. Appetite and tolerance statements

A usable appetite statement has four parts: the risk category, the stance, the measurable tolerance and the escalation route.

Example: "We have a low appetite for loss from payment fraud. Tolerance: confirmed fraud loss under 0.05% of annual payment value and zero individual losses above a fixed limit. Any breach is reported to the risk committee at its next meeting and to the chief financial officer within two business days."

Contrast with an unusable statement: "We have zero tolerance for fraud" (unmeasurable and usually untrue; it discourages reporting).

Map tolerances to KRIs so that monitoring tells you when risk is approaching the boundary, not after it is crossed.

## 5. Key risk indicator design

| Property | Test |
|---|---|
| Linked | Moves when the risk's cause or control changes |
| Leading where possible | Signals before loss (e.g. backlog of unverified changes), not only after (loss amount) |
| Measurable and automated | Comes from a system of record with a stable definition |
| Thresholded | Amber and red set from tolerance and historical variation |
| Owned | Named owner investigates when thresholds are breached |

## 6. Matrix pitfalls and mitigations

- **Ordinal multiplication**: 1-5 scales are rankings, not ratios. A score of 8 is not "twice" a score of 4. Use bands for decisions, not arithmetic comparisons between risks.
- **Range compression**: very different risks can share a cell. Keep the underlying rationale and, for top risks, estimate ranges (for example annual loss between a low and high bound) to compare treatments.
- **Tail blindness**: rare catastrophic events band low. Apply an override: any consequence rated 5 is at least Medium and must have a scenario analysis and continuity linkage.
- **Anchoring and optimism**: owners rate their own risks low. Calibrate in workshops, compare with incidents and audit findings, and have the second line challenge outliers.
- **Control credit without evidence**: residual ratings must only reflect tested or otherwise evidenced controls.
- **Aggregation**: twenty Medium risks sharing a cause may be one High systemic risk. Group by common cause and review interdependencies.

## 7. Simple quantitative estimate for a top risk

For a decision between treatments, estimate annual loss as frequency multiplied by loss per event, using ranges. Python 3 standard library (verified with Python 3.14):

```python
import random, statistics

def simulate(freq_per_year: float, loss_low: float, loss_high: float, years: int = 20000, seed: int = 7) -> dict:
    rng = random.Random(seed)
    totals = []
    for _ in range(years):
        # number of events this year: Poisson via exponential inter-arrival times
        t, n = rng.expovariate(freq_per_year), 0
        while t < 1.0:
            n += 1
            t += rng.expovariate(freq_per_year)
        totals.append(sum(rng.uniform(loss_low, loss_high) for _ in range(n)))
    totals.sort()
    return {"mean": statistics.fmean(totals), "p95": totals[int(0.95 * years)]}

before = simulate(0.6, 20_000, 250_000)
after = simulate(0.15, 20_000, 120_000)
print(round(before["mean"]), round(after["mean"]))
assert after["mean"] < before["mean"] and after["p95"] < before["p95"]
```

Use the outputs only as decision support: state assumptions (frequency source, loss range, independence) and compare the reduction in expected and 95th-percentile annual loss with the treatment cost. Replace the uniform distribution with an appropriate skewed distribution when loss data justify it.

## 8. Review cadence

| Trigger | Action |
|---|---|
| KRI amber or red | Owner reviews rating and treatment within the agreed time |
| Incident, near miss or audit finding | Reassess linked risks and controls |
| New product, market, system, supplier or acquisition | Run identification for the change before go-live |
| Law, regulation or licence change | Update obligation register, then risks and controls |
| Periodic | High risks at each committee cycle; others at least annually |
