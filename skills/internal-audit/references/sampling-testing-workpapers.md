# Sampling, testing and workpapers

Implementation detail for the `internal-audit` skill: how to size, select and evaluate samples, how to structure workpapers and findings, and when an issue may be closed.

## 1. Choosing the test approach

| Question | If yes | If no |
|---|---|---|
| Can the attribute be checked by a rule over the full population (e.g. approver differs from requester, invoice matches PO within tolerance)? | Run full-population analytics; inspect every exception and a few passes to validate the rule | Go to sampling |
| Is the control automated and configuration-driven? | Test one occurrence per configuration, plus change-management and access controls for the period | Treat as manual |
| Is a quantified, defensible conclusion needed (audit committee reliance, regulator interest, high risk)? | Statistical attribute sampling | Non-statistical sampling with documented judgement |
| Is the question "how much money is wrong"? | Monetary-unit or variables sampling; get statistical support to project misstatement | Attribute sampling |

Inquiry alone never supports a conclusion on operating effectiveness. Pair it with inspection of evidence, observation or re-performance.

## 2. Attribute sample sizing

Inputs: tolerable deviation rate (the highest failure rate at which the control would still be relied on), expected deviation rate (from prior years or walkthrough), and confidence (one minus the acceptable risk of over-relying on the control). Population size matters little once a population is above a few thousand items; for very small populations a finite-population correction lowers the size.

Zero or one allowed deviation, large population (binomial):

| Tolerable rate | Confidence | 0 deviations allowed | 1 deviation allowed | 2 deviations allowed |
|---|---|---|---|---|
| 5 % | 95 % | 59 | 93 | 124 |
| 5 % | 90 % | 45 | 77 | 105 |
| 10 % | 95 % | 29 | 46 | 61 |
| 10 % | 90 % | 22 | 38 | 52 |

Reading the table: if you plan for zero deviations at 5 % / 95 % and test 59 items with none found, you may conclude with 95 % confidence that the population rate does not exceed 5 %. If one deviation appears in a 59-item sample planned for zero, the plan no longer supports reliance: extend the sample to the one-deviation size (93) only if the deviation looks isolated and you decided this in advance, otherwise conclude the control is not operating effectively.

Upper deviation limits at 95 % confidence for a 60-item sample: 0 found -> about 4.9 %; 1 found -> about 7.7 %; 2 found -> about 10.1 %. If the upper limit exceeds the tolerable rate, the sample does not support reliance.

Periodic manual controls: many methodologies use small fixed sizes by frequency (for example 1 for annual, 2 for quarterly, a handful for monthly, larger for weekly and daily). These are judgement-based conventions; use the values in your function's approved methodology and increase them for higher-risk controls or where a prior deviation occurred.

### Verified Python helper

Runs on Python 3.9+ with the standard library only. Outputs shown in comments were produced by running the script.

```python
import hashlib
import random
from math import comb


def prob_at_most(k: int, n: int, p: float) -> float:
    """Binomial probability of observing k or fewer deviations in n items."""
    return sum(comb(n, i) * p**i * (1 - p) ** (n - i) for i in range(k + 1))


def attribute_sample_size(tolerable: float, confidence: float, allowed: int = 0) -> int:
    """Smallest n such that finding `allowed` deviations still supports the tolerable rate."""
    n = allowed + 1
    while prob_at_most(allowed, n, tolerable) > 1 - confidence:
        n += 1
    return n


def upper_deviation_limit(found: int, n: int, confidence: float) -> float:
    """One-sided upper bound on the population deviation rate (bisection)."""
    lo, hi = 0.0, 1.0
    for _ in range(60):
        mid = (lo + hi) / 2
        if prob_at_most(found, n, mid) > 1 - confidence:
            lo = mid
        else:
            hi = mid
    return hi


def select(keys: list[str], n: int, seed: int) -> list[str]:
    """Reproducible simple random selection without replacement."""
    rng = random.Random(seed)
    return sorted(rng.sample(sorted(keys), n))


if __name__ == "__main__":
    print(attribute_sample_size(0.05, 0.95))       # 59
    print(attribute_sample_size(0.05, 0.95, 1))    # 93
    print(round(upper_deviation_limit(1, 60, 0.95) * 100, 1))  # 7.7
    population = [f"INV-{i:05d}" for i in range(1, 4201)]
    digest = hashlib.sha256("\n".join(population).encode()).hexdigest()[:16]
    chosen = select(population, 59, seed=20261220)
    print(len(population), digest, chosen[:3])
```

