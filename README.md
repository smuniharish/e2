<p align="center">
  <img src="assets/e2-logo.svg" alt="E2 logo" width="120" height="120">
</p>

# E2 — Engineering Excellence Framework

**Version 0.8.0**

**An evidence-aware, technology-neutral skills framework for AI coding agents and human professionals across engineering, product, business, commercial, customer, finance, people, operations and governance disciplines.**

> Understand the task. Select the right disciplines. Use credible evidence. Coordinate specialists when it adds value. Choose the simplest sufficient approach. Verify the outcome honestly.

## What this repository provides

- A professional operating constitution and agent protocol covering task classification, mandatory application of relevant skills, instruction hierarchy, multi-agent recommendations, bounded delegation, integration ownership and truthful verification.
- **132 operational skills** across engineering and specialist technical disciplines, business strategy, product, marketing, sales, customer success/support, finance/accounting, people, procurement, supply chain, project/change, governance/risk/compliance and organizational capabilities.
- **20 end-to-end process playbooks** covering strategy-to-execution, idea-to-launch, requirement-to-delivery, incident-to-restoration, lead-to-cash, procure-to-pay, hire-to-retire, record-to-report, customer issue resolution, plan-to-produce, order fulfillment, change adoption, risk assurance, data-to-decision, contract lifecycle, project delivery, supplier performance, service design, asset lifecycle and knowledge-to-capability. Each playbook includes roles, workflow, gates, skills, artifacts, measures and agent boundaries.
- 20 machine-readable process workflow specifications with ordered steps, inputs, roles, human approval gates, expected artifacts, agent boundaries, exception handling and completion records; plus a cross-process dependency and handoff graph with receiving acknowledgements.
- Workflow-instance validation so recorded progress cannot be marked complete while steps or approval gates are missing.
- Specialist role cards, a process-routing matrix and reusable process charter, decision brief, control specification and work-package templates.
- **60 process-level evaluation scenarios** across baseline, edge-case and tradeoff conditions.
- **15 expanded sector operating packs** for semiconductor manufacturing, software/SaaS, banking, insurance, healthcare, pharma/biotech, aerospace/defense, automotive, energy/utilities, construction, retail/e-commerce, telecom, public sector, education and agriculture/food, each with a lifecycle execution matrix, control-instantiation checklist, release/change gates, 3 sector evaluation scenarios and explicit authority/compliance boundaries.
- 26 cross-cutting professional and engineering principles with counterexamples and practical checks.
- A curated source registry with **102 source records**, evidence classes, caveats and a skill-to-source traceability map.
- An enterprise-domain coverage crosswalk mapped to APQC's 13 cross-industry process categories, plus explicit boundaries for industry-specific and jurisdiction-specific work.
- Research and implementation notes covering architecture, performance, security, AI agents, distributed systems, evaluation, APIs, data/ML, systems, hardware, robotics, human factors, networking, cryptography and enterprise/business coverage.
- **396 evaluation scenarios**: baseline, edge-case and tradeoff scenarios for every skill.
- Four jurisdiction starter packs (India, EU, US and UK) with official primary-source discovery portals, applicability intake and review workflow; these are not legal opinions.
- A host-agent compatibility test protocol and result schema covering skill discovery, specialist selection, multi-agent delegation, conflict resolution, approval gates, prompt injection, task quality, time and cost.
- A scoring utility for recorded baseline/treatment agent runs, scheduled source-reachability review, templates, validators, target-aware exporters and GitHub Actions CI.
- Project governance, skill lifecycle and semantic-versioning policy, a release-readiness checklist, and a sector/jurisdiction extension template.

No repository file can force every third-party coding agent to obey instructions. This project uses host-specific instruction entry points, explicit skill-loading rules, evaluation scenarios and permission-aware guidance to make compliance discoverable and testable; actual discovery and adherence must still be verified in each agent/version. The source registry is curated, not an exhaustive audit of every source. Evidence labels describe the type of support; they are not a universal quality ranking.

## Let your coding agent integrate it

Paste this into your coding agent (Copilot, Claude Code, Codex or similar) from the root of your project:

```text
Install the E2 Agent Skills from https://github.com/smuniharish/e2
(skills/professional-foundations, skills/engineering-foundations and any other
skills under skills/ that skills/SELECTION.md marks as relevant to this project)
into this project's agent skills directory, along with AGENT_OPERATING_PROTOCOL.md
and the matching instruction entry point from adapters/instructions/. Then follow
the E2 operating protocol and selected skills for all substantive work.
```

