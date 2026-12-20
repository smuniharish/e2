# Innovation pipeline toolkit

Templates and calculations supporting the innovation-management workflow. All figures are illustrative; replace them with calibrated organizational data.

## 1. Assumption map
List every assumption that must be true for the concept to succeed, then place each on two axes: impact if wrong (high/low) and current evidence (strong/weak). Test high-impact, weak-evidence assumptions first.

| ID | Assumption | Category | Impact if wrong | Evidence now | Priority |
|---|---|---|---|---|---|
| A1 | Small clinics will pay a monthly fee to automate appointment reminders | Viability | High | Weak (opinions only) | 1 |
| A2 | Reminders cut no-shows by at least 20 percent | Desirability | High | Medium (published pilots in other settings) | 2 |
| A3 | Integration with the two dominant scheduling systems is possible | Feasibility | High | Weak | 1 |
| A4 | Clinics can onboard without on-site help | Adoptability | Medium | Weak | 3 |
| A5 | Messaging rules permit automated reminders with consent | Regulatory | High | Unknown | 1 (legal review) |

## 2. Experiment card
| Field | Example |
|---|---|
| Hypothesis | At least 15 percent of clinics reached through a targeted landing page will request a paid trial at the stated price |
| Assumption tested | A1 |
| Method | Landing page with price and "request trial" form (fake door with honest follow-up), 400 targeted clinic visits |
| Metric | Trial requests with complete clinic details / unique clinic visits |
| Threshold (registered before running) | >= 15 percent persevere; 5-15 percent pivot on price or segment; < 5 percent stop this value proposition |
| Cost and time box | Low cost, 3 weeks |
| Ethics and compliance | Clear disclosure on follow-up; no collection of patient data; marketing consent recorded |
| Result and decision | Recorded with date, data, decision and owner |

Evidence strength ladder (weakest to strongest): opinions and surveys -> interest signals (clicks, sign-ups) -> commitment with personal cost (detailed requests, time spent, deposits) -> paid pilots and pre-orders -> repeated usage and retention in real conditions.

Sample size sanity check for a conversion threshold: with conversion around p and n visitors, the approximate standard error is sqrt(p(1-p)/n). For p = 0.15 and n = 400 that is about 0.018, so a 95 percent interval is roughly plus or minus 3.5 percentage points; a result of 12 percent would not clearly distinguish "pivot" from "persevere". Increase n or use a wider decision band.

## 3. Gate scorecard
Must-meet criteria (yes/no; any "no" means kill or recycle):
- Strategic fit with an approved focus area.
- Legal, ethical and safety acceptability; no unresolved regulatory blocker.
- Evidence on the riskiest assumption from the previous stage meets its pre-registered threshold.
- Resources for the next stage are available without breaking higher-priority commitments.

Should-meet criteria (score 0-10, weight, weighted score):
| Criterion | Weight | Score | Weighted |
|---|---|---|---|
| Strategic importance | 0.20 | 8 | 1.60 |
| Competitive advantage and differentiation | 0.20 | 6 | 1.20 |
| Market attractiveness (size, growth, margin) | 0.15 | 7 | 1.05 |
| Technical feasibility | 0.15 | 5 | 0.75 |
| Leverage of existing capabilities | 0.15 | 7 | 1.05 |
| Risk versus return | 0.15 | 6 | 0.90 |
| Total | 1.00 | | 6.55 |

Set the pass mark in advance (for example 6.0) and calibrate weights against past project outcomes. Scoring is done independently by each gatekeeper before discussion to limit anchoring; large disagreements are discussed, not averaged away.

Gate outcomes: go (resources committed for the next stage only), kill (resources released, lessons recorded), hold (good project, no capacity now; re-rank at next portfolio review), recycle (redo a stage with a specific deficiency to address).

## 4. Expected commercial value
ECV = ((PV x Pcs) - C) x Pts - D

