# Operability is part of design

## A. Principle definition

**Definition:** A system, service or process is not designed until the way it will be deployed, observed, supported, changed, recovered and owned in production has been designed too, with the same care as its functional behavior.

**Requires:** A named owning team and support path; telemetry that answers operators' questions about user impact; repeatable, automated deployment with a tested way back; runbooks for expected interventions; capacity and cost awareness; and an explicit handover into operation with acceptance criteria.

**Prohibits or discourages:** "Throw it over the wall" handovers; manual, undocumented deployment steps; features launched without alerts on their failure; logs that cannot be correlated to a request or a customer case; operational knowledge held by one person; and designs that require production access for routine diagnosis.

**Boundaries:** The principle covers what operators, support staff and on-call engineers need to run the thing safely over its life. Reliability targets themselves come from business needs; detailed incident handling, release mechanics and telemetry pipelines belong to their specialist disciplines. It applies to business processes and agent systems as much as to software services.

**Does not mean:** Every service needs a dedicated operations team, a 24x7 rotation, full distributed tracing or a large dashboard estate. Operability should be proportionate to criticality, and a small internal tool can be operable with a README, one health signal and a named owner.

## B. Rationale and foundations

Most of a system's cost and risk accrues after launch. Production is where configuration drifts, dependencies change, load grows, people leave and incidents happen. If the design ignores those conditions, the organization pays for them repeatedly through slow diagnosis, risky manual changes and on-call fatigue. Published reliability practice from large operators frames this as engaging operational expertise early, defining objectives and alerts before general availability, and reviewing readiness before full traffic; cloud architecture frameworks make operational excellence a pillar of design rather than an afterthought.

In the short term, skipping operability produces familiar symptoms. A launch goes well until the first incident, when nobody can tell which customers are affected, the deployment cannot be reversed without a developer, and the alert that fired has no explanation. Support agents escalate everything because they cannot see order or request status. An AI agent workflow fails silently because nobody records its tool calls, so the first signal is a customer complaint.

In the long term, the consequences compound. Toil grows faster than the team, so engineers spend their time on repetitive manual work instead of improvement. Operational knowledge concentrates in a few individuals, creating key-person risk and burnout. Changes become rare and large because deployment is painful, which increases the failure rate of each change. Auditors and regulators who ask how the service is controlled receive inconsistent answers. Eventually the cheapest option is a rewrite, often by a team that repeats the same omission.

Designing for operability early is cheap: choosing structured logs, a correlation identifier, a health endpoint and a deployment pipeline costs a few days at the start and is expensive to retrofit across a mature estate.

## C. Scope and applicability

**Applies:** Production services and APIs, data pipelines, ML and LLM systems in serving, AI agents running unattended, platform and infrastructure components, SaaS configurations owned by business teams, and business processes handed from a project team to a run team (for example a new billing process, a shared-service desk or a supplier onboarding flow).

**Does not apply:** One-off analyses, exploratory notebooks, prototypes with no users and clearly labeled throwaway scripts. It also does not apply where an external provider contractually operates the whole service, although the consumer still needs to operate the integration and the supplier relationship.

**High-risk contexts:** Payment, clinical, safety and identity systems; services with contractual or regulatory service levels; multi-tenant platforms where one customer's incident affects others; autonomous agents with write access; and handovers between organizations, such as outsourcing transitions, where knowledge loss is likely.

**Requires qualified human judgment:** Deciding service criticality tiers; accepting launch with known operational gaps; setting on-call expectations that affect people's working time and pay; granting operators emergency access; and agreeing service levels with customers or suppliers.

## D. Preconditions and required context

- The service's purpose, users, critical journeys and criticality tier, so the depth of operability work can be proportionate.
- The intended owning team, support model and escalation path, including hours of cover and any contractual response times.
- Existing platform capabilities: deployment pipeline, telemetry stack, secrets handling, alert routing, ticketing and status communication.
- Known operational constraints: change windows, regulatory record-keeping, data residency, access policies and working-time rules for on-call staff.
- Expected load, growth and cost envelope, and the first resource likely to saturate.
- The questions operators and support staff will need to answer, gathered from people who already run similar services.

