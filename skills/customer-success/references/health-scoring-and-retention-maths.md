# Health scoring and retention maths

Procedures and tested code (Python 3, standard library only) for building, validating and using a customer health score, and for measuring and projecting retention. Example data are illustrative, not benchmarks.

## 1. Signal dictionary
Write one row per signal before building any score.

| Signal | Type | Definition | Source | Known at | Direction |
|---|---|---|---|---|---|
| Licence utilisation | Leading | Active users in last 28 days / licensed seats | Product events, entitlement | Daily | Low = risk |
| Key workflow completion | Leading | Count of completed core workflows per active user per month (for example invoices posted) | Product events | Daily | Low or falling = risk |
| Adoption breadth | Leading | Share of purchased modules with meaningful use | Product events, contract | Weekly | Low = risk |
| Onboarding milestones | Leading | Milestones met on time / planned | Onboarding plan | On milestone | Late = risk |
| Unresolved high-priority issues | Leading | Open P1/P2 tickets older than target | Ticketing | Daily | Any = risk |
| Escalations in last 90 days | Leading | Count at E2 or above (escalation levels as defined in `support-escalation-management`) | Ticketing | Daily | Higher = risk |
| Sponsor engagement | Leading | Executive sponsor attended last business review; sponsor still employed | CRM notes | Per meeting | Lost sponsor = risk |
| Payment behaviour | Leading | Invoices overdue beyond terms | Billing | Daily | Overdue = risk |
| Survey response | Leading (weak) | Latest relationship survey score; note low response rates | Survey | Per survey | Low = risk |
| Renewal outcome | Lagging (target) | Renewed, contracted, churned at term end | Billing, contract | Renewal date | - |

Rules: every signal has an owner and a data-quality check; "known at" must be before the prediction date; signals that are human judgements (manager risk flag) are kept separate from the score and validated on their own.

## 2. Building the score
1. Choose the outcome and horizon: for example churn or contraction at the next renewal, predicted 180 days ahead.
2. Assemble a training table: one row per customer per prediction date, signals as known at that date, outcome observed later.
3. Start simple: 4-8 signals, each turned into points by thresholds (or a logistic regression with standardised inputs).
4. Map to bands (red, amber, green) with cut-offs chosen so each band has enough accounts and a clearly different churn rate.
5. Show the top drivers per account, so the manager sees why it is red and which playbook applies.

## 3. Validation procedure
Hold out the most recent period (time-based split) to mimic real use.

- **Ranking quality (AUC)**: probability that a randomly chosen churned account scored lower (worse) than a randomly chosen retained one. 0.5 is random; report it with the number of churn events, since few events make it unstable.
- **Band table**: accounts, churn rate and lift (band churn / overall churn) per band; churn should rise monotonically from green to red.
- **Calibration** (if the score is a probability): group by predicted probability and compare with observed churn.
- **Stability**: repeat by segment, region and cohort; a score that only works for one segment needs segment-specific variants.
- **Actionability**: share of red accounts with a recorded intervention within the agreed time.

```python
from statistics import mean

def auc(scores, churned):
    """Probability that a randomly chosen churner scored LOWER than a randomly chosen retained account."""
    pos = [s for s, y in zip(scores, churned) if y]
    neg = [s for s, y in zip(scores, churned) if not y]
    if not pos or not neg:
        raise ValueError("need both churned and retained accounts")
    wins = sum((p < n) + 0.5 * (p == n) for p in pos for n in neg)
    return wins / (len(pos) * len(neg))

def band_table(scores, churned, red_below=40, green_from=70):
    base = mean(churned)
    bands = {"red": [], "amber": [], "green": []}
    for s, y in zip(scores, churned):
        band = "red" if s < red_below else ("green" if s >= green_from else "amber")
        bands[band].append(y)
    return {b: {"accounts": len(v),
                "churn_rate": round(mean(v), 3) if v else None,
                "lift": round(mean(v) / base, 2) if v and base else None}
            for b, v in bands.items()}

if __name__ == "__main__":
    scores  = [22, 35, 38, 45, 52, 55, 61, 64, 68, 72, 75, 80, 83, 88, 91, 95]
    churned = [1,  1,  0,  1,  0,  0,  1,  0,  0,  0,  0,  0,  1,  0,  0,  0]
    print("AUC", round(auc(scores, churned), 3))          # AUC 0.782
    print(band_table(scores, churned))
    # red: 3 accounts, churn 0.667, lift 2.13; amber: 6, 0.333, 1.07; green: 7, 0.143, 0.46
```
The pairwise AUC is quadratic in the number of accounts; for tens of thousands of accounts use a rank-based implementation from a statistics library. Sixteen accounts are far too few for real validation; the example only shows the mechanics.

Leakage checklist: no signal recorded after the outcome was known; no signal derived from the renewal opportunity stage; no manager flags set after customer notice; no use of future billing data.