Record in the workpaper: extract source and timestamp, row count, control total, digest, seed, Python version and the selected keys. Sorting before sampling makes the result independent of extract row order.

## 3. Selection rules

- Define the sampling unit (invoice, journal, user access change) and the period. Sample from the source that can contain the error: to find unrecorded liabilities, sample later payments, not recorded payables.
- Prove completeness: reconcile row count and amount total to the ledger or system report before selecting.
- Stratify when a population mixes very different risk (for example high-value items tested 100 %, remainder sampled).
- Cover the whole period. If testing at an interim date, plan roll-forward procedures for the remaining months.
- Systematic selection: interval = population / n, random start within the first interval; avoid when the population has a pattern that aligns with the interval.

## 4. Evaluating deviations

1. List each deviation with item key, attribute failed and evidence reference.
2. Compute the sample deviation rate and, for statistical samples, the upper deviation limit.
3. Classify the nature: isolated slip, misunderstanding, system issue, management override, possible fraud. Override or fraud indicators trigger escalation regardless of rate.
4. Decide: rely; extend (only if planned); test a compensating control; or conclude ineffective and report.
5. Consider the effect on other tests (dual-purpose samples, substantive work in other areas).

## 5. Workpaper structure

| Section | Contents |
|---|---|
| Header | Engagement, workpaper reference, objective, preparer/date, reviewer/date |
| Criteria | Policy clause, law, contract term or framework principle used |
| Population | Source system, extract parameters, row count, total, completeness reconciliation, digest |
| Method | Statistical or not, parameters, size, seed or interval, rationale |
| Test steps | Attributes A-F tested per item with clear pass rules |
| Results grid | One row per item: key, A-F results, evidence reference, notes |
| Exceptions | Description, nature, owner confirmation of facts |
| Conclusion | Effective / ineffective / design gap, and what the result does not cover |
| Review notes | Questions raised and how cleared |

Evidence handling: store copies or immutable references, redact personal data not needed for the conclusion, and keep retention aligned with the audit function's policy.

## 6. Finding template

- **Title**: short, factual, no blame language.
- **Condition**: what was found, with numbers (e.g. 7 of 59 sampled vendor changes lacked second approval; 3 related to bank details).
- **Criteria**: what should have happened and where that requirement comes from.
- **Cause**: why it happened (tested, not assumed).
- **Effect**: risk or actual impact, quantified where possible, and who is exposed.
- **Rating**: per the published scale, with the driver stated.
- **Recommendation or agreed action**: addresses the cause; owner, target date, evidence expected at closure.

Example rating scale (adapt to methodology): High - could materially affect objectives, regulatory standing or financial statements, or indicates override; Medium - weakens a key control but compensating controls limit impact; Low - improvement with limited risk. Always define each level with impact and likelihood descriptors before fieldwork.

## 7. Remediation validation

- Validate design first: walk through the changed control.
- Test operating effectiveness on items occurring after the fix, using a sample sized for the remaining risk (often the same parameters as the original test, or a reduced size justified in the workpaper).
- Close only when evidence supports it; document residual risk. Risk acceptance requires the authority defined in the charter or risk policy, and is reported to the audit committee.
- Track ageing of actions and repeat findings; repeated root causes go back into the risk assessment for the next plan.

## 8. Quality checks before issuing

- Every reported number traces to a workpaper.
- Report wording does not extend conclusions beyond tested scope or period.
- Independence and conflicts were re-confirmed at engagement end.
- Management responses are attributed to management and not edited for substance.
