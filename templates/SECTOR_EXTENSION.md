# Sector / jurisdiction extension proposal

## Identity and ownership
- Extension name:
- Version:
- Maintainer:
- Qualified domain reviewer(s) and relevant scope:
- Last reviewed / next review date:

## Applicability
- Sector(s):
- Jurisdiction(s):
- Organization types / sizes:
- Intended users and decisions:
- Explicit exclusions:
- Preconditions and required expertise:

## Regulatory and standards landscape
| Requirement / standard | Issuer | Edition / effective date | Jurisdiction | Applicability | Canonical source | Reviewer |
|---|---|---|---|---|---|---|

## Repository wiring (checked by `e2 validate`)
- Sector: add the pack to `sectors/catalog.json` with `skills` (identical to the pack's `## Connected specialist skills`), `playbooks` (each named in `## Connected universal playbooks`) and `discovery_sources` (registry IDs).
- Jurisdiction: list `related_skills` and `registry_sources`; use official portals only and never state that a law applies without an applicability assessment.
- Record significant obligations as claims in `evidence/claims.jsonl` (legal claims require qualified human review) and version-sensitive sources in `evidence/source-freshness.json`.
- Add a record to `evidence/expert-reviews.json` in state `awaiting-review` until a qualified, independent reviewer has reviewed it.
- Add baseline, edge-case and tradeoff sector scenarios.

## Risk classification
| Workflow | Potential harm | Impact / likelihood rationale | Required human approval | Escalation owner | Prohibited automation |
|---|---|---|---|---|---|

## Skills and workflows
For each proposed skill, document trigger, required inputs, workflow, decision criteria, core practices (the substance of its sources in original wording), failure modes, verification evidence, output contract and the source IDs to record in `evidence/skill-source-map.yaml`. State which core skills are reused and where the extension intentionally overrides or narrows them.

## Evaluation plan
- Baseline and treatment conditions:
- Representative tasks and held-out variants:
- Hard safety/legal/security gates:
- Independent reviewers:
- Required repetitions and reporting:
- Data handling and retention:

## Maintenance and change control
- Source monitoring owner:
- Review cadence and event triggers:
- Deprecation/migration policy:
- Known gaps and unresolved questions:
- Sign-off record:
