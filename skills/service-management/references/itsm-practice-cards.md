# ITSM practice cards

One card per core practice: what it is for, the record it keeps, its states, roles, measures, interfaces and typical pitfalls. Use the cards to design a practice or to audit one by sampling records against the card.

## 1. Incident management
- **Purpose**: restore normal service as quickly as possible and minimise impact.
- **Record**: incident with service, CI, impact, urgency, priority, owner, timeline, workaround used, resolution, linked problem and change.
- **States**: see `ticket-lifecycle`; add a major-incident flag that switches to the major-incident procedure.
- **Roles**: service desk (logging, first resolution), resolver groups, incident manager, major-incident manager.
- **Major-incident criteria (example)**: priority 1 on a critical service; many customers affected; safety, data or regulatory exposure. Major incidents follow `incident-management` roles and cadence.
- **Measures**: time to restore by priority (median, 90th percentile), share resolved at first line, reopen rate, incidents per service per month, share caused by changes.
- **Interfaces**: problem (recurring causes), change (fixes and incident-causing changes), knowledge (workarounds), configuration (impact analysis), service level (targets).
- **Pitfalls**: closing on workaround without problem link; priority inflated by loudness; no link to the causing change.

## 2. Service request management
- **Purpose**: fulfil pre-defined requests efficiently and predictably.
- **Record**: request with catalogue item, requester, approvals, fulfilment tasks, due date.
- **Design**: each catalogue item has eligibility, required data, approvals (only where they add control), fulfilment steps, target time and cost where charged. Automate fulfilment for high-volume items.
- **Measures**: fulfilment time against target per item, rework rate, approval wait time, share automated.
- **Pitfalls**: requests logged as incidents (distorts incident data); approval chains with no control purpose; free-text requests where a form would capture the needed data.

## 3. Problem management
- **Purpose**: reduce the likelihood and impact of incidents by finding and removing causes and by managing workarounds and known errors.
- **Record**: problem with linked incidents, impact assessment, priority, analysis, root cause or contributing factors, workaround, known-error flag, fix change, verification.
- **Workflow**:
  1. Identify: from major incidents, recurring incidents, trend analysis, supplier notifications, testing and monitoring (proactive).
  2. Log and prioritise by risk: frequency x impact, plus exposure and cost of the workaround.
  3. Analyse using an appropriate method (timeline, five whys with evidence, fault tree, change correlation, is/is-not comparison); see `root-cause-analysis`.
  4. Publish workaround and mark as known error so the service desk can use it.
  5. Raise a change for the permanent fix; or record a risk-acceptance decision with owner and review date when the fix is not justified.
  6. Verify after implementation that related incidents stopped; then close.
- **Measures**: open problems by age and priority, share of incidents linked to known errors, recurrence after fix, time to known error.
- **Pitfalls**: analysis without action; closing problems before verifying; problems owned by a team that cannot change the cause.

## 4. Change enablement
- **Purpose**: maximise successful changes by assessing risk, authorising appropriately and managing the schedule.
- **Record**: change with description, reason, affected services and CIs, risk assessment, test evidence, implementation and backout plans, authorisation, schedule, outcome, post-implementation review.
- **States**: draft -> submitted -> assessed -> authorised (or rejected) -> scheduled -> implementing -> completed (successful, partially successful, failed and backed out) -> reviewed -> closed.
- **Risk scoring example** (score each 1-3, sum; 5-7 low, 8-11 medium, 12-15 high):

| Factor | 1 | 2 | 3 |
|---|---|---|---|
| Impact if it fails | Single non-critical component | One service or customer group | Critical service or many customers |
| Complexity and novelty | Routine, done before | Some new elements | New, multi-team or multi-system |
| Test evidence | Automated tests in production-like environment | Partial or manual testing | Little or none |
| Backout | Fast, tested, automatic | Manual but rehearsed | Difficult or impossible (for example irreversible data migration) |
| Timing | Low-usage period, no conflicts | Normal hours | Business-critical event, freeze or conflicting changes |

  Low: peer review and service-owner notification. Medium: service-owner authorisation. High: change board including affected service owners, plus a go/no-go checkpoint. Calibrate the thresholds against change outcomes.
