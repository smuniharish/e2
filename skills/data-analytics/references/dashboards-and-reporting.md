# Dashboards, recurring reports and self-service BI

Operating patterns for dashboards and scheduled reports: choosing between them, laying them out so every element serves a decision, securing them, governing self-service content, distributing and refreshing them, and showing live data honestly. Tool-neutral; map each practice onto your BI platform's features and verify them there. Last reviewed 2027-01.

## 1. Report or dashboard?
| Need | Prefer | Why |
|---|---|---|
| Monitor a small set of indicators continuously and react to exceptions | Dashboard | Glanceable state, thresholds and drill-down |
| Periodic review with narrative, causes and actions | Recurring report | Fixed structure, commentary, accountability across periods |
| Record of fact for audit, finance or regulators | Paginated or fixed-format report | Reproducible snapshot with definitions and sign-off |
| One-off question | Analysis memo or notebook | Avoid leaving orphan dashboards behind |
| Row-level lists for operational follow-up (accounts to call) | Operational report or export from the system of record | Dashboards are poor work queues |

**Should:** Before building either, name the audience, the decisions it supports, the owner and the review cadence; retire requests that cannot name them.

## 2. Dashboard layout specification
Structure each view top to bottom:
1. **Health strip:** 3 to 7 headline indicators, each with current value, comparison baseline (target, prior period, same period last year) and status colour.
2. **Trends:** the headline indicators over time with annotation of definition changes, incidents and launches.
3. **Drivers and diagnostics:** the inputs that explain movement (segments, funnel steps, leading indicators), ordered along the metric hierarchy (North Star or outcome, then drivers, then diagnostics).
4. **Detail on demand:** tables and drill-downs, not on the landing view.

Per-audience views: executives get the health strip and trends; operating teams get drivers and drill-downs; do not serve both with one crowded page.

**Tile register.** **Should:** Keep a register in which every tile maps to the decision it informs, the metric definition in the metrics layer, the owner who acts on it and the first-response action when it breaches a threshold; remove tiles that have no decision or owner.

| Tile | Metric (definition link) | Decision supported | Owner | Amber / red threshold | First-response action |
|---|---|---|---|---|---|

**Chart-type anti-patterns:** pie or donut charts with many slices, 3D effects, dual axes that imply a false relationship, gauges that waste space, stacked areas for comparing non-bottom series, truncated bar axes, rainbow colour scales for ordered data. Chart choice guidance is in [Metric definitions, validation and inference traps](metric-definitions-and-validation.md).

### Leading and lagging indicators
- Classify each metric: a **lagging** indicator records an outcome (revenue, churn); a **leading** indicator moves earlier and plausibly predicts it (activation, pipeline created).
- Test the classification: does the leading metric historically move before the outcome, in the same direction, with a lag you can state? Record the evidence; otherwise label it "assumed leading".
- Every outcome metric on a dashboard should have at least one leading input shown with it.
- Re-validate leading indicators periodically (for example yearly or after a business-model change); relationships decay.

### Thresholds and alerts
- Set a baseline period before setting targets; targets without a baseline are guesses.
- Define amber and red thresholds with a named owner and first-response action for each.
- Use volume-aware bands: small denominators swing widely, so widen bands or suppress status below a minimum count.
- Compare with the same season (same weekday, same month last year) where seasonality exists.
- Alert on denominators too: a ratio can look healthy while its volume collapses.
- Cap the number of alerting tiles; if everything alerts, nothing does.

### Drill-down design
- Drill paths follow the metric hierarchy and dimensional model (region to country to store; month to week to day), with the path visible as breadcrumbs.
- Keep filters and definitions consistent across levels; totals at each level must reconcile with the parent.
- Preserve context (filters, time window) when drilling and provide a clear way back.
- Stop drill-downs at a grain the audience is permitted to see (see section 4).

## 3. Recurring-report operating pattern
1. **Frozen, versioned template.** Sections, metrics, definitions, comparison periods and chart types are fixed and versioned; changes happen between cycles with a change note, never silently mid-cycle.
2. **Standard sections:** summary of what changed and why; metric table with definitions and change notes; anomalies with cause status; follow-up of actions from the prior period (done, in progress, dropped with reason); new actions with owners and dates.
3. **Cause confidence labels** for every anomaly: **Confirmed** (evidence verified), **Likely** (consistent evidence, not verified), **Investigating** (unknown; owner and next check named).
4. **Percent and absolute together.** Pair every percentage change with the absolute values and base, especially on small bases ("+50% (4 to 6 accounts)").
5. **Definition changes.** Annotate breaks in series and restate prior periods where possible; otherwise mark the discontinuity.
6. **Metric hierarchy.** Present the outcome first, then drivers, then diagnostics, so readers see why the outcome moved.
7. **Standing metrics review agenda:** actions from last review; outcome movement; driver movement; threshold breaches and responses; definition or data-quality changes; metrics to add, change or retire; next review date.