## E. Decision framework

1. Classify criticality: who is harmed, how quickly and how badly if this is unavailable, wrong or slow; assign a tier that sets the expected depth of operability.
2. Name the owner: the team accountable for running it after launch, their cover hours and escalation route; a design without an owner is incomplete.
3. Write operator questions: "Are users affected?", "Which customers?", "What changed?", "Is a dependency at fault?", "How do I stop the bleeding?" Design telemetry and tooling to answer each.
4. Define service indicators and alerts on user-visible symptoms, with a runbook linked from every paging alert.
5. Design change: automated, repeatable deployment; configuration validated before rollout; staged exposure; and a timed, tested rollback or kill switch.
6. Design recovery and support: backups and restore for state, manual fallbacks for business steps, support tooling that shows status without production access, and customer communication templates.
7. Estimate operational load: expected toil, alert volume and cost; remove or automate recurring manual steps before launch where feasible.
8. Run a readiness review against the tier's criteria; classify each gap as a launch blocker or a follow-up with owner and date.
9. Hand over formally: the run team accepts the service against agreed criteria, and the build team stays available for an agreed hyper-care period.

| Tier | Typical example | Minimum operability before launch |
|---|---|---|
| 1 - critical | Payments, login, clinical records | SLOs and burn-rate alerts, runbooks for all pages, tested rollback and restore, 24x7 ownership, load test to peak plus headroom, formal readiness review |
| 2 - important | Customer-facing features, partner APIs | Symptom alerts on key journeys, rollback tested, named on-call in business hours with escalation, dashboards per journey |
| 3 - internal | Team tools, internal reports | Named owner, README with deploy and recovery steps, one health signal, documented support route |
| Agent workflows | Unattended AI agents with tools | Per-run trace of prompts, tool calls and outcomes; kill switch; human escalation route; cost and rate ceilings |

**Escalate when:** a tier 1 or 2 service would launch without an owner or tested rollback; on-call expectations change people's working conditions; operators would need standing privileged production access for routine work; or a supplier's operational commitments do not cover the consumer's service level.

**Record:** the criticality tier and rationale, owner and support model, operator questions with the telemetry answering each, the readiness review outcome with blockers and follow-ups, handover acceptance and any accepted operational gaps with their approver.

## F. Implementation and execution guidance

- **Responsibilities:** The product or process owner sets criticality and funds operability; the build team implements telemetry, deployment and runbooks; the run team defines what it needs and accepts the handover; platform teams provide reusable tooling so each service does not reinvent it.
- **Documentation:** Keep a service record with purpose, tier, owner, dependencies, dashboards, alerts, runbooks, deployment and rollback steps, and known limitations, version-controlled beside the code or process definition.
- **Review and approval:** Include operability criteria in design review, not only at launch; require the receiving team's sign-off for handover; re-review when ownership, architecture or load changes materially.
- **Monitoring:** Instrument with consistent semantic conventions and a propagated correlation identifier; watch alert volume and toil as well as service health; review runbook use after incidents.
- **Toil control:** Track recurring manual operations and budget time to automate those that are frequent, error-prone or blocking; stop adding services to a team whose toil already crowds out improvement.
- **Support enablement:** Give support staff read-only views of request or order state and clear escalation criteria so they resolve common cases without engineering.

## G. Real-world examples

**Correct application:** A team building a new invoicing API agrees with the finance operations team, before coding, which questions they must answer during month-end: which invoices failed, why, and whether a retry is safe. The design includes a correlation ID shown on every invoice, a status view for finance staff, and a runbook for resending documents. Month-end incidents are resolved without engineers.