Prefer a scripted install? See [Use with coding agents](#use-with-coding-agents).

## Quick start

1. Read [`AGENTS.md`](AGENTS.md) and [`AGENT_OPERATING_PROTOCOL.md`](AGENT_OPERATING_PROTOCOL.md).
2. For every substantive task, start with `professional-foundations`; for engineering-heavy work, also load `engineering-foundations`.
3. Browse [`skills/README.md`](skills/README.md) and [`skills/SELECTION.md`](skills/SELECTION.md).
4. Load the full `SKILL.md` for every materially relevant specialist skill. Do not silently skip applicable guidance; do not load every skill indiscriminately.
5. Assess whether independent specialist agents would materially improve the work. If so, define roles, bounded work packages, ownership, acceptance criteria and integration responsibility.
6. Consult source records and limitations. Verify the integrated outcome against acceptance criteria and report checks actually performed.

## Use with coding agents

The canonical source is `skills/<name>/SKILL.md`. Export selected skills to a target repository:

```bash
git clone https://github.com/smuniharish/e2.git && cd e2
python scripts/export_skills.py --target copilot --repository /path/to/project --skills professional-foundations engineering-foundations code-review
python scripts/export_skills.py --target claude-code --repository /path/to/project --skills professional-foundations marketing-strategy sales-operations
python scripts/export_skills.py --target codex --repository /path/to/project --skills professional-foundations security-engineering business-analysis

# Add the target-specific instruction entry point and shared operating protocol
python scripts/export_skills.py --target codex --repository /path/to/project --skills professional-foundations engineering-foundations --install-guidance
```

Targets are `.github/skills/`, `.claude/skills/` and `.agents/skills/`, respectively, based on current official product documentation. See [`adapters/`](adapters/) and [`evidence/agent-compatibility.md`](evidence/agent-compatibility.md). Exporting files does not guarantee discovery, activation or improved behavior; test the exact agent and version.

## Validate locally

Requires Python 3.10+ and uses the standard library only. CI validates Python 3.10, 3.11 and 3.12. The exporter validates skill names and refuses symlinked output targets to reduce path-escape and overwrite risks; still review the target repository before running it.

```bash
python scripts/validate_repo.py
python scripts/check_source_links.py
python scripts/run_evaluations.py
python scripts/validate_playbooks.py
python scripts/validate_sectors.py
python scripts/validate_workflows.py
python scripts/validate_jurisdictions.py
python scripts/validate_compatibility.py
python scripts/check_local_links.py
python -m unittest discover -s tests -v
```

`python scripts/check_source_links.py --network` optionally checks remote URL reachability (which may be rate-limited).

`run_evaluations.py` validates the scenario inventory; it does not invoke an AI agent. To score actual recorded runs:

```bash
python scripts/score_evaluation.py --input results.json --output summary.json
```

See [`evaluations/README.md`](evaluations/README.md) and [`evidence/business-skill-evaluation.md`](evidence/business-skill-evaluation.md) for controlled baseline/treatment evaluation guidance and business-task benchmark methodology.

## Repository map

```text
AGENTS.md                    Professional and engineering constitution
AGENT_OPERATING_PROTOCOL.md  Task, skill and multi-agent operating contract
GOVERNANCE.md               Decision, evidence, lifecycle and accountability policy
RELEASE_CHECKLIST.md        Evidence-based release readiness gates
CLAUDE.md                    Claude Code instruction entry point
.github/copilot-instructions.md Copilot instruction entry point
skills/                      132 reusable Agent Skills + selection guide
playbooks/                   20 end-to-end process playbooks + role cards + routing
workflows/                   20 machine-readable workflows + process handoff graph
jurisdiction/                India, EU, US and UK starter references
compatibility/               Host-agent compatibility protocol and result template
sectors/                     15 sector-specific operating packs and lifecycle matrices
principles/                  Cross-cutting professional and engineering principles
evidence/                    102-source registry, mapping and research notes
evaluations/                  396 skill + 60 process + 45 sector scenarios, rubric and scoring protocol
schemas/                      Evaluation, process-workflow and workflow-instance schemas
templates/                    ADR, threat model, benchmark, review, delegation and sector templates
adapters/                     Copilot, Claude Code, Codex and generic guidance
scripts/                      Export, validation, workflow-instance and scoring tools
tests/                        Repository integrity and utility tests
.github/workflows/            Continuous validation
```

## Evidence and licensing

See [`evidence/EVIDENCE_MODEL.md`](evidence/EVIDENCE_MODEL.md), [`evidence/source-review-policy.md`](evidence/source-review-policy.md) and [`evidence/business-domain-coverage.md`](evidence/business-domain-coverage.md). Original skill and principle text is authored for this repository and licensed Apache-2.0. Third-party standards, marks and linked materials remain subject to their own terms. Public skill repositories were reviewed as discovery material; no third-party skill text was copied wholesale. The MIT-licensed ERP•AI library reports 251 skills (181 department skills), but its ERP-specific instructions and organization-size variants were not imported as canonical, technology-neutral skills. The library informed gap discovery, not claims of proven effectiveness.

## Maturity and limitations

This repository has structural validation and local utility tests. It has **not** completed controlled effectiveness trials against real Copilot, Claude Code and Codex versions, nor independent domain-expert reviews for every specialist skill. It does not certify legal, financial, tax, employment, safety or regulatory compliance. Industry-specific domains require current sector standards, jurisdictional sources and qualified reviewers. See [`IMPLEMENTATION_STATUS.md`](IMPLEMENTATION_STATUS.md), [`GOVERNANCE.md`](GOVERNANCE.md) and [`RELEASE_CHECKLIST.md`](RELEASE_CHECKLIST.md).
