# Survey and sampling

Implementation detail for the market-research workflow steps on population, sample, instruments, fieldwork quality and quantitative analysis.

## 1. Questionnaire construction rules

| Problem | Weak item (illustrative) | Better item |
|---|---|---|
| Leading | "How much do you like our faster checkout?" | "How would you rate the speed of checkout? (very slow ... very fast)" |
| Double-barrelled | "Is the product affordable and easy to use?" | Two separate items, one per concept |
| Hypothetical intent | "Would you buy a tool that saves you time?" | "In the last 3 months, what did you use to do X? What did it cost?" |
| Unanswerable recall | "How many emails did you send last year?" | "Roughly how many on a typical working day?" with ranges |
| Loaded or assumptive | "Why is the current supplier unreliable?" | "How reliable has your current supplier been? Why do you say that?" |
| Unbalanced scale | Excellent / Very good / Good / Fair | Symmetric scale with labelled endpoints and a neutral midpoint where meaningful |
| Jargon | "Rate our omnichannel orchestration" | Use customers' own words from interviews |

Ordering and format:
- Screeners first (eligibility, role, category use), then behaviour, then attitudes, then concept or price exposure, then demographics or firmographics last.
- Ask unaided questions (spontaneous brand mention, open problems) before aided lists, otherwise the list primes the answer.
- Randomise the order of unordered answer options and of concepts; keep ordinal scales in natural order.
- Offer "don't know" or "not applicable" when a real share of respondents cannot answer; forced choice manufactures opinions.
- Keep completion time proportionate to incentive and topic interest; long grids raise straight-lining.
- Include one or two quality checks (an instructed-response item, a consistency pair) and pre-write the removal rule.

Pilot: 5-10 cognitive interviews (respondents think aloud while answering) to catch misread terms, then a soft launch of a small share of the target completes to check incidence, timing, routing and answer distributions before full fieldwork.

## 2. Sampling designs

| Design | How units are selected | Design-based margin of error? | Typical use |
|---|---|---|---|
| Simple random | Equal-probability draw from a complete frame | Yes | Customer-list surveys |
| Stratified | Random draw within strata (size band, region) with known allocation | Yes, with stratum weights | Guarantee subgroup precision |
| Cluster or multi-stage | Random clusters (sites, regions), then units within | Yes, with design effect | Field research where travel cost dominates |
| Quota | Interviewers or panels fill cells to targets | No; model-based only | Fast directional consumer reads |
| Opt-in panel | Volunteers invited from a panel | No; needs matching or weighting assumptions | Concept tests, tracking, low-incidence screening |
| River or intercept | Respondents routed from websites, ads or apps | No | Very fast reads; high fraud risk |
| Snowball or referral | Respondents recruit peers | No | Hard-to-reach professional groups, exploration only |

Rules of use:
- Write the target population and the frame separately, and list who the frame misses (for example customers without email, buyers who never visit the website, firms below a registration threshold).
- For non-probability designs, choose quota or weighting variables that relate to the outcome being measured, not only to demographics, and disclose them.
- For B2B, sample the right respondent in the account (economic buyer, technical evaluator, user) and record the role; one respondent rarely represents the buying unit.

## 3. Sample size, intervals and weighting (verified Python)

```python
import math
from statistics import NormalDist

Z95 = NormalDist().inv_cdf(0.975)  # 1.95996...

def n_for_proportion(margin, p=0.5, z=Z95):
    return math.ceil(z * z * p * (1 - p) / margin ** 2)

def finite_population(n0, population):
    return math.ceil(n0 / (1 + (n0 - 1) / population))

def margin(p, n, z=Z95):
    return z * math.sqrt(p * (1 - p) / n)

def wilson(k, n, z=Z95):
    p = k / n
    d = 1 + z * z / n
    centre = (p + z * z / (2 * n)) / d
    half = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
    return centre - half, centre + half

def effective_n(weights):
    return sum(weights) ** 2 / sum(w * w for w in weights)

print(n_for_proportion(0.05))                          # 385
print(finite_population(384.15, 2000))                 # 323
print(round(margin(0.30, 400), 4))                     # 0.0449
print([round(x, 3) for x in wilson(7, 12)])            # [0.32, 0.807]
print(round(effective_n([0.5] * 200 + [1.0] * 150 + [2.0] * 50), 2))  # 306.25 of 400
```

Interpretation:
- 385 completes give roughly plus or minus 5 points at 95 percent confidence for a proportion near 50 percent under simple random sampling. To report each of four segments at that precision you need about 385 per segment, not 385 in total.
- A 30 percent result among 400 respondents carries about plus or minus 4.5 points of sampling error alone, before design effects and non-sampling error.
- Seven of twelve interviewees mentioning a problem is compatible with a true share from about 32 to 81 percent: interviews find problems, they do not measure prevalence.
- The weighting example (400 completes, weights 0.5 to 2.0) leaves an effective sample of about 306; the weighting design effect is about 1.31, so intervals widen by about its square root.
- Clustered samples add a design effect of about 1 + (m - 1) * rho, where m is the average take per cluster and rho the intra-cluster correlation; estimate rho from prior data or a pilot.

## 4. Case dispositions and outcome rates

Track every sampled case to one final code:
- I complete interview; P partial interview (define the threshold in advance);
- R refusal or break-off; NC non-contact; O other eligible non-interview;
- U unknown eligibility (never resolved);
- NE known ineligible (excluded from all denominators).

Rates (e is the estimated share of unknown-eligibility cases that are eligible, based on evidence such as the eligibility rate among resolved cases):

| Rate | Formula | Notes |
|---|---|---|
| Minimum response rate | I / ((I + P) + (R + NC + O) + U) | Treats all unknowns as eligible; conservative |
| Response rate counting partials | (I + P) / same denominator | State the partial threshold |
| Estimated-eligibility response rate | I / ((I + P) + (R + NC + O) + e U) | Justify e from evidence |
| Response rate excluding unknowns | I / ((I + P) + (R + NC + O)) | Only when e can defensibly be 0 |
| Cooperation rate | I / ((I + P) + R + O) | Among contacted eligible cases |
| Refusal rate | R / ((I + P) + (R + NC + O) + e U) | |
| Contact rate | ((I + P) + R + O) / ((I + P) + (R + NC + O) + e U) | |

Worked example (customer-list web survey): I = 420, P = 30, R = 610, NC = 900, O = 40, U = 1,000, e = 0.6. Minimum response rate = 420 / 3,000 = 14.0 percent; estimated-eligibility rate = 420 / 2,600 = 16.2 percent; excluding unknowns = 420 / 2,000 = 21.0 percent. Report which one you used and why e = 0.6. A low response rate does not prove bias and a high one does not rule it out: compare respondents with the frame on known variables (tenure, plan, region, spend).

For opt-in panels and river samples there is no meaningful selection denominator. Report invitations, starts, screen-outs, completes, quality removals and median time, and do not label any of these a response rate.

## 5. Fieldwork quality and fraud checks

Pre-write each rule, apply it consistently and report counts removed:
- Speeders: completion time under a threshold such as one third of the median.
- Straight-lining across grids that contain reversed items.
- Failed instructed-response item.
- Duplicate respondents (device fingerprint, panel ID, contact details where lawfully held).
- Nonsense or copy-pasted open ends, including generic machine-written text repeated across respondents.
- Impossible combinations (job title versus company size; claimed use of a fictitious brand placed in an awareness list as a trap).
- Incidence far above expectation, which often signals screener gaming; hide the qualifying answer among plausible alternatives.

## 6. Bias checklist

| Bias | Signal | Mitigation |
|---|---|---|
| Coverage | Frame excludes part of the population | Add frames, document exclusion, narrow claims |
| Nonresponse | Respondents differ from frame on known variables | Reminders, mixed mode, weighting, follow-up of non-responders |
| Social desirability | Over-reporting of approved behaviour | Self-completion mode, neutral wording, behavioural measures |
| Acquiescence | Agreement with any statement | Balanced item direction, forced-choice pairs |
| Order and priming | Answers shift with sequence | Unaided before aided; randomise; split-sample tests |
| Interviewer | Results vary by interviewer | Training, scripts, monitoring by interviewer |
| Hypothetical | Intent exceeds behaviour | Ask about past behaviour; calibrate intent against known conversions |
| Sponsor | Respondents guess the sponsor and please it | Reveal the sponsor at the end where ethical and lawful |

## 7. B2B depth-interview guide skeleton (45 minutes)

1. Introduction (3 min): who you are, organisation, purpose, recording consent, no sales follow-up, right to stop.
2. Role and context (5 min): responsibilities, team, tools, how success is judged.
3. Last occurrence (15 min): "Tell me about the last time you had to do X." Walk through trigger, steps, people involved, tools, time, cost, workarounds and what went wrong.
4. Buying and switching (10 min): last relevant purchase, who was involved, alternatives considered, decision criteria, budget source, what nearly stopped it.
5. Priorities (7 min): rank pains by cost or frequency using their own examples; do not pitch.
6. Close (5 min): anything not asked, referrals to others who handle the task, thanks and incentive.

Note-taking: separate observation (what they said or did) from interpretation; tag each note with anonymised participant ID, segment and timestamp so synthesis stays traceable.

## Recovery when research goes wrong

- **Incidence or completes far below plan mid-field**: pause, check the screener and the frame before buying more sample; widening quotas or switching to a cheaper panel changes the population, so record it and get the decision owner's agreement before continuing.
- **Fraud or a routing error found after fieldwork**: apply the pre-written removal rules, re-run the analysis, and report the count removed; if the affected cases cannot be identified, mark the affected estimates as unusable rather than patching them.
- **Error found in a delivered report**: tell the decision owner which findings change, issue a dated correction with the reason, and withdraw superseded figures from decks and models; numbers already published externally need the owner's and, where relevant, legal or communications approval to correct.
- **Consent or data-handling breach**: stop processing the affected data and escalate to the privacy owner; deletion is irreversible, so confirm retention and legal-hold obligations first.
