# Supply and demand modelling

Methods to quantify workforce demand and supply per segment and period, with worked examples. Keep models as simple as the decision allows and document every assumption.

## 1. Choosing a demand method
| Method | Formula | Use for | Watch out |
|---|---|---|---|
| Workload-driven | FTE = volume x time per unit / (productive hours per FTE x utilisation) | Transactional and service work with measurable volumes | Handling time drift; queueing effects for real-time work |
| Ratio-driven | FTE = driver / ratio (for example agents / span of control) | Supervisors, support functions, regulated staffing ratios | Ratios embed past inefficiency |
| Project-driven | Sum of role-hours in the project portfolio / productive hours | Engineering, consulting, implementation | Portfolio optimism; overlapping projects |
| Skill-based | Required skill capacity by future capability map | Strategy shifts, new technology | Judgement-heavy; validate with experts |
| Judgement (Delphi-style) | Structured expert estimates, two rounds with feedback | New business, little data | Anchoring; record rationale |

## 2. Productive hours and shrinkage
Paid hours per FTE per year depend on contract and jurisdiction (statutory leave and public holidays vary; confirm locally). Example build-up for a 40-hour week:

| Item | Hours |
|---|---|
| Contracted hours (52 weeks x 40) | 2,080 |
| Annual leave and public holidays (example 33 days x 8) | 264 |
| Paid hours available before other shrinkage | 1,816 |

Different organisations define shrinkage on different bases (paid hours or available hours). Pick one, write it down, and apply it consistently. The SKILL.md example uses 1,720 paid hours and 30% shrinkage covering leave, sickness, training and meetings, giving 1,204 productive hours.

Shrinkage components to track: annual leave, public holidays, sickness, training, meetings and coaching, breaks (if paid), system downtime, other paid absence.

## 3. Worked demand example (workload-driven)
- Volume: 120,000 contacts per year; average handling time 9 minutes (including after-call work).
- Workload: 120,000 x 9 / 60 = 18,000 hours.
- Productive hours per FTE: 1,720 x (1 - 0.30) = 1,204.
- Target utilisation (occupancy) 85%: effective hours = 1,204 x 0.85 = 1,023.4.
- Required FTE = 18,000 / 1,023.4 = 17.59, so plan 18 FTE before service-level checks.
- Sensitivity: handling time 10 minutes gives 20,000 hours, 19.54 FTE; shrinkage 35% gives 18.94 FTE. Present these to show which assumption matters most.

For real-time queues (calls, chats), interval-level staffing with a queueing model (for example an Erlang C calculation) is needed because volume arrives unevenly; annual averages understate peak needs.

## 4. Ratio-driven example
- 18 agents and a target span of control of 1 supervisor per 12 agents: 18 / 12 = 1.5 supervisors; plan 2 or redesign team structure.
- Validate ratios against history, peer units and quality outcomes before using them.

## 5. Supply roll-forward
For each segment and period:

```text
closing_supply = opening_headcount
               - expected_leavers (opening x attrition rate for the period)
               - retirements and contract ends (known dates)
               + internal moves in - internal moves out
               + promotions in - promotions out
               + approved hires already in pipeline (start dates)
```

Convert to FTE using average FTE per head in the segment.

Worked example (annual, one segment):

| Item | Value |
|---|---|
| Opening headcount | 150 |
| Voluntary attrition 14% | -21 |
| Known retirements | -4 |
| Internal moves in / out | +3 / -5 |
| Approved hires starting this year | +10 |
| Closing headcount | 133 |

If demand is 160 at year end, the gap is 27 heads, before allowing for the attrition of new hires and their ramp-up time.

## 6. Attrition modelling
- Compute rates by segment (role, level, location, tenure band); first-year attrition is often higher than average.
- Use 12-month rolling rates; separate voluntary, involuntary, retirement and contract ends.
- Monthly rate from annual: 1 - (1 - annual)^(1/12); 14% annual is about 1.25% monthly.
- Retirement projections need care: age data is sensitive and in some jurisdictions using it for decisions raises discrimination risk; use known retirement dates or aggregated eligibility only, and confirm locally.

## 7. Gap timing
Effective capacity from a hire arrives after: requisition approval + time to fill + notice period + onboarding + time to productivity. Example: 10 + 45 + 30 + 10 + 90 days = 185 days until roughly full productivity. If the demand step arrives in 4 months, hiring alone is too late; add contingent labour or redeployment for the bridge period.

Productivity ramp: model new hires at, for example, 50% productivity in their first 3 months and 80% in the next 3 (organisation-specific; measure from history).

## 8. Data quality checks
- Opening headcount reconciles to the HR system and payroll by segment.
- Attrition rates use average headcount denominators and consistent leaver definitions.
- Volume forecasts come from the business owner with documented assumptions.
- Handling times use recent, representative periods (excluding outages).
- All figures labelled as heads or FTE consistently.

## 9. Assumptions register (template)
| Assumption | Value | Range tested | Source | Owner | Review date |
|---|---|---|---|---|---|
| Annual contacts | 120,000 | 105,000-140,000 | Sales forecast | Operations director | Quarterly |
| Average handling time | 9 min | 8-10 min | Telephony data, last 6 months | Operations analyst | Quarterly |
| Shrinkage | 30% | 25-35% | Workforce system | WFM lead | Quarterly |
| Voluntary attrition | 14% | 10-20% | HR system, 12-month rolling | HR analytics | Quarterly |