**Incorrect application:** A data science team deploys a fraud-scoring model by copying a pickle file onto a server and starting a process in a terminal session. There is no version record, no latency or score-distribution monitoring and no owner after the data scientist moves teams. When feature data changes upstream, scores silently drift for six weeks.

**Borderline situation:** A five-person startup runs its only product on a managed platform. A full readiness review and formal on-call rotation would consume weeks they do not have. The founders adopt a lightweight version: one symptom alert per key journey routed to a shared phone, a one-page recovery note, and automated deploys with one-click rollback, revisited when they sign their first enterprise contract.

**High-risk situation:** A bank moves its card-authorization platform to a new provider. Operability here includes proving that operators can see authorization decline reasons in real time, that failback to the old platform works under load, that fraud and customer-service teams are trained, and that regulators' incident-reporting timelines can be met from the new telemetry. Launch approval needs operations, risk and business sign-off.

**Conflicting principles:** On-call engineers ask for standing administrator access to production databases to speed diagnosis, citing operability. The security owner cites least privilege. The team resolves it with read-only diagnostic views, just-in-time elevated access through an approved break-glass path with automatic expiry and logging, and a review of every elevation after use.

**Harmful mechanical application:** A people-operations team is told every new internal process needs the engineering readiness checklist, including SLOs, burn-rate alerts and load tests, before launching a revised holiday-request form. Weeks pass producing irrelevant artifacts while staff keep using an error-prone spreadsheet. What the process needed was a named owner, a support inbox and a fallback procedure.

## H. Trade-offs and limitations

**Benefits:** Faster detection and diagnosis, safer and more frequent change, lower toil, reduced key-person risk, better support experience, and clearer evidence for auditors and customers about how the service is controlled.

**Costs:** Up-front design and build time, telemetry storage and tooling spend, on-call staffing and its human cost, documentation upkeep, and the coordination effort of formal handovers.

**Overapplication:** Instrumenting everything at high cardinality until telemetry costs exceed the service's value; dashboards nobody reads; readiness reviews that check paperwork rather than evidence; and applying tier 1 expectations to tier 3 tools.

**Justified exceptions:** Short-lived experiments with explicit end dates and no customer data; services operated end to end by a contracted provider whose obligations are verified; and emergency fixes where operational artifacts follow within an agreed, short period.

**Exception approval and record:** The accountable product or service owner approves launching with an operability gap, with the run team's agreement, recording the gap, its risk, the compensating measure, the owner and the date by which it closes. Tier 1 exceptions also need the risk owner's approval.

## I. Failure modes

### Failure mode: Ownerless service

- **Description:** A service runs in production with no team that accepts responsibility for its alerts, upgrades and incidents.
- **Root cause:** Project funding ended at launch, a reorganization dissolved the team, or a prototype quietly became production.
- **Warning signs:** Alerts route to a defunct channel; dependency upgrades lag far behind; incidents involving the service start with "who knows this system?"
- **Consequences:** Slow incident response, unpatched vulnerabilities, compliance findings and eventual unplanned outages during routine platform changes.
- **Prevention:** Make an owner a launch blocker; review ownership in every reorganization; register services in a catalogue with an owning team field that must be valid.
- **Detection:** Periodically reconcile the service catalogue with the organization chart and alert routing; flag services with no deployments or reviews for long periods.
- **Recovery:** Assign an interim owner, run a rapid readiness review, decide whether to invest, consolidate or retire, and record the decision.

### Failure mode: Telemetry that cannot answer the question

- **Description:** Large volumes of logs and metrics exist, but during an incident they cannot show user impact, the affected customers or the change that triggered the problem.
- **Root cause:** Instrumentation was added from the developer's perspective without asking operators what they need, and conventions differ between services.
- **Warning signs:** Incidents detected by customers; diagnosis that relies on ad-hoc production queries; no correlation ID across services; deploy events missing from timelines.
- **Consequences:** Long time to detect and diagnose, wrong mitigations, rising telemetry spend without benefit, and inaccurate customer communication.
- **Prevention:** Design telemetry from operator questions, adopt shared semantic conventions, propagate trace context, and annotate deploys and configuration changes.
- **Detection:** In incident reviews, record which questions telemetry could not answer and how long each took to answer.
- **Recovery:** Add the missing signals as incident follow-ups, prune unused high-cost telemetry, and replay the incident timeline to confirm the gap is closed.

