# Metrics need definitions

## A. Principle definition

**Definition:** A number may be used to make, justify or monitor a decision only when its meaning is written down and stable: what is counted, over which population, in which unit and grain, across which time window and time zone, from which authoritative source, under whose ownership and with which known limitations. When the meaning has to change, the change is versioned, explained and applied to comparative periods so that the trend a reader sees reflects the world rather than an edit to a formula.

**Requires:**
- A written specification for every decision metric: name, purpose, numerator, denominator, inclusions and exclusions, unit, grain, window, time zone, currency and conversion basis, attribution rule, source system and refresh cadence.
- A named owner who can approve changes and answer questions about the metric.
- Lineage from the published figure back to the system of record, with a reconciliation to an authoritative total wherever one exists.
- A version number and change log; redefinitions restate or clearly break the historical series.
- Known limitations recorded next to the figure: sampling, late-arriving data, estimation, manual adjustments and coverage gaps.
- One canonical implementation of the calculation that every dashboard and report reuses.

**Prohibits or discourages:**
- Two teams presenting differently computed figures under the same label in the same forum.
- Quietly changing a filter, cohort rule or attribution model and presenting the new series as continuous with the old.
- Labels that promise more than the formula delivers, such as "active users" for anyone who received a push notification.
- Targets, bonuses, service credits or covenants tied to a figure that has no written definition.
- Copying a formula into a spreadsheet or notebook where it can drift from the governed version.

**Boundaries:** This principle governs what a figure means and whether it keeps meaning the same thing. Whether a well-defined metric is the right one to pursue is decided under [Outcomes over output](outcomes-over-output.md), how people react to being measured by it is covered by [Incentives shape behavior](incentives-shape-behavior.md), and whether the decision that uses it weighs the evidence properly is governed by [Evidence over intuition](evidence-over-intuition.md).

**Does not mean:**
- Every exploratory query needs a governance ticket; ad hoc analysis may proceed with its assumptions stated until its output starts informing recurring or material decisions.
- Definitions are frozen forever; they can and should evolve, provided the change is visible and comparatives are handled.
- A precise definition makes a metric true; a perfectly specified count of the wrong thing is still the wrong thing.
- Only finance figures need this care; operational, product, people, model-evaluation and service-level numbers need it equally.

## B. Rationale and foundations

Most metric disputes are not arguments about reality. They are two people holding different formulas under one name. Revenue recognized versus billed, users active in a calendar month versus a rolling thirty days, tickets resolved versus tickets closed including duplicates, latency measured at the load balancer versus in the browser: each pair can move in opposite directions while both are "correct". A decision made on an undefined figure inherits whichever definition happened to be in the query that produced it.

Mature reporting regimes already encode this lesson. The ESMA guidelines on alternative performance measures expect issuers to disclose definitions, use labels that reflect the basis of calculation, reconcile the measure to the nearest line in the financial statements, show comparatives, and keep definitions consistent over time, explaining and restating when a measure is redefined. Reliability engineering reaches the same conclusion from a different direction: the SRE book recommends standard templates for service indicators that pin down aggregation interval, the scope being aggregated, measurement frequency, which requests count and where the data is collected, and it warns that averages can conceal long tails. Telemetry conventions such as OpenTelemetry's exist so that the same attribute and unit mean the same thing across services. Financial reporting frameworks treat comparability and consistency as qualities that make information useful.

Short-term risks of ignoring the principle include meetings spent reconciling numbers instead of deciding, launch or rollback calls made on a figure that excluded the affected segment, incorrect customer credits under a service agreement, and bonuses paid on a definition that was changed mid-period. Long-term risks are worse: trend lines become untrustworthy because nobody knows which breaks are real, institutional memory about why a figure looks odd leaves with the analyst who built it, manipulation hides in definitional edits rather than in the data, and external statements built on internal metrics expose the organization to regulatory and legal challenge when the basis cannot be shown.

## C. Scope and applicability