## 4. Retention metric definitions
| Metric | Formula | Notes |
|---|---|---|
| Logo churn rate | customers lost in period / customers at start | Exclude customers acquired during the period from the denominator |
| Gross revenue retention | (start recurring revenue - churned - contraction) / start | Maximum 100 percent |
| Net revenue retention | (start - churned - contraction + expansion) / start | Same starting cohort; exclude new customers |
| Cohort retention at age k | active at age k / cohort size | Plot curves per start cohort |
| Rate conversion | annual = 1 - (1 - monthly)^12; monthly = 1 - (1 - annual)^(1/12) | 2 percent monthly is about 21.5 percent annual |
| Expected lifetime under constant churn c | 1 / c periods | 2 percent monthly gives 50 months; understates when heterogeneity exists |
| Simple lifetime value | m x r / (1 + d - r) | Constant margin m, retention r, discount d; first margin after one period |

Worked check: start 1,000,000; churned 60,000; contraction 30,000; expansion 120,000. GRR 91 percent, NRR 103 percent.

## 5. Heterogeneity and cohort projection
Customers differ in churn propensity, so the riskiest leave early and observed retention rises with tenure. A two-segment illustration: 500 customers at 1 percent monthly churn and 500 at 6 percent give blended retention of 96.5 percent in month 1 rising to about 97.2 percent in month 12.

A shifted-beta-geometric (sBG) model captures this with two parameters: each customer has a constant per-period churn probability, and those probabilities follow a beta distribution across customers. Survival S(t) = B(alpha, beta + t) / B(alpha, beta); retention in period t is (beta + t - 1) / (alpha + beta + t - 1), which rises with t.

```python
import math

def log_beta(a, b):
    return math.lgamma(a) + math.lgamma(b) - math.lgamma(a + b)

def sbg_loglik(alpha, beta, alive):
    """alive[0] = cohort size, alive[t] = customers still active after period t."""
    ll = 0.0
    for t in range(1, len(alive)):
        lost = alive[t - 1] - alive[t]
        ll += lost * (log_beta(alpha + 1, beta + t - 1) - log_beta(alpha, beta))
    T = len(alive) - 1
    ll += alive[-1] * (log_beta(alpha, beta + T) - log_beta(alpha, beta))
    return ll

def fit_sbg(alive):
    """Coarse-to-fine grid search on log(alpha), log(beta)."""
    best, step = (0.0, 0.0), 1.0
    for _ in range(40):
        cands = [(best[0] + i * step, best[1] + j * step)
                 for i in (-2, -1, 0, 1, 2) for j in (-2, -1, 0, 1, 2)]
        best = max(cands, key=lambda p: sbg_loglik(math.exp(p[0]), math.exp(p[1]), alive))
        step *= 0.6
    return math.exp(best[0]), math.exp(best[1])

def survival(alpha, beta, t):
    return math.exp(log_beta(alpha, beta + t) - log_beta(alpha, beta))

if __name__ == "__main__":
    alive = [1000, 820, 705, 628, 572, 529, 494]   # illustrative cohort, periods 0..6
    a, b = fit_sbg(alive)
    print(round(a, 3), round(b, 3))                 # 0.534 2.399
    print([round(1000 * survival(a, b, t)) for t in (6, 9, 12)])   # [494, 418, 368]
    const_r = (alive[-1] / alive[0]) ** (1 / 6)
    print(round(1000 * const_r ** 12))              # 244: constant-rate projection
```
Result interpretation: the constant-rate projection predicts 244 survivors at period 12, the sBG model 368. The two differ by half again; validate projections on older cohorts before using either for revenue forecasts. The grid fit was cross-checked against a general-purpose optimiser and gave the same parameters to three decimals.

## 6. Targeting interventions by uplift
1. Define the intervention (for example a success-manager outreach with an adoption workshop) and its cost.
2. Randomly assign eligible accounts to treatment and holdout; keep the holdout large enough to detect the effect you care about (work out sample size with `statistical-analysis`).
3. Measure churn in both groups at the outcome horizon; the difference is the average effect.
4. Estimate how the effect varies with account features (for example separate effects per risk band, or an uplift model when volumes allow).
5. Target accounts where expected effect x account value exceeds intervention cost; this may exclude some of the highest-risk accounts if they leave regardless.
6. Re-test periodically; effects decay as products and markets change.

Ethics: interventions must not mislead customers or make cancellation harder than signing up; cancellation and renewal rules are jurisdiction-specific; confirm locally.

## 7. Review cadence
- Monthly: band movements, red-account actions, data-quality checks on signals.
- Quarterly: re-validation on the latest outcomes; drop or reweight signals; recheck segments.
- After major product, pricing or packaging changes: re-validate before trusting the score.