### Failure mode: Paper readiness

- **Description:** A readiness review is passed by producing documents (runbook exists, rollback plan written) without evidence that they work.
- **Root cause:** Reviews check for the presence of artifacts under schedule pressure rather than demanding execution evidence.
- **Warning signs:** Runbooks never used in a drill; rollback "plan" with no timing; reviewers who are also the launch's sponsors; identical checklists across very different services.
- **Consequences:** False confidence at launch, then discovery during an incident that procedures fail or are out of date.
- **Prevention:** Require links to executed tests, timed rollbacks and drill reports; include an independent reviewer from the run team.
- **Detection:** Sample past reviews against subsequent incidents to see whether claimed controls worked.
- **Recovery:** Reopen the review, run the missing exercises, and treat unproven items as follow-ups with owners rather than passed criteria.

### Failure mode: Toil spiral

- **Description:** Manual operational work grows with each new service or customer until the team has no capacity to automate or improve.
- **Root cause:** Operational cost is not estimated during design, and new services are accepted without regard to the run team's capacity.
- **Warning signs:** Rising ticket volume per engineer, recurring identical manual tasks, overtime and attrition on on-call teams.
- **Consequences:** Burnout, mistakes during manual steps, slower delivery and degrading reliability.
- **Prevention:** Estimate toil in design reviews, cap acceptance of new services by available capacity, and reserve time to automate recurring tasks.
- **Detection:** Track hours spent on repetitive operations and pages per shift; survey on-call load and health.
- **Recovery:** Pause intake, automate or eliminate the top recurring tasks, rebalance ownership, and make on-call load part of planning.

## J. Verification and acceptance

- Is there a named owning team that has accepted the service, and can it be paged through the routing actually configured?
- Can an operator, using only provided tools, tell within minutes whether users are affected and which ones?
- Has deployment been automated and has rollback or kill switch been executed and timed in a realistic environment?
- Does every paging alert link to a runbook that someone other than its author has followed?
- Can support staff see request or order status and resolve common issues without engineering or privileged access?
- Has expected toil and telemetry cost been estimated and accepted by the owner?

**Evidence required:** Service record with tier and owner; alert and runbook list with links; deployment and rollback logs with timings; drill or game-day reports; readiness review record with blockers and follow-ups; handover acceptance by the run team.

**Accept when:**
- Ownership, alerts, runbooks, deployment and rollback meet the tier's minimum.
- Operator questions are answerable from telemetry in a test incident.
- The receiving team has signed the handover and open gaps have owners and dates.

**Reject when:**
- No owner or no working alert route exists for a user-facing service.
- Rollback or restore is undocumented or untested for a tier 1 or 2 service.
- Routine diagnosis requires standing privileged production access.
- Readiness evidence consists of documents without execution records.

## K. Metrics and indicators

- **Time to detect and time to mitigate:** median and tail time from user impact start to alert and to mitigation, measured from incident timelines. **Misuse risk:** pressure on averages encourages reclassifying incidents; review distributions and definitions together.
- **Failed deployment recovery time and change fail rate:** from deployment and incident records, as defined in delivery-performance research. **Misuse risk:** comparing teams with different systems and risk profiles encourages gaming; use for a team's own trend.
- **Toil share:** proportion of operational hours spent on manual, repetitive work that could be automated, from time tracking or sampling. **Misuse risk:** self-reported and easy to under-report if it reflects badly on the team.
- **Customer-detected incident share:** incidents first reported by customers divided by all incidents. **Misuse risk:** low incident counts make the ratio noisy for small services.