**Applies:** Executive and board dashboards; financial and non-GAAP or alternative performance measures; sales, marketing and revenue operations metrics such as pipeline, conversion, CAC and churn; product analytics and experiment success metrics; service-level indicators and objectives in contracts; people metrics such as attrition and time to hire; model and agent evaluation scores; operational KPIs in supply chain, support and manufacturing; and any metric embedded in targets, compensation, covenants or regulatory submissions.

**Does not apply:** Throwaway exploratory analysis whose result is not shared as a basis for action; one-off calculations inside a single technical investigation where the formula sits beside the result; and raw telemetry that no person or automated rule uses to decide anything.

**High-risk contexts:** Figures published to investors, regulators or customers; metrics that drive pay, promotion or supplier penalties; service credits and contractual thresholds; safety, quality or clinical indicators; fairness and performance metrics for AI systems deployed to make or support decisions about people; and metrics used to trigger automated actions such as scaling, fraud holds or credit limits.

**Requires qualified human judgment:**
- Choosing between defensible alternatives, such as gross versus net revenue retention or recognized versus booked revenue, where the choice changes the story.
- Deciding whether a redefinition is material enough to restate history or to break the series.
- Metrics that involve personal data or individual performance, where privacy, employment and equality law constrain collection and use.
- Accounting and disclosure questions, which need finance and legal review rather than an analyst's preference.

## D. Preconditions and required context

- The decision or recurring process the metric serves, because the same word can legitimately need different definitions for different decisions.
- Access to the system of record and knowledge of its quirks: late-arriving events, soft deletes, test accounts, currency tables, time-zone handling and backfills.
- An identified business owner and a technical steward for the calculation.
- A place to store the specification, its version history and the canonical query or semantic-layer model, such as a metrics catalog, data contract or controlled document.
- Agreement on the authoritative totals the metric must reconcile to, such as the general ledger, billing system or incident tracker.
- Knowledge of where the metric is already consumed, so that a change can be communicated to every downstream user.

## E. Decision framework

1. State the decision or process the metric supports and the question it must answer; reject metrics that have no consumer.
2. Search for an existing governed definition before creating one; if one exists and fits, reuse it by reference rather than re-implementing it.
3. Write the specification: numerator, denominator, inclusions and exclusions, unit, grain, window and time zone, currency basis, attribution rule, source, refresh cadence and owner.
4. Implement the calculation once in the canonical layer and trace its lineage from the published figure to source tables or documents.
5. Reconcile the output to an authoritative total for at least one closed period and explain every material reconciling item.
6. Probe the definition with edge cases: refunds, cancellations, duplicates, test data, partial periods, daylight-saving transitions, currency swings, reorganizations and null attributes.
7. Record limitations, data-quality checks and freshness expectations next to the figure wherever it is displayed.
8. Publish under a label that matches the formula and version the specification.
9. For any change, assess impact on history and on consumers, decide between restating comparatives and breaking the series with an annotation, obtain owner approval and announce the change before it takes effect.
10. Review the definition on a schedule and when the business model, products or source systems change.

| Situation | Required handling | Common trap |
| --- | --- | --- |
| Two teams report different values for one label | Compare specifications line by line, pick or create one governed definition, rename the other | Averaging the two or letting the more senior team win without writing anything down |
| Source system migration | Run old and new pipelines in parallel and reconcile before switching | Switching on a date and treating the step change as performance |
| Business wants to change a target metric mid-period | Freeze the definition for the current period, apply the new one from the next with restated comparatives | Editing the formula so the current period hits target |
| Metric used in a contract or SLA | Definition, exclusions and measurement point copied into the contract and owned jointly | Relying on an internal dashboard definition the customer never agreed |
| Exploratory figure starts appearing in leadership decks | Promote it through specification, reconciliation and ownership before the next use | Letting a notebook become the system of record |
| AI evaluation score used for release decisions | Fix the dataset version, grader, prompt template, sampling settings and aggregation | Comparing scores produced with different datasets or graders |

