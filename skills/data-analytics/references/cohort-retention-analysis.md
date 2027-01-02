# Cohort retention and churn analysis

How to define, read and act on cohort retention. SQL for building cohort tables is in [SQL analytical patterns](sql-analytical-patterns.md); NRR and LTV arithmetic for customer portfolios belongs to `customer-success`; payback and financial modelling to `financial-planning-analysis`; significance testing to `statistical-analysis`. Last reviewed 2027-01.

## 1. Definitions first
Every cohort chart or table states:
- **Cohort key:** the event that places a user or account in a cohort (signup, first purchase, activation) and the cohort period (week, month).
- **Retention event:** what counts as retained (any login, a core action, an active paid subscription) and the measurement period.
- **Retention method** (section 2).
- **Cohort sizes:** the number in each cohort at period zero, shown next to the curve or as a column; flag cohorts below a minimum size as unstable.
- **Maturity:** which cells are incomplete because the period has not ended; leave them blank, never as zero.

## 2. Classic, unbounded and range retention
| Method | Counts a user as retained in period N if | Strength | Bias |
|---|---|---|---|
| Classic (N-day or N-period) | Active in exactly period N | Precise, comparable across cohorts | Noisy for infrequent-use products |
| Unbounded (rolling, "on or after") | Active in period N or any later period | Smooth; suits irregular usage | Recency bias: recent cohorts have had less time to come back, and earlier values rise when users return later, so numbers change retrospectively |
| Range (bracket) | Active at any time within a defined range (for example days 7 to 13) | Matches natural usage cycles | Results depend on bracket choice; state it |

Choose the method to match the natural usage frequency of the product; keep it fixed across reports and state it in the chart title or caption.

## 3. Voluntary versus involuntary churn
- Split churn into **voluntary** (customer cancels or does not renew) and **involuntary** (payment failure: expired card, declined charge, failed renewal) using billing-system reason codes, not inference from activity.
- Report both rates separately and in total; a rise in total churn driven by involuntary loss is a billing-recovery problem (retry schedules, card updaters, dunning messages), routed to billing or finance owners, not a product problem.
- Track recovered involuntary churn (payment fixed within the grace period) so recovered accounts are not counted as churned and resurrected.

## 4. Reading curves
**Curve-shape verdicts:**
- **Plateau (flattening):** retention declines then levels off; a retained core exists. The product has found repeat value for some segment.
- **Continuous decay:** retention keeps falling towards zero; no durable core. Acquisition cannot compensate; investigate value delivery before scaling spend.
- **Smile:** retention dips then rises as users return (reactivation, seasonal or network effects); verify it is not an artefact (section 6).

**Reading directions in a cohort table:**
- **Along a row:** how one cohort decays over time.
- **Down a column:** how the same age (for example month 3) compares across successive cohorts. Improving columns mean newer cohorts retain better; worsening columns signal cohort-quality drift (channel mix, pricing, onboarding changes). Check column trends before declaring product improvement from aggregate retention, which is mixed by cohort age.

## 5. LTV and activation correlates
- Use the simple lifetime-value shortcut (margin per period divided by churn rate) **only** when the curve has flattened to a stable plateau; otherwise compute contribution over a fixed horizon (for example 12 or 24 months) from the observed curve and state the horizon.
- **Activation correlates:** compare retention of users who did a candidate early action against those who did not. Report both **lift** (retention difference) and **coverage** (share of users who did the action), since a large lift on a tiny share rarely moves the total. Label findings correlational; selection bias is likely (motivated users do more of everything). Route promising correlates to a controlled experiment before claiming causality.

## 6. Resurrection and schema checks
Before reporting resurrected (reactivated) users or a smile curve, check for event-schema and tracking changes in the period: new or renamed events, changed identity stitching, backfills, SDK upgrades or bot filtering changes. A tracking change can "resurrect" users who were never gone. Annotate any change on the chart.

## 7. Symptom-to-lever matrix
| Symptom | Likely lever | Owner to route to |
|---|---|---|
| Early-period drop (first days or first period) | Onboarding, activation, time to first value | Product, growth |
| Continuous decay with no plateau | Core value, product-market fit in the segment | Product, research |
| Newer cohorts worse down columns | Acquisition channel mix, targeting, pricing or offer changes | Marketing, sales |
| Involuntary churn rising | Payment retries, card updater, dunning | Billing, finance |
| Churn spikes at renewal or contract end | Value realisation, renewal process, pricing | Customer success |
| Decline after a release | Regression or removed capability | Engineering, product |

## 8. Acceptance checks
- Definitions, method and cohort sizes stated on every cohort chart; immature cells blank.
- Voluntary and involuntary churn reported separately.
- Curve-shape verdict and column-down reading documented.
- LTV shortcut used only on a plateau; otherwise fixed-horizon contribution with horizon stated.
- Activation correlates report lift and coverage and are labelled correlational.
- Event-schema changes checked before resurrection is reported.
