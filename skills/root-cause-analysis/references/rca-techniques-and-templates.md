# RCA techniques and templates

## 1. Timeline template
Use UTC, one row per event, and cite a source for every row. Machine evidence first; human recollection is marked as such.

| Time (UTC) | Event / condition | Source | Causal? | Notes |
|---|---|---|---|---|
| 2026-05-10 13:58 | Config change PR merged adding pay_key_v2 reference | git: commit abc123 | yes | Reviewed; no secret-existence check |
| 14:02 | Deploy 2026.05.10-3 starts; canary skipped (config-only rule) | pipeline log | yes | Policy gap |
| 14:05 | Payment pods fail readiness | k8s events | effect | |
| 14:05-14:16 | Error ratio 18% on checkout | metrics dashboard | impact | |
| 14:16 | Alert fires (threshold 25% for 10 min not met; secondary latency alert fired) | alert history | detection | Detection gap |
| 14:21 | On-call joins, suspects database | chat log | no | Reasonable given dashboard layout |
| 14:39 | Rollback started | pipeline log | mitigation | |
| 14:47 | Error ratio back to baseline | metrics | recovery | |
| unknown | When staging secret was created | not found | ? | Gap: secret manager audit retention 7 days |

Also capture decision points: what responders knew, what options they considered, and why they chose what they did.

## 2. Fishbone categories for software and service incidents
Brainstorm candidate causes under each; then test each candidate against evidence.

| Category | Prompts |
|---|---|
| Code | recent changes, error handling, edge cases, concurrency, resource leaks |
| Configuration | flags, secrets, limits, environment differences, defaults |
| Infrastructure | capacity, node failures, network, DNS, certificates, quotas |
| Dependencies | third-party APIs, libraries, managed services, version changes |
| Data | unexpected shapes, volume, skew, corruption, migrations |
| Process | review, release policy, change approval, runbooks |
| People and knowledge | training, handoffs, documentation, cognitive load, staffing |
| Monitoring and detection | missing signals, thresholds, alert routing, dashboards |
| Environment and external | traffic events, provider incidents, calendar effects |

For manufacturing or service operations, the classic categories are methods, machines, materials, measurement, environment and people; adapt them to the domain.

## 3. Fault tree gates
| Gate | Meaning | Implication |
|---|---|---|
| AND | All inputs must occur for the output | Redundancy present; failure needs coincidence |
| OR | Any input suffices | Each input is a path to failure; single points live here |
| Basic event | Lowest analysed failure (component fails, operator action) | Can be assigned a probability if data exist |
| Undeveloped event | Not decomposed further (insufficient info or out of scope) | Mark explicitly; revisit if important |

Procedure:
1. Define the top event precisely (for example "acknowledged orders not present in database after recovery").
2. Decompose into immediate necessary and sufficient causes; choose AND or OR.
3. Continue until basic events or undeveloped events.
4. Find minimal cut sets: the smallest combinations of basic events that cause the top event. Single-event cut sets are single points of failure.
5. Target actions at single-event cut sets first, then at cut sets with the most likely events.

## 4. Causal factor chart
Lay events left to right in time, with conditions shown above or below the events they enabled. For each causal factor:
- What happened, and what should have happened?
- What condition allowed it (design, information, tooling, time pressure)?
- Which safeguard was expected to stop it, and why did it not?
- Is the factor unique to this incident or present elsewhere (latent)?

## 5. Interview prompts (blameless)
- Walk me through what you saw when you first looked at this.
- What did you expect to happen when you took that action?
- What information did you have, and where did it come from?
- What else were you handling at that moment?
- Was anything confusing, missing or misleading in the tools or runbooks?
- What would have made the right action easier or the wrong one harder?
- Have you seen something like this before? What happened then?
Avoid: "Why didn't you...", "You should have...", or any question presuming a correct path known only in hindsight.

## 6. Verifying causal hypotheses
| Method | When | Evidence produced |
|---|---|---|
| Reproduce in staging/sandbox with the same version and config | Deterministic failures | Same symptom with same inputs; absent when cause removed |
| Replay captured inputs | Data-dependent failures | Failing input identified; fixed version passes |
| Controlled fault injection | Resilience failures (timeouts, node loss) | Failure appears only with injected condition |
| Counterfactual check in history | Cannot reproduce | Show that all occurrences share the condition and non-occurrences lack it |
| Code or config inspection proving mechanism | Logic errors | Direct demonstration of the faulty path |
Record which method verified each cause. A cause supported only by timing correlation is "supported", not "verified".

## 7. RCA document template
```markdown
# <Incident title> - root cause analysis
Owner: <one person>  Collaborators: <names/roles>  Status: draft | reviewed | final
Incident window: <start>-<end> UTC  Published: <date>  Severity: <level>

## Summary
<3-5 sentences: what happened, impact, root causes, key actions>

## Problem statement and impact
<template from the skill; quantified impact with sources>

## Timeline
<table>

## Causal analysis
- Trigger:
- Root causes (with verification status and evidence):
- Contributing factors:
- Detection gaps:
- Response and recovery gaps:
<diagrams: why-tree, fishbone, fault tree as appropriate>

## What went well
## Where we were lucky
## Lessons

## Actions
| ID | Action | Type (prevent/detect/mitigate) | Priority | Owner | Due | Tracking | Done when | Effectiveness check |

## Appendix
<redacted evidence, experiment records, glossary>
```

## 8. Worked example (condensed)
Problem: on 2026-03-02 between 09:10 and 11:55 UTC, 2,140 invoices were generated with tax computed at the previous year's rate (expected: current rate). Detected by a customer email after 2 h 45 min.

Timeline highlights: tax-rate table updated 2026-03-01 by finance via admin UI; invoice service caches rates in memory for 24 h; nightly restart skipped on 2026-03-01 due to a deploy freeze; finance has no visibility into cache state.

Fishbone candidates: cache TTL (configuration), restart dependency (process), no rate-version check (code), no reconciliation alert (monitoring), admin UI gives no "effective from" field (design).

Verification: reproduced in staging by updating the table without restart; invoices used the stale rate until cache expiry. Confirmed by logs showing cache load timestamp 2026-03-01 08:00.

Classification:
- Trigger: rate table updated during the day.
- Root causes: rates cached without invalidation or version check (verified); rate changes take effect immediately with no effective date (verified).
- Contributing: deploy freeze removed the nightly restart that masked the cache issue (verified).
- Detection gap: no reconciliation comparing invoice tax to current rate (verified by absence).

Actions:
- Prevent: add `effective_from` to tax rates and select rate by invoice date (owner: billing lead; done when tests cover boundary dates).
- Prevent: invalidate rate cache on table change via change event; fallback TTL 5 min.
- Detect: hourly reconciliation alert when invoice tax deviates from expected by more than rounding tolerance.
- Mitigate: runbook and script to reissue affected invoices with audit trail.
- Effectiveness check (2026-06-30): next scheduled rate change produces zero mismatched invoices; reconciliation alert tested by injected mismatch.

## 9. Change analysis and barrier analysis

- **Change analysis:** compare the failing case with the most similar working case (previous release, another region, yesterday's run). List every difference (code, configuration, data, traffic, dependencies, people, timing), then test whether each difference is necessary for the failure. This works well when something that used to work has stopped working.
- **Barrier analysis:** list the controls that should have prevented, detected or limited the event (validation, review, tests, canary, alerting, rate limits, rollback). For each one, record whether it was missing, failed, bypassed or worked. Missing or failed barriers become candidates for preventive actions, so the fix does not rely on a single control.