**Escalate when:** a figure is going into external reporting, a contract, a regulatory submission or compensation; owners disagree on a definition that changes a material decision; a redefinition would alter previously reported figures; reconciliation leaves unexplained differences above the agreed tolerance; or calculating the metric would require personal data beyond what the purpose justifies.

**Record:** the specification and version, owner and steward, canonical implementation reference, lineage, reconciliation result and tolerance, edge-case decisions, limitations, consumers, change log with rationale and approval, and the treatment of comparatives for each change.

## F. Implementation and execution guidance

- **Responsibilities:** The business owner decides what the metric should mean and approves changes. The data steward or analytics engineer implements the canonical calculation, maintains lineage and runs reconciliations. Finance owns any figure that ties to the ledger or leaves the organization. Consumers are responsible for using the governed version rather than re-deriving it.
- **Documentation:** Keep a metric specification per governed metric in a catalog or semantic layer, with a short plain-language description, the formal definition, worked examples of inclusions and exclusions, a version history and links to every dashboard and report that shows it. Display the version and last refresh time on dashboards.
- **Review and approval:** New decision metrics and all redefinitions pass a review that checks the specification against the source data, runs the edge cases and confirms reconciliation. Changes to metrics used externally, contractually or for pay need sign-off from finance, legal or HR as relevant, in addition to the owner.
- **Monitoring:** Automate freshness, volume, null-rate and reconciliation checks, alert the steward when a figure breaks its expected relationship with the authoritative total, and detect duplicate definitions by scanning queries and dashboards for re-implemented logic.
- **Agent execution:** An AI agent asked for a figure first looks for the governed definition and uses it; if none exists, it states the definition it applied, the source, the window and the exclusions alongside the answer, and flags that the figure is not governed. It never changes a shared metric definition without the owner's approval.
- **Change communication:** Announce redefinitions before they take effect, show old and new values side by side for at least one overlap period, and annotate charts at the break point.

## G. Real-world examples

**Correct application:** A subscription software company reports net revenue retention to its board. Finance and revenue operations write a single specification covering which customers enter the cohort, treatment of currency, contraction, churn and reactivation, and the twelve-month window. The figure reconciles to billing within an agreed tolerance, and when usage-based pricing is introduced the definition change is approved, restated for eight quarters and annotated.

**Incorrect application:** A product team celebrates a twenty percent rise in weekly active users after a release. Nobody noticed that the release also began counting background sync events as activity. Support volume and revenue were flat. The team had not versioned the event definition, so leadership reallocated budget toward the feature on the strength of a number that had changed meaning rather than behavior.

**Borderline situation:** A hospital operations analyst builds a quick estimate of bed-turnaround time from a week of porter logs to decide whether to trial a new cleaning rota. The figure is rough and undocumented. Using it to choose a reversible two-week trial is acceptable if its assumptions are written next to it; reusing it later in a quarterly performance report would require a proper specification first.

**High-risk situation:** An issuer plans to present "adjusted EBITDA" in an investor presentation and in a bond prospectus. The definition excludes items that recur every year. Because the measure is public and regulated, finance, legal and the audit committee review the definition, label it to reflect its basis, reconcile it to the statutory line item, provide comparatives and remove the recurring items from the adjustments.

**Conflicting principles:** During a fast-moving fraud spike, the risk team wants to block transactions using a new "suspicious velocity" score the same day. [Prefer reversible decisions under uncertainty](reversible-decisions.md) supports acting now with a bounded, reversible rule. The team deploys the rule with a provisional written definition and a review date, then formalizes the definition, thresholds and false-positive measurement before the rule becomes permanent.

**Harmful mechanical application:** A people-analytics function, told that every metric needs a definition, halts an urgent internal survey on workplace safety concerns until a full metric catalog entry, lineage diagram and quarterly review schedule exist. The delay suppresses an early warning. A short written description of the question, population and response handling would have met the purpose without blocking the signal.

