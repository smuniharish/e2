# Funnel and lead scoring

Stage definitions, service levels, a transparent scoring model, calibration and unit-economics calculations. The Python examples were executed; outputs shown are from that run. All numbers are illustrative inputs, not benchmarks.

## 1. Lifecycle stages

| Stage | Entry criteria (example) | Owner | Exit SLA | Allowed exits |
|---|---|---|---|---|
| Subscriber | Opted in to content or newsletter | Marketing | - | Lead, unsubscribed |
| Lead | Known contact with some identifying and firmographic data | Marketing | - | MQL, disqualified, nurture |
| MQL | Score at or above threshold, or a hand-raise (demo or pricing request) from an in-ICP account | Marketing | Routed within minutes | SAL, rejected (with reason) |
| SAL | Sales accepts and commits to work it | Sales development | First meaningful contact attempt within the agreed time for priority leads | SQL/opportunity, recycled (with reason), disqualified |
| SQL / opportunity | Qualified need, authority path, timing and fit confirmed | Sales | Stage progression per sales process | Won, lost (with reason) |
| Customer | Closed-won | Account owner | - | Expansion, churned |

Rules:
- Each record has exactly one current stage and a timestamp for every stage entered; stages are never skipped silently (record the jump and why).
- Rejection and loss reasons come from a controlled list, not free text, so they can be analysed.
- Recycled leads keep their original source and creation date; they are not counted as new leads again.
- Hand-raisers bypass score thresholds but still pass a fit check.

## 2. Marketing-sales SLA template

| Commitment | Marketing | Sales |
|---|---|---|
| Volume | Delivers N MQLs per month per segment, forecast monthly | Provides capacity forecast monthly |
| Quality | Maintains agreed acceptance rate; reviews rejected reasons weekly | Records acceptance or rejection with reason for every MQL |
| Speed | Routes MQLs to the right owner immediately | Contacts priority MQLs within the agreed time |
| Feedback | Adjusts scoring and offers quarterly using disposition data | Attends monthly funnel review |
| Escalation | Joint revenue leader resolves disputes about definitions or volumes | Same |

## 3. Scoring model

Combine a capped fit score with a decaying engagement score, minus disqualifiers. Keep weights explainable so sales trusts them.

```python
def score(lead):
    fit = 0
    fit += {"target": 25, "adjacent": 10}.get(lead["industry_fit"], 0)
    fit += {"decision_maker": 20, "influencer": 10}.get(lead["role"], 0)
    fit += 15 if lead["employees_in_range"] else 0
    fit = min(fit, 60)
    eng = 0.0
    for kind, days_ago in lead["events"]:
        pts = {"pricing_view": 15, "demo_request": 40,
               "webinar_attend": 10, "content_download": 5}.get(kind, 0)
        eng += pts * 0.5 ** (days_ago / 30)  # engagement halves every 30 days
    neg = -50 if lead.get("competitor_or_student") else 0
    return round(fit + min(eng, 60) + neg)

lead = {"industry_fit": "target", "role": "influencer", "employees_in_range": True,
        "events": [("content_download", 2), ("webinar_attend", 10), ("pricing_view", 1)]}
print(score(lead))  # 77
```

Design notes:
- Fit is capped so that a perfect-fit account with no interest does not become an MQL on fit alone; engagement is capped so heavy content consumers with poor fit do not either.
- Decay prevents old activity from keeping a lead "hot". Choose the half-life from typical cycle length.
- Negative signals: competitor domains, students, job applicants, existing customers in an acquisition flow, people who objected to marketing.
- Account-level scoring: aggregate engaged contacts and roles per account; a buying group with several engaged roles is a stronger signal than one very active individual.

## 4. Calibration by score band

Before switching scoring on (and quarterly afterwards), check that conversion to opportunity rises with score on historical data the weights were not tuned on.

