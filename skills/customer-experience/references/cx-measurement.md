# CX measurement

Definitions, limits, calculations and templates for measuring and improving customer experience. The Python examples were executed; outputs shown are from that run. Numbers are illustrative, not benchmarks.

## 1. Metric definitions and limits

| Metric | Question pattern | Calculation | Good for | Limits |
|---|---|---|---|---|
| CSAT | "How satisfied were you with [specific interaction]?" on a labelled 5-point scale | Share of top-two-box responses (or mean) | Specific touchpoints; quick operational feedback | Sensitive to timing, wording and who answers; cultural response styles differ |
| CES | "[Organisation] made it easy to [task]" agree-disagree scale | Share agreeing, or mean | Service and self-service tasks where friction drives repeat contact and churn | Measures perceived ease, not outcome; can miss unresolved issues |
| NPS | "How likely are you to recommend [organisation] to a friend or colleague?" 0-10 | % promoters (9-10) - % detractors (0-6) | Trend and segment comparisons of overall relationship | Wide sampling error; collapses an 11-point scale into three groups; not shown to be a uniquely superior growth predictor; recommending is irrelevant in some contexts |
| Task success | Observed or self-reported completion | Completed / attempted | Self-service and digital journeys | Needs reliable instrumentation |
| Repeat contact rate | - | Customers contacting again about the same issue within N days / customers who contacted | Resolution quality | Requires issue linking |
| Complaint rate | - | Complaints / active customers | Serious failures; regulatory interest in some sectors | Most dissatisfied customers do not complain; low rate is not proof of satisfaction |
| Behavioural outcomes | - | Retention, repeat purchase, expansion, cost to serve | Validating whether experience changes matter | Lagging; many confounders |

Principles:
- Choose the metric from the decision it informs, then add at least one operational and one behavioural measure.
- Keep wording and scale constant over time; changes break trend lines.
- Validate in your own data whether a survey score predicts retention or spend before using it as a target.

## 2. Confidence intervals

NPS is a difference of two proportions from the same sample. With promoter share `p`, detractor share `d` and `n` responses, the variance of the score (as a fraction) is `(p + d - (p - d)^2) / n`.

```python
from math import sqrt

def nps_ci(promoters, passives, detractors, z=1.96):
    n = promoters + passives + detractors
    p, d = promoters / n, detractors / n
    score = p - d
    se = sqrt((p + d - score ** 2) / n)
    return round(100 * score, 1), round(100 * z * se, 1)

def proportion_ci(successes, n, z=1.96):
    p = successes / n
    return round(100 * p, 1), round(100 * z * sqrt(p * (1 - p) / n), 1)

print(nps_ci(220, 180, 100))  # (24.0, 6.7)
print(nps_ci(22, 18, 10))     # (24.0, 21.2)
print(proportion_ci(160, 200))  # CSAT top-two-box: (80.0, 5.5)
```

Reading the results:
- The same NPS of 24 from 500 responses has a margin of about plus or minus 6.7 points; from 50 responses about plus or minus 21 points. A change from 24 to 30 on samples of this size may be noise.
- A CSAT of 80% from 200 responses has a margin of about plus or minus 5.5 points.
- Normal approximations are poor for very small samples or proportions near 0 or 1; use exact or bootstrap intervals there, or suppress the result.
- To compare two periods, test the difference (or bootstrap it) rather than eyeballing overlapping intervals.
- Set a minimum response count per reported segment (derive it from the margin you can tolerate) and suppress smaller cuts.

## 3. Sampling and bias controls

