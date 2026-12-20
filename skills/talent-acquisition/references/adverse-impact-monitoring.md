# Adverse-impact monitoring

How to measure whether a selection stage disproportionately screens out a group, how to interpret the result and what to do next. Whether group data may be collected and how it may be used is jurisdiction-specific; confirm with counsel and the privacy owner before collecting or analysing it.

## 1. Data you need
- Per stage (application, screen, test, interview, offer, hire): number of candidates who entered and who passed, split by group.
- Group data collected voluntarily, separated from selection decision-makers, stored with restricted access and used only for monitoring.
- Stable definitions: who counts as an applicant (for example, met basic posted qualifications and completed an application), how withdrawals are treated, and which period is analysed.

## 2. Selection rate and impact ratio
- Selection rate for a group = passed / entered at that stage.
- Impact ratio for a group = its selection rate / the highest group's selection rate.
- Four-fifths heuristic: an impact ratio below 0.80 is a flag that the stage may have adverse impact; above 0.80 is generally weaker evidence of impact. It is a rule of thumb for screening, not a legal test of discrimination in every jurisdiction.

Analyse each stage and the overall process. An overall process without impact can still hide an impactful component; an impactful stage should be investigated even if a later stage compensates.

## 3. Worked example (moderate sample)
Online assessment stage:

| Group | Entered | Passed | Selection rate |
|---|---|---|---|
| A | 200 | 120 | 60.0% |
| B | 80 | 36 | 45.0% |

- Impact ratio B = 0.45 / 0.60 = 0.75 -> below 0.80, flagged.
- Two-proportion z-test: z is about 2.28, two-sided p about 0.022.
- Fisher's exact test (two-sided): p about 0.024.
- Interpretation: the gap is both practically notable and unlikely to be chance alone at conventional thresholds. Investigate the assessment (section 6).

## 4. Worked example (small sample)
Final interview stage:

| Group | Entered | Passed | Selection rate |
|---|---|---|---|
| A | 20 | 10 | 50% |
| B | 4 | 1 | 25% |

- Impact ratio = 0.25 / 0.50 = 0.50 -> flagged by the heuristic.
- Fisher's exact test (two-sided): p about 0.60 -> no statistical evidence either way.
- One-person sensitivity: had one more group B candidate passed (2 of 4), the ratio would be 1.00. When moving a single outcome flips the conclusion, the ratio is not reliable.
- Action: do not conclude impact or its absence; pool data over a longer period or similar roles, and review the stage qualitatively (structure, questions, interviewer notes).

## 5. Complementary statistics
| Technique | Use when | Caution |
|---|---|---|
| Impact ratio (four-fifths) | Quick screen at every stage | Unstable with small counts; ignores significance |
| Two-proportion z-test | Both groups have reasonably large counts (expected passes and fails at least about 5 each) | Large samples make trivial gaps significant |
| Fisher's exact test | Small counts | Low power; non-significance is not evidence of fairness |
| Standard deviations of difference | Some enforcement contexts express gaps as "number of standard deviations" (about 2 or more is commonly treated as significant) | Same as z-test; jurisdiction practice varies |
| Shortfall | Number of additional group selections needed to reach parity of rates | Helps communicate practical size |
| Pooled analysis across periods | Repeated small cohorts | Check process was stable across periods |

Report all three together: counts, ratio and significance. Practical significance (size of the gap, shortfall in people) matters as well as statistical significance.

Example z-test and Fisher calculation in Python (standard library only):
```python
from math import comb, sqrt, erf

def fisher_two_sided(pass_a, fail_a, pass_b, fail_b):
    n1, n2, k = pass_a + fail_a, pass_b + fail_b, pass_a + pass_b
    total = n1 + n2
    def prob(x):
        return comb(n1, x) * comb(n2, k - x) / comb(total, k)
    p_obs = prob(pass_a)
    lo, hi = max(0, k - n2), min(k, n1)
    return sum(prob(x) for x in range(lo, hi + 1) if prob(x) <= p_obs * (1 + 1e-9))

def two_prop_z(s1, n1, s2, n2):
    p1, p2, pooled = s1 / n1, s2 / n2, (s1 + s2) / (n1 + n2)
    z = (p1 - p2) / sqrt(pooled * (1 - pooled) * (1 / n1 + 1 / n2))
    p = 2 * (1 - 0.5 * (1 + erf(abs(z) / sqrt(2))))
    return z, p

print(two_prop_z(120, 200, 36, 80))          # about (2.28, 0.022)
print(fisher_two_sided(120, 80, 36, 44))     # about 0.024
print(fisher_two_sided(10, 10, 1, 3))        # about 0.60
```
For production analysis use a maintained statistics library and have a statistician review the method.

## 6. Investigating a flagged stage
1. Confirm data quality: group coding, applicant definition, duplicate applications, withdrawals.
2. Check administration: were all candidates given the same instructions, time, format and adjustments? Any proctoring or technology failures concentrated in one group?
3. Check job-relatedness: does the stage measure an essential competency from the job analysis? Is there validity evidence for this job?
4. Check the cut score: is it set at the minimum needed for the job or arbitrarily high? Model impact and validity at alternative cut scores.
5. Look for less discriminatory alternatives with similar validity: different method mix, different weighting, structured interview instead of test, removing a non-essential criterion.
6. Document findings, decision, owner and date; involve counsel before changing scoring in ways that treat groups differently (group-specific norms or cut scores are prohibited in some jurisdictions).
7. Re-run the analysis after changes and at a fixed cadence.

## 7. Limits of the heuristic
- Small numbers produce extreme ratios by chance; large numbers make tiny differences significant.
- Applicant pool composition depends on sourcing; an atypical pool (for example after targeted outreach) can distort rates.
- Intersectional groups often have very small counts; aggregate cautiously and protect privacy (suppress cells below a minimum size, such as fewer than 5 or 10 people, in reports).
- Passing the heuristic does not show the process is valid, accessible or lawful.
- Legal tests, protected groups and permitted analyses differ by country; the four-fifths heuristic is formally recognised by enforcement agencies in some jurisdictions only. Confirm locally.

Freshness: enforcement practice and AI hiring audit rules change frequently; last reviewed 2026-12.