- **Standard-change library**: promote a change type to standard after several successful normal implementations with a documented procedure; demote it after a failure.
- **Emergency changes**: expedited authorisation by a named authority; minimal but recorded risk check; retrospective review within days; track the emergency share of all changes.
- **Measures**: change success rate, change-caused incidents, emergency share, lead time from submission to implementation, unauthorised changes detected.
- **Pitfalls**: board reviewing every change regardless of risk; backout plans never tested; changes not linked to resulting incidents.

## 5. Knowledge management (service view)
- Knowledge records workarounds, known errors, request procedures and how-to content; problem and incident practices feed it.
- Measures: share of incidents resolved using a knowledge record, flagged-article fix time, self-service success.
- Governance detail in `knowledge-management`; frontline capture loop in `customer-support`.

## 6. Configuration management
- **Purpose**: provide accurate information about service components and relationships where it supports decisions.
- **Scope rule**: record a CI only if some practice uses it (impact analysis, change risk, incident routing, licence or audit). Start with services and their critical dependencies.
- **Controls**: CI owner, discovery or update source, reconciliation frequency, audit sample accuracy.
- **Measures**: sampled accuracy, share of incidents and changes linked to CIs, stale CI count.
- **Pitfalls**: modelling everything; no owner; manual updates that drift.

## 7. Release and deployment
- Plan releases that bundle changes, test them, and deploy with verification and rollback. Mechanics live in `release-engineering`; service management adds scheduling, communication, early-life support and acceptance criteria for handing new services to operations.
- Early-life support: elevated monitoring and resolver availability for a defined period after a major release; exit criteria include incident rate and known-error documentation.

## 8. Availability, capacity and continuity
- Availability: compute from agreed service hours and agreed exclusions; report customer-visible availability, not component uptime. Serial dependencies multiply; independent redundancy combines as 1 - product of unavailabilities; correlated failures reduce the benefit.
- Capacity: forecast demand, monitor utilisation and saturation, plan headroom and lead times; see `capacity-planning`.
- Continuity: business impact analysis, recovery objectives, arrangements, exercises; see `business-continuity` and `disaster-recovery-engineering`.

## 9. Supplier and relationship management
- Map each supplier to the services and CIs it supports; align supplier targets with the service targets they underpin; record escalation contacts.
- Review supplier performance against obligations at a set frequency; include supplier incidents and problems.
- Relationship management: named contacts per customer, periodic service reviews, complaint and compliment capture, agreed improvement priorities.

## 10. Service reporting and review
A per-service report for the period:
1. Targets versus actuals (availability, response, resolution, fulfilment), with exclusions listed.
2. Incidents by priority, major incidents summary, top causes.
3. Problems opened, known errors published, fixes delivered.
4. Changes by type and outcome, change-caused incidents.
5. Customer feedback, complaints and satisfaction with caveats.
6. Risks, capacity and continuity status, supplier performance.
7. Improvement actions: new, in progress, completed and verified.

## 11. SMS assessment readiness checklist
Use before an internal audit or external assessment; confirm requirements against the current official standard text.
- [ ] Scope of the SMS documented, including services, locations and parties involved in the service lifecycle.
- [ ] Service management policy and measurable objectives; top-management commitment and assigned roles.
- [ ] Risks and opportunities for the SMS and services assessed with actions.
- [ ] Documented information controlled (versions, approvals, retention).
- [ ] Service catalogue, service requirements and agreements with customers, internal groups and suppliers.
- [ ] Practices operating as documented with records: incident, request, problem, change, release, configuration, availability, continuity, capacity, supplier, relationship, reporting, information security interfaces.
- [ ] Control of other parties that operate parts of services, with performance monitored.
- [ ] Internal audit programme and management reviews held with recorded decisions.
- [ ] Nonconformities and corrective actions tracked, with effectiveness verified.
- [ ] Continual improvement register with evaluation and prioritisation.