**Limitations:** Operability metrics describe how well a running system is handled; they say little about a service before launch, where readiness evidence matters more. All of them depend on consistent incident definitions and honest reporting.

## L. Relationships with other principles

- [Failures are normal](failures-are-normal.md) defines the failure handling that operability must make visible and repairable.
- [Prefer reversible decisions under uncertainty](reversible-decisions.md) relies on the deployment and rollback mechanisms designed under this principle.
- [Least privilege](least-privilege.md) constrains how much access operators receive and drives break-glass design.
- [Accountability at handoffs](accountability-at-handoffs.md) governs the transfer from build team to run team.
- [Minimum sufficient complexity](minimum-sufficient-complexity.md) keeps operational tooling proportionate to service criticality.
- [Metrics need definitions](metrics-need-definitions.md) applies to service indicators, incident timings and toil measures.

**Distinction:** Failures-are-normal asks how the system behaves when parts break; this principle asks whether people can see, run, change and repair it over its life; accountability-at-handoffs asks who owns work when responsibility moves. Use this principle for the design of operational capability, and the others for failure behavior and ownership transfer.

**Precedence:** Security and privacy controls take precedence over operator convenience; operability needs are met through scoped, time-limited and logged access rather than standing privilege. Legal record-keeping and working-time rules override on-call designs. Where launch dates conflict with tier 1 operability blockers, the blocker wins unless the accountable owner formally accepts the risk.

## M. Related E2 knowledge

- Skills: [production-readiness](../skills/production-readiness/SKILL.md), [observability-engineering](../skills/observability-engineering/SKILL.md), [service-level-management](../skills/service-level-management/SKILL.md), [release-engineering](../skills/release-engineering/SKILL.md), [incident-management](../skills/incident-management/SKILL.md), [service-management](../skills/service-management/SKILL.md).
- Skill references: [readiness review template](../skills/production-readiness/references/readiness-review-template.md), [telemetry design](../skills/observability-engineering/references/telemetry-design.md), [incident response playbook](../skills/incident-management/references/incident-response-playbook.md), [ITSM practice cards](../skills/service-management/references/itsm-practice-cards.md).
- Workflows: [service-design-to-operation](../workflows/service-design-to-operation.json), [incident-to-restoration](../workflows/incident-to-restoration.json).
- Sectors: [software and SaaS](../sectors/software-saas/README.md).
- Scenarios: `PRN-operability-is-part-of-design-01`, `PRN-operability-is-part-of-design-02`, `PRN-operability-is-part-of-design-03`.

## N. Evidence and references

- **professional-guidance** (source: google-sre-book) - Chapters on eliminating toil, monitoring distributed systems and reliable product launches support toil control, symptom-based alerting and launch coordination - drawn from a very large operator; adapt depth to service tier.
- **professional-guidance** (source: google-sre-workbook) - Practical guidance on implementing SLOs, alerting on them and canarying releases supports the tier 1 and 2 minimums in section E - examples are context-specific.
- **professional-guidance** (source: aws-well-architected) - The operational excellence pillar treats operations as part of workload design, including small reversible changes and regular review of procedures - provider framework with AWS-specific terminology.
- **official-technical-documentation** (source: otel-semconv) - Semantic conventions support consistent, correlatable telemetry across services - conventions do not prescribe what to alert on or which backend to use.
- **normative-standard** (source: iso-20000-1-overview) - Service management system requirements support defined service ownership, transition into operation and continual improvement - paywalled standard used through public overview only; confirm the current edition.
- **empirical-research** (source: dora-research) - Delivery performance research links measures such as change fail rate and failed deployment recovery time with organizational performance - correlational survey research; interpret per team, not as rankings.
- **e2-recommendation** - The tier table, operator-question method, failure modes, precedence rules and the treatment of business processes and agent workflows as operable systems are E2's own synthesis.
