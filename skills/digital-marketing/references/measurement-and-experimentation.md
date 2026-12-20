# Measurement and experimentation

Patterns for designing tests, estimating incremental impact, interpreting attribution and keeping email deliverable. Formulas were executed in Python; results below are from that run.

## 1. Sample size for a conversion-rate A/B test

For two arms of equal size, baseline rate `p1`, expected treatment rate `p2`, two-sided significance `alpha` and power `1 - beta`:

```
n per arm = (z_(1-alpha/2) + z_(1-beta))^2 * (p1(1-p1) + p2(1-p2)) / (p2 - p1)^2
```

```python
from math import ceil
from statistics import NormalDist

def n_per_arm(p1, p2, alpha=0.05, power=0.8):
    z = NormalDist().inv_cdf
    za, zb = z(1 - alpha / 2), z(power)
    return ceil((za + zb) ** 2 * (p1 * (1 - p1) + p2 * (1 - p2)) / (p2 - p1) ** 2)

for p1, p2 in [(0.03, 0.036), (0.03, 0.033), (0.10, 0.12)]:
    print(p1, p2, n_per_arm(p1, p2))
# 0.03 0.036 13911
# 0.03 0.033 53208
# 0.1 0.12 3839
```

Reading the results:
- Detecting a 20% relative lift on a 3% conversion rate needs about 13,900 users per arm; a 10% relative lift needs about 53,200 per arm. Halving the detectable effect roughly quadruples the sample.
- Convert sample to duration with eligible daily traffic, then round up to whole weeks so every weekday is represented. If the duration is impractical, test a bolder change, use a higher-frequency upstream metric as primary (with the business outcome as a guardrail), or decide without a test and say so.
- This is the simple fixed-horizon calculation. Ratio metrics (revenue per user, clicks per session), clustered randomisation and multiple treatments need adjusted methods; involve `statistical-analysis`.

## 2. Experiment design checklist

1. Hypothesis: "Changing X for audience Y will increase Z because W."
2. Unit of randomisation (user, account, session, geography) matches the unit of analysis; use users or accounts when exposure persists across sessions.
3. One primary metric, decided before launch; a small set of guardrail metrics (revenue, unsubscribe rate, complaint rate, page speed, error rate).
4. Sample size and fixed duration (whole weeks) recorded; no stopping on interim significance unless a sequential method designed for it is used.
5. Sample ratio mismatch check: compare observed arm sizes with the planned split using a chi-square test; a very small p-value (for example below 0.001) means assignment or logging is broken and results are not trustworthy.
6. A/A test or prior validation of the assignment and logging pipeline for new platforms.
7. Analysis: effect estimate with a confidence interval, not only a p-value; segment analysis labelled exploratory.
8. Watch for novelty and primacy effects by comparing early and late periods; for long-lived changes, consider a long-running holdback.
9. Log every test (hypothesis, design, result, decision) whether it won, lost or was inconclusive.

## 3. Incrementality designs

| Design | How it works | Use when | Watch out for |
|---|---|---|---|
| User-level holdout | Randomly withhold the campaign from a share of the eligible audience; compare conversion rates | Email, retargeting, lifecycle, and platforms that support conversion-lift studies | Holdout must be truly unexposed; size it with section 1 |
| Geo experiment | Randomise or match regions into treatment and control; change spend only in treatment | Channels without user-level control (TV, out-of-home, broad paid search) | Needs enough comparable regions and pre-period data; spillover between regions |
| Switch-back or pulse | Turn activity on and off in alternating periods | Short-lag channels with stable baselines | Seasonality and carry-over effects |
| Marketing-mix model | Regression of outcomes on spend by channel over time with controls | Strategic budget allocation across many channels | Needs long, varied history; correlational unless calibrated with experiments |

Incremental lift = conversion rate (exposed) - conversion rate (holdout). Incremental cost per acquisition = spend / incremental conversions. Compare that with the platform-reported cost per acquisition to see how much attributed credit was not incremental.

## 4. Attribution limits

- Rule-based and data-driven attribution distribute credit among observed touchpoints; none establishes causation.
- Consent refusals, browser tracking restrictions, ad blockers, cross-device journeys and offline touchpoints leave gaps. Modelled conversions fill gaps with estimates; report them as such.
- Each platform tends to claim credit for conversions it touched, so the sum of platform-reported conversions usually exceeds actual conversions. Reconcile to first-party or finance numbers.
- View-through conversions (seen, not clicked) are especially prone to over-crediting; report separately.
- Long sales cycles exceed many lookback windows; import offline outcomes (qualified opportunity, closed revenue) against the original click or lead.
- Use attribution for relative, within-channel optimisation; use experiments and mix models for budget allocation between channels.

## 5. Email authentication and bulk-sender requirements

Large mailbox providers publish sender rules. Freshness: requirements tighten over time; last reviewed 2026-12. A widely applied baseline:

All senders:
- Authenticate with SPF or DKIM; valid forward and reverse DNS for sending IPs; send over TLS; messages formatted to internet message standards.
- Keep the user-reported spam rate low; one large provider asks senders to stay below 0.3% as measured in its postmaster dashboard, and lower is better.

Bulk senders (one provider's threshold is more than 5,000 messages a day to its users):
- SPF and DKIM and a published DMARC policy (a monitoring policy `p=none` is acceptable at minimum); the From domain aligns with the SPF or DKIM domain.
- Marketing and subscribed messages support one-click unsubscribe through the `List-Unsubscribe` and `List-Unsubscribe-Post: List-Unsubscribe=One-Click` headers, plus a clearly visible unsubscribe link in the body. Process unsubscribes promptly.
- DKIM keys of at least 1024 bits; 2048 bits recommended.

Example DNS records (illustrative domain and selector):

```
example.com.                    TXT "v=spf1 include:_spf.mailer.example.net -all"
s1._domainkey.example.com.      TXT "v=DKIM1; k=rsa; p=<public key>"
_dmarc.example.com.             TXT "v=DMARC1; p=none; rua=mailto:dmarc-reports@example.com"
```

Move DMARC from `p=none` to `quarantine` and then `reject` only after reports show all legitimate sources pass and align.

List hygiene: send only to people who opted in or otherwise may lawfully be contacted (jurisdiction-specific; confirm locally); never buy lists; remove hard bounces immediately; suppress long-term non-engagers; sunset gradually; use double opt-in where abuse or typo risk is high.

## 6. Paid launch QA checklist

| Area | Check |
|---|---|
| Objective | Campaign objective and optimisation event match the plan |
| Tracking | Conversion fires once per action with correct value and currency; deduplication between browser and server events; consent states respected; test conversion recorded and removed |
| Tagging | Every destination URL carries the governed campaign parameters; values validated |
| Landing | Page loads quickly on mobile, matches the ad promise, is indexable or intentionally not, has accessible forms |
| Targeting | Locations, languages, audiences and exclusions (customers, unsubscribed, employees) correct |
| Budget | Daily and lifetime budgets, caps and schedule correct; currency and time zone checked |
| Creative | Claims substantiated and approved; advertising identifiable; required disclosures present; correct sizes; alt text where supported |
| Brand safety | Placement exclusions and suitability settings applied |
| Approvals | Sign-offs recorded for spend, claims and legal review where triggered |
| Monitoring | Alerts for spend anomalies, disapprovals and zero conversions in the first 24-48 hours |