| Risk | Control |
|---|---|
| Non-response bias | Track response rate by segment; compare respondents with non-respondents on behavioural data; reminders; short surveys |
| Selection bias | Random or systematic sampling from the full eligible population, not opt-in links alone |
| Timing bias | Fixed delay after the event; avoid surveying during an unresolved issue unless that is the purpose |
| Survivorship | Include churned and lost customers in research; otherwise only stayers are heard |
| Survey fatigue | Contact frequency caps per customer; quiet periods after surveys |
| Score begging and gaming | No coaching customers to give scores; no individual pay tied to scores; audit verbatims for prompts |
| Channel exclusion | Accessible survey formats; multiple channels and languages |
| Mode effects | Do not mix phone and online results without checking for differences |

Survey design checklist: one purpose; few questions; neutral wording; one concept per question; labelled scale points; consistent scale direction; an optional open question; pilot with real customers; privacy notice and consent for follow-up contact.

## 4. Journey map template

| Stage | Customer goal | Actions | Channels | Thoughts and feelings (evidence) | Pain points (evidence) | Moments that matter | Metrics | Owner |
|---|---|---|---|---|---|---|---|---|
| Discover | Understand options | Searches, asks peers | Web, social | "Not sure which plan fits" (12 of 20 interviews) | Plan comparison unclear | Plan choice | Plan-page exit rate | Product marketing |
| Sign up | Start quickly | Completes form, verifies identity | Web, app | Frustration at re-entering data (usability test) | Verification fails on some devices | Verification step | Task success; drop-off | Digital product |
| First use | Get value | Sets up, contacts support | App, chat | Anxiety about data import (support tickets) | Import errors | First successful import | Repeat contact rate | Onboarding |
| Resolve problem | Fix an issue | Contacts support | Chat, phone | Relief when solved first time | Transfers between teams | Resolution | Repeat contact; CES | Support |

Rules: every pain point and emotion cites evidence (count, source); assumptions are marked "hypothesis"; include steps outside the organisation's channels when they matter to the goal.

## 5. Service blueprint template

For one priority journey, lay out columns by step and rows by layer:

| Layer | Step 1: Request help | Step 2: Diagnose | Step 3: Fix |
|---|---|---|---|
| Physical or digital evidence | Help page, chat window | Status message | Confirmation email |
| Customer actions | Opens chat, describes issue | Uploads logs | Confirms fix |
| *Line of interaction* | | | |
| Front-stage actions (visible) | Agent greets, asks questions | Agent explains next steps | Agent confirms resolution |
| *Line of visibility* | | | |
| Backstage actions (invisible) | Agent searches knowledge base | Escalates to specialist team | Specialist applies fix |
| *Line of internal interaction* | | | |
| Support processes and systems | CRM, knowledge base | Ticket routing, log analysis tool | Deployment process |
| Fail points and waits | Knowledge article outdated | Escalation queue wait | Fix not communicated back |

Annotate fail points (where things break), wait points (where customers wait) and owners. Most persistent pain points trace to backstage or support layers that customers never see.

## 6. Prioritisation scoring

Score each candidate issue from 1 to 5 on each factor; weight by agreed priorities.

| Factor | Question |
|---|---|
| Customer impact | How much does it block the customer's goal or cause harm? |
| Reach | How many customers or what share of the journey hits it? |
| Business impact | Effect on retention, revenue or cost to serve, estimated from linked data |
| Risk | Safety, legal, regulatory, vulnerable-customer or reputational exposure |
| Effort (inverse) | How easy is the fix? (5 = easy) |
| Confidence | How strong is the evidence? |

Issues with safety, legal or vulnerable-customer risk go to the top regardless of score.

## 7. Closed-loop rules

Inner loop:
- Detractors, low CSAT and complaints routed to the responsible team, with follow-up within an agreed time and only if the customer agreed to be contacted.
- Follow-up aims to resolve and learn, not to change the score.
- Outcome recorded (resolved, explained, could not reach, escalated).

Outer loop:
- Weekly or monthly theme review across functions; each systemic theme gets an owner, root-cause analysis, action and target measure.
- Verify the fix with the targeted operational measure and the relevant feedback metric after enough time and responses.
- Tell customers and front-line staff what changed because of feedback.