## 4. Report security: row- and field-level restriction
- Inherit access from the source permission model wherever the platform allows (identity-based row filters mapped to the same entitlements as the source system), rather than re-creating permissions by hand in each report.
- **Row-level:** filter rows by the viewer's entitlements (region, account team, cost centre). **Field-level:** hide or mask sensitive columns (personal data, salary, margin) and exclude them from exports and underlying-data views.
- Check every path that can leak restricted data: exports, subscriptions and emailed snapshots, cached extracts, drill-through to detail, tooltips, "view underlying data", embedded links and API access.
- Aggregates can disclose individuals; suppress or bucket small cells where needed (coordinate with `privacy-engineering`).
- **Should:** Test restrictions by signing in as, or impersonating, representative restricted users and confirming that excluded rows and fields are not visible in views, drill-downs, exports or subscriptions; record the test with date and accounts used, and repeat after model or permission changes.

## 5. Self-service governance: certified versus ad-hoc
| Attribute | Certified content | Ad-hoc content |
|---|---|---|
| Data source | Governed metrics layer or certified datasets only | Any permitted source, including personal uploads |
| Ownership | Named business owner and technical owner | Creator |
| Review | Definition, logic and security reviewed before certification; re-reviewed on change | None required; clearly labelled uncertified |
| Use | Decisions, external reporting, executive packs | Exploration and local use |
| Retirement | Reviewed on a schedule; archived when unused or superseded | Auto-archived after a period of no views, with notice |

Rules:
- Metric definitions live in the metrics or semantic layer; certified reports may not redefine them locally.
- Promote ad-hoc content to certified only through review.
- Label certification status visibly on every report.
- Track usage and retire content that nobody opens; duplication across reports is a governance smell.

## 6. Distribution, refresh and caching
| Option | Freshness | Load on source | Use when |
|---|---|---|---|
| Live query (direct) | Current | High, per view | Small data, operational monitoring, strong source performance |
| Scheduled extract or import | As of last refresh | Concentrated at refresh | Most analytical dashboards |
| Materialised views or aggregates in the warehouse | As of last build | Low at view time | Large data, many viewers, stable queries |
| Result cache | Up to cache lifetime | Low | Repeated identical queries |

- State the data-as-of time on every view and in every distributed report.
- Align refresh schedules with upstream pipeline completion; trigger on completion where the platform allows rather than on a clock guess.
- Scheduled distribution (email, chat, file drop) must respect row and field restrictions for each recipient; prefer links to the governed view over attachments that escape access control.
- Set export controls (who may export, row limits, watermarking) in line with data classification.
- **Verification:** after each refresh, check row counts and key totals against the source, the as-of timestamp and the refresh status; alert the owner on failure rather than silently showing stale data.

## 7. Live and real-time displays
- **Distinct states:** show **live** (data arriving on cadence), **delayed** (late but arriving), **stale** (no update beyond the expected interval; show last-known-good value with its timestamp, visually de-emphasised) and **offline or error** (source unreachable). Never present a stale value as current.
- **Update-cadence labelling:** state how often each view updates and the time of the last update.
- **Bounded buffers:** keep a fixed-size ring buffer of points per series; downsample older data (for example min, max and mean per bucket so spikes survive) rather than growing memory or dropping extremes.
- **Interaction:** brush-and-link across charts for investigation; pause-on-interaction so live updates do not move what a user is inspecting.
- **Focal path:** the default view answers the primary monitoring question (is the system healthy, and if not, where?) without any interaction. Review check: a new viewer can state the answer from a static screenshot.
- Operational alerting and incident dashboards for systems belong to `observability-engineering`.

## 8. Accessibility
Chart and dashboard accessibility (contrast, colour not used alone, keyboard access, text alternatives and a non-visual path to the key insight) follows `accessibility-engineering`; apply it rather than re-specifying it here.

## 9. Acceptance checks
- Report-versus-dashboard choice recorded with audience, decision, owner and cadence.
- Tile register complete: every tile has a definition link, decision, owner, thresholds and first-response action.
- Recurring report uses a versioned template, follows up prior actions and labels anomaly causes.
- Row- and field-level restrictions tested as restricted users across views, exports and subscriptions.
- Certification status visible; certified content uses the metrics layer.
- Data-as-of shown; refresh verified against source totals; live displays distinguish live, delayed, stale and offline.