## H. Trade-offs and limitations

**Benefits:** Meetings spend their time on decisions rather than on reconciling numbers. Trends survive staff turnover and system migrations. Manipulation through quiet redefinition becomes visible. External statements can be supported with a definition and a reconciliation. Automated actions triggered by metrics behave predictably.

**Costs:** Writing and maintaining specifications, lineage and reconciliations takes analyst and finance time. Semantic layers and catalogs need tooling and discipline. Restating history can be expensive and occasionally embarrassing. Governance can slow the adoption of a new measure that the business genuinely needs quickly.

**Overapplication:** Requiring catalog entries for every exploratory query; refusing to act on a provisional figure when a reversible decision is needed now; freezing a definition that no longer reflects the business model because changing it is administratively painful; or enforcing one company-wide definition where different decisions genuinely need different measures, instead of giving them distinct names.

**Justified exceptions:** Time-boxed exploration and incident response may use provisional figures with stated assumptions. A pilot or experiment may define a metric for its own duration without full catalog promotion, provided the definition is recorded before results are read. Legacy metrics being retired may keep their existing definition until the retirement date rather than being re-specified.

**Exception approval and record:** The metric owner approves use of a provisional or unreconciled figure for a specific decision, with the definition as used, the known gaps, the decision it informs and the date by which it must be governed or retired. Exceptions never cover figures going into external reporting, contracts or pay.

## I. Failure modes

### Failure mode: Same label, different formulas
- **Description:** Multiple teams publish a metric under one name with different filters, windows or sources.
- **Root cause:** No canonical implementation; each dashboard re-derives the figure from raw tables.
- **Warning signs:** Recurring "which number is right?" discussions; slides with footnotes explaining why figures differ; analysts maintaining personal translation tables.
- **Consequences:** Decisions depend on which deck reached the room first, and trust in all reporting declines.
- **Prevention:** One governed definition per label, reused by reference through a semantic layer or shared model; distinct names for legitimately different measures.
- **Detection:** Periodic comparison of the same label across dashboards; query scans for duplicated logic.
- **Recovery:** Publish the canonical definition, rename or retire the variants, and annotate past decisions that relied on the discrepant figure where the difference was material.

### Failure mode: Silent redefinition
- **Description:** A filter, event mapping, cohort rule or attribution model changes without a version or announcement, creating a step change that is read as real performance.
- **Root cause:** Definitions live in code or spreadsheets without change control; pressure to meet a target.
- **Warning signs:** Abrupt shifts aligned with deployments or pipeline changes; improvements that other indicators do not corroborate.
- **Consequences:** Wrong investment or rollback decisions, incorrect incentive payouts and, for external figures, potential misstatement.
- **Prevention:** Version definitions, require owner approval for changes, annotate charts and run old and new calculations in parallel across the switch.
- **Detection:** Change detection on metric code and on relationships with authoritative totals; anomaly review that checks deployment and pipeline logs before accepting a shift as real.
- **Recovery:** Restate comparatives or break the series visibly, revisit decisions taken during the affected period and correct any payouts or disclosures.

### Failure mode: Unreconciled figure treated as authoritative
- **Description:** A derived metric is used as fact even though it does not tie back to the system of record.
- **Root cause:** Reconciliation is seen as a finance-only activity; pipelines lose or duplicate records unnoticed.
- **Warning signs:** No documented tolerance; totals that differ from the ledger, billing system or ticket tool without explanation.
- **Consequences:** Plans, forecasts and customer communications built on numbers that do not match the books or the operational record.
- **Prevention:** Define the authoritative total and tolerance for each governed metric and reconcile every closed period.
- **Detection:** Automated reconciliation checks with alerts when differences exceed tolerance.
- **Recovery:** Stop publishing until the difference is explained, fix the pipeline, and reissue affected reports with a correction note.