```python
def calibrate(rows, bands=(0, 40, 60, 80, 101)):
    out = []
    for lo, hi in zip(bands, bands[1:]):
        sel = [converted for s, converted in rows if lo <= s < hi]
        rate = round(sum(sel) / len(sel), 3) if sel else None
        out.append((f"{lo}-{hi - 1}", len(sel), rate))
    return out

# (score, converted_to_opportunity) - synthetic illustration
rows = ([(20, 0)] * 380 + [(20, 1)] * 4 + [(50, 0)] * 190 + [(50, 1)] * 10
        + [(70, 0)] * 80 + [(70, 1)] * 20 + [(90, 0)] * 30 + [(90, 1)] * 20)
for band in calibrate(rows):
    print(band)
# ('0-39', 384, 0.01)
# ('40-59', 200, 0.05)
# ('60-79', 100, 0.2)
# ('80-100', 50, 0.4)
```

Interpretation:
- Rates should increase monotonically across bands. If a lower band converts better than a higher one, a weight is wrong or a data issue exists.
- Small bands give unstable rates; report the count with every rate and use wider bands until counts are adequate.
- Pick the MQL threshold where expected opportunities per sales hour are acceptable given capacity, not where the most leads pass.
- Recheck after product launches, pricing changes, new channels or form changes, all of which shift score distributions.

## 5. Funnel back-calculation

Work backwards from the revenue target through stage conversion rates measured on a consistent cohort.

```python
from math import ceil

def funnel(target_revenue, avg_deal, win_rate, sql_to_opp, mql_to_sql):
    opps = target_revenue / avg_deal / win_rate
    sqls = opps / sql_to_opp
    mqls = sqls / mql_to_sql
    return ceil(opps), ceil(sqls), ceil(mqls)

print(funnel(1_200_000, 24_000, 0.25, 0.60, 0.30))  # (200, 334, 1112)
```

A 1.2 million revenue target at a 24,000 average deal and 25% win rate needs 200 opportunities; at 60% SQL-to-opportunity and 30% MQL-to-SQL that is about 334 SQLs and 1,112 MQLs. Then:
- Shift each requirement earlier by the median stage cycle time to know when the volume must arrive.
- Run sensitivity: a few points of change in win rate usually moves the requirement more than a change in top-of-funnel volume, so diagnose the constraint stage before buying more leads.
- Pipeline coverage = open pipeline for the period / target. The coverage needed is roughly the inverse of the win rate for that pipeline, adjusted for slippage; derive it from your own history.

## 6. CAC and payback

```python
def cac(sales_marketing_cost, new_customers):
    return sales_marketing_cost / new_customers

def payback_months(cac_value, monthly_revenue_per_customer, gross_margin):
    return cac_value / (monthly_revenue_per_customer * gross_margin)

c = cac(450_000, 50)
print(c, round(payback_months(c, 1_000, 0.75), 1))  # 9000.0 12.0
```

Rules for honest unit economics:
- Include all sales and marketing costs of acquisition (people, tools, media, agencies) for the period, consistently with finance.
- Match cost and customer periods, or lag cost by the typical cycle length when cycles are long.
- Report blended and paid-only CAC separately; paid-only CAC alone flatters the picture.
- Use gross-margin contribution, not revenue, for payback.
- Segment by customer size or channel; averages hide unprofitable segments.

## 7. Funnel diagnostics

| Symptom | Likely causes | Checks |
|---|---|---|
| High MQL volume, low acceptance | Threshold too low; engagement-heavy scoring; poor fit sources | Rejection reasons; calibration; source mix |
| Good acceptance, low SQL conversion | Weak qualification, slow follow-up, offer mismatch | Speed-to-lead; call notes; offer-to-stage fit |
| Strong pipeline, low win rate | Poor fit, pricing, competitive loss, late-stage stalls | Loss reasons; stage aging; win rate by source |
| Pipeline arrives late | Long cycles not modelled | Stage timestamps; cohort velocity |
| Numbers differ between teams | Definitions or attribution rules differ | Shared data dictionary; one reporting source |
