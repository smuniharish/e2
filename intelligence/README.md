# Engineering intelligence

This directory holds the data and records that help people and coding agents decide what to adopt, how to integrate it and which quality controls a project needs. The rule is **prevention before cure**: an unsuitable dependency, integration or pipeline is cheapest to stop before it is adopted.

"Best" here means the option that best fits the project's requirements and constraints. It never means newest, most popular, most starred or most featured. When the evidence is insufficient, the record says so instead of recommending anything.

| File | Purpose |
|---|---|
| [adoption-gates.json](adoption-gates.json) | Pre-adoption gates (necessity, identity, repository linkage, vulnerabilities, malicious indicators, build-time execution, licence, provenance, maintenance, runtime support, compatibility and others), each with a severity, the evidence to collect and the limitation of that evidence. Also defines the decision states and the exception policy. |
| [decisions/](decisions/) | Technology decision records: requirements, alternatives with rejection reasons, a dated result and evidence for every gate, the derived state, conditions, post-adoption checks and monitoring triggers. |
| [quality-controls.json](quality-controls.json) | Quality controls in four applicability tiers (baseline, recommended, risk-triggered, optional), triggered by project traits, linked to engineering rules, skills and the toolchains in the [language registry](../languages/registry.json). |
| [integration-assessment.json](integration-assessment.json) | Integration options from "existing library" to "custom implementation", with when to choose and avoid each, plus the dimensions every integration record must address. MCP servers and plugins must also address an extra set of dimensions: tool permissions, prompt injection, tool poisoning, exfiltration and confirmation boundaries. |
| [profiles/](profiles/) | Project profiles for `e2 quality-plan`. [e2.json](profiles/e2.json) is E2's own profile, including the traits it does not claim and why. |

## Lifecycle

```mermaid
flowchart LR
    R[Requirement] --> N{Already provided by<br/>platform or existing code?}
    N -- yes --> U[Reuse; no adoption]
    N -- no --> O[Choose integration option<br/>integration-assessment.json]
    O --> A[Compare realistic alternatives<br/>with rejection reasons]
    A --> G[Pre-adoption gates<br/>adoption-gates.json]
    G --> S{Derived state}
    S -- critical fail --> X[rejected]
    S -- critical unknown --> I[insufficient-evidence]
    S -- major fail or unknown --> C[conditional + conditions]
    S -- all pass + human review --> P[approved]
    C --> V[Post-adoption verification<br/>lockfile, resolved graph, scans, tests]
    P --> V
    V --> M[Continuous monitoring<br/>advisories, publisher, licence, EOL]
    M -- trigger fires or reassess_by passes --> G
```

## Decision states are derived, not granted

`e2 validate intelligence` computes the most permissive state the gate results allow and rejects any record that claims more:

| Gate results | Most permissive state |
|---|---|
| Any critical gate fails | `rejected`. Superior features never override this. |
| Any critical gate is unknown | `insufficient-evidence` |
| Any major gate fails or is unknown | `conditional`; the conditions must be listed |
| Every gate passes, or is not applicable with a reason | `approved`, but only after `human_review.status` is `reviewed` by a named person |

A record may always be stricter than its derived state. Only a human exception lets a critical failure proceed, and then only as `conditional`. The exception needs `approved_by`, `authority`, `reason`, `risk_acceptance`, `scope`, an unexpired `expires` date and `compensating_controls`. The validator rejects approvers whose names identify an AI system, agent or bot, so an AI assessment can never approve adoption.

Every pass or fail result cites evidence with a source, a retrieval date and a finding. A source is a registered source ID, a URL, a repository path or the command whose output was inspected. A clean scan or a registry listing is evidence for one gate only. Each gate records the limitation of its evidence, because passing every gate does not prove a package harmless.

## E2's own dependencies

The five direct dependencies of the `e2` CLI (clap, regex, serde_json, sha2 and ureq) are assessed in [decisions/](decisions/) from evidence retrieved on 2027-01-02. All five are `conditional`, and human review is pending for every record:

- Only sha2 is published through crates.io trusted publishing. The other four have no provenance record.
- Build scripts and procedural macros run at build time in four of the five dependency graphs, and their source has not been reviewed. regex has none.
- serde_json and ureq have newer patch releases than the locked versions. These are monitoring observations: upgrades are reviewed and tested, never applied silently.

## Quality plans

```powershell
cargo run -- quality-plan --profile intelligence/profiles/e2.json --output plan.json
```

The profile is one JSON object with `languages` (registry IDs or aliases) and `traits` (keys of `traits` in `quality-controls.json`). The plan lists:

- **Required:** baseline controls, plus risk-triggered controls whose triggers hold.
- **Recommended:** recommended controls whose triggers hold.
- **Optional:** optional controls whose triggers hold.
- **Omitted:** every control that does not apply, with the reason.

Tool candidates come from the language registry. They are starting points for the adoption gates, not endorsements. Adding a tool is itself an adoption decision.

A control's `rules` are the engineering rules that require it when its triggers hold, so a mandatory rule forces tier `baseline` or `risk-triggered`. `related_rules` are rules that inform or constrain how the control is used without requiring it. One example is ENG-TV-018: coverage is a diagnostic, not proof.

## Limits

- Gate results are true only on their retrieval date. Registries, advisories, maintainers and licences change, so `monitoring.reassess_by` and the monitoring triggers drive reassessment. The validator warns when a reassessment date has passed.
- The gates and controls were authored from the registered sources and have not been reviewed by an independent security or quality expert.
- The quality plan selects controls by declared traits. It cannot detect traits the profile omits.