### Failure mode: Precise definition of a misleading label
- **Description:** The formula is documented but the name suggests something broader or more favorable than it measures.
- **Root cause:** Labels chosen for persuasion rather than description.
- **Warning signs:** Readers repeatedly surprised by exclusions; words such as "guaranteed", "organic" or "active" that the formula does not support.
- **Consequences:** Audiences draw conclusions the data cannot support; in public reporting this can be misleading disclosure.
- **Prevention:** Review labels against the formula during approval and prefer descriptive names over flattering ones.
- **Detection:** Reader feedback and review of how the metric is paraphrased in decks and press material.
- **Recovery:** Rename, explain the change and correct statements that relied on the misleading label.

## J. Verification and acceptance

- Could a competent analyst who has never met the owner recompute the figure from the specification alone and get the same answer?
- Does the specification name the numerator, denominator, exclusions, unit, grain, window, time zone, currency basis, attribution and source?
- Does the figure reconcile to an authoritative total for a closed period, within a stated tolerance?
- Are edge cases such as refunds, duplicates, test data and partial periods explicitly decided?
- Is there exactly one implementation behind every display of this label?
- If the definition changed, were comparatives restated or the break annotated, and was the change approved and announced?
- Does the label describe what the formula measures without overstating it?

**Evidence required:** the versioned specification, owner and steward names, canonical implementation reference, lineage trace, reconciliation output and tolerance, edge-case decisions, list of consumers, and the change log with approvals.

**Accept when:**
- An independent recomputation from the specification matches the published value.
- Reconciliation to the authoritative source is within tolerance with explained items.
- Limitations and freshness are visible where the figure is shown.
- Any redefinition has an approval, an announcement and a treatment of history.

**Reject when:**
- The figure depends on undocumented filters or on one analyst's memory.
- Two live implementations of the same label disagree.
- A definition changed and the series is presented as continuous.
- A figure destined for external, contractual or pay use has not been reviewed by the relevant finance, legal or HR function.

## K. Metrics and indicators

- **Governed decision-metric share:** proportion of metrics shown in executive, board or contractual reporting that have a current specification, a named owner and a passing reconciliation. Measure by auditing the report inventory each quarter.
  **Misuse risk:** Catalog entries can be created as empty shells to raise the share; sample entries and check that they allow recomputation.
- **Definition conflict count:** number of labels with more than one live implementation producing materially different values. Measure with query and dashboard scans plus reports from analysts.
  **Misuse risk:** Conflicts can be hidden by renaming one variant without telling consumers; pair the count with consumer communication records.
- **Unannounced change rate:** share of metric-definition changes in the period that reached production without a version increment and announcement. Measure by comparing metric code history with the change log.
  **Misuse risk:** Teams may bundle many changes into one announced release to keep the rate low; review the size and clarity of announced changes too.

**Limitations:** These indicators check that definitions exist and are controlled, not that the chosen metric is the right one or that the underlying data is accurate. Reconciliation can only be as good as the authoritative source. Some important quantities, such as customer trust or safety culture, resist precise definition and should be reported with their uncertainty rather than forced into false precision.

## L. Relationships with other principles

- [Measure before optimizing](measure-before-optimizing.md) depends on unambiguous percentiles, windows and units in its objectives; this principle supplies them.
- [Outcomes over output](outcomes-over-output.md) chooses which result to pursue; this principle makes sure the measure of that result is stable enough to check after delivery.
- [Incentives shape behavior](incentives-shape-behavior.md) warns that measured people adapt; loose definitions are the cheapest place for that adaptation to happen.
- [Evidence over intuition](evidence-over-intuition.md) requires decisions to rest on evidence; a figure with no definition is weak evidence however precise it looks.
- [Evidence before claims](evidence-before-claims.md) governs external statements that quote internal metrics.
- [Unit economics before scale](unit-economics-before-scale.md) relies on fixed definitions of revenue, cost and customer per unit.
- [Privacy by minimization](privacy-by-minimization.md) limits how much personal data a metric's grain and lineage may require.
- [Prefer reversible decisions under uncertainty](reversible-decisions.md) allows action on provisional figures when waiting would cause more harm.

**Precedence:**
1. Legal, regulatory and accounting requirements for a reported measure override internal preferences about its definition.
2. Privacy and employment obligations constrain the grain and data a metric may use, even if a finer definition would be more precise.
3. For external, contractual and pay-linked figures, definition and reconciliation are gates; no exception allows a provisional figure there.
4. For internal reversible decisions under time pressure, a provisional definition written next to the figure is sufficient, and governance follows before reuse.
5. When a well-defined metric conflicts with the outcome it is meant to represent, the outcome question under Outcomes over output is settled first, then the metric is redefined or replaced under this principle.

## M. Related E2 knowledge

- Skills: [data-analytics](../skills/data-analytics/SKILL.md), [data-quality-engineering](../skills/data-quality-engineering/SKILL.md), [financial-planning-analysis](../skills/financial-planning-analysis/SKILL.md), [service-level-management](../skills/service-level-management/SKILL.md), [revenue-operations](../skills/revenue-operations/SKILL.md), [observability-engineering](../skills/observability-engineering/SKILL.md), [statistical-analysis](../skills/statistical-analysis/SKILL.md).
- Skill references: [metric definitions and validation](../skills/data-analytics/references/metric-definitions-and-validation.md); [data contracts and schema evolution](../skills/data-quality-engineering/references/data-contracts-and-schema-evolution.md); [service metric calculations](../skills/service-level-management/references/service-metric-calculations.md); [revenue data model and metrics](../skills/revenue-operations/references/revenue-data-model-and-metrics.md); [telemetry design](../skills/observability-engineering/references/telemetry-design.md).
- Workflows: [data-to-decision](../workflows/data-to-decision.json) for taking governed figures into decisions; [record-to-report](../workflows/record-to-report.json) for reconciliation to the ledger and reported measures; [strategy-to-execution](../workflows/strategy-to-execution.json) for targets and scorecards.
- Sectors: [banking and financial services](../sectors/banking-financial-services/README.md) for regulated performance measures; [software and SaaS](../sectors/software-saas/README.md) for recurring-revenue and usage metrics.
- Scenarios: `PRN-metrics-need-definitions-01`, `PRN-metrics-need-definitions-02`, `PRN-metrics-need-definitions-03`.

## N. Evidence and references

- **professional-guidance** (source: esma-apm-guidelines) - Alternative performance measures should be defined, given labels that reflect their basis, reconciled to the most directly reconcilable financial-statement item, shown with comparatives and kept consistent over time, with explanation and restated comparatives on redefinition - Addressed to issuers and prospectus preparers in the EU; E2 extends the same discipline to internal metrics by analogy, not by legal requirement.
- **professional-guidance** (source: google-sre-book) - Standard templates for service indicators fix aggregation interval, aggregation scope, measurement frequency, included requests and collection point, and percentiles reveal tails that averages hide - Written for service reliability; the template idea transfers, the specific fields do not cover business metrics.
- **normative-standard** (source: otel-semconv) - Shared names, attributes and units for telemetry so that the same signal means the same thing across services and tools - Applies to telemetry data only and evolves with stability levels; it does not define business metrics.
- **normative-standard** (source: ifrs-conceptual-framework) - Comparability and consistency as qualities that make financial information useful across periods and entities - A financial reporting framework; applying it to operational metrics is E2's analogy.
- **professional-guidance** (source: nist-sematech-handbook) - Characterizing measurement processes, including bias and variability, before relying on measured values - Statistical guidance for physical and process measurement; metric ownership and labelling are outside its scope.
- **e2-recommendation** - The specification fields, the ten-step procedure, the situation table, the precedence rules, the exception policy and the governance indicators are E2's own synthesis; outside regulated reporting they are recommendations, not external requirements.