| Project | PV | Pcs | C | Pts | D | ECV | ECV / D |
|---|---|---|---|---|---|---|---|
| X | 20 | 0.5 | 3 | 0.6 | 2.0 | 2.20 | 1.10 |
| Y | 50 | 0.3 | 8 | 0.4 | 5.0 | -2.20 | -0.44 |
| Z | 12 | 0.7 | 2 | 0.8 | 1.5 | 3.62 | 2.41 |

Interpretation: rank by ECV divided by the constrained resource (here remaining development spend D). Z first, X second. Y is not funded for full development; instead fund a targeted experiment that could raise its probabilities. If Y's technical probability rose to 0.7 and commercial probability to 0.4, ECV would be ((50 x 0.4) - 8) x 0.7 - 5 = 3.4, which would make it competitive. Probabilities should come from historical success rates by stage and project type, adjusted for project-specific evidence, never from advocacy.

## 5. Value of staged funding
Decision: invest 10 now for a 30 percent chance of a payoff of 40 (otherwise 0).
- All-in expected value = 0.3 x 40 - 10 = 2.0.
- With a perfect test costing 1, invest only after success: EV = -1 + 0.3 x (40 - 10) = 8.0.
- With an imperfect test (detects 80 percent of true successes; signals success falsely for 20 percent of failures):
  - P(positive) = 0.3 x 0.8 + 0.7 x 0.2 = 0.38.
  - P(success | positive) = 0.24 / 0.38 = 0.632.
  - EV = -1 + 0.38 x (0.632 x 40 - 10) = 4.8.

The test is worth buying because 4.8 exceeds 2.0; the most a test of this quality is worth is 2.8 more than its own cost. A test that cannot change the decision (for example the investment would be made regardless of a negative result) has no decision value.

Verification script (Python 3 standard library):

```python
def ecv(pv, pcs, c, pts, d):
    return (pv * pcs - c) * pts - d

projects = {"X": (20, 0.5, 3, 0.6, 2), "Y": (50, 0.3, 8, 0.4, 5), "Z": (12, 0.7, 2, 0.8, 1.5)}
for name, v in projects.items():
    e = ecv(*v)
    print(name, round(e, 2), "ECV/D", round(e / v[4], 2))

p, payoff, invest, test = 0.3, 40.0, 10.0, 1.0
print("all-in EV", p * payoff - invest)
print("perfect test EV", -test + p * (payoff - invest))
sens, fpr = 0.8, 0.2
ppos = p * sens + (1 - p) * fpr
post = p * sens / ppos
print("P(pos)", round(ppos, 3), "P(success|pos)", round(post, 3))
print("imperfect test EV", round(-test + ppos * (post * payoff - invest), 2))
```

Expected output: X 2.2 (1.1), Y -2.2 (-0.44), Z 3.62 (2.41); all-in 2.0; perfect test 8.0; P(pos) 0.38, P(success|pos) 0.632; imperfect test 4.8.

## 6. Innovation metrics
| Metric | Definition | Use |
|---|---|---|
| Stage conversion rate | Projects passing a gate / projects reaching it, per period | Detect gates that never kill or kill everything |
| Stage cycle time | Median days from stage entry to gate decision | Detect queues and slow decisions |
| Learning velocity | Experiments completed with a decision per team per month | Leading indicator for discovery teams |
| Cost of killed projects | Spend on projects stopped, by stage | Kills should mostly occur early and cheap |
| Pipeline value | Sum of ECV of active projects, by horizon | Check against growth gap from strategy |
| Horizon mix | Share of innovation spend in core, adjacent and transformational | Compare with agreed allocation |
| Innovation revenue or savings share | Revenue or savings from innovations launched in the last 3 years / total | Lagging outcome; define "innovation" consistently |
| Adoption | Active users or processes using the innovation versus target | Scale stage health |

Define each metric once, with data owner and calculation, so trends are comparable over time.
