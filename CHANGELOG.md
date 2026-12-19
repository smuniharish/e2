# Changelog

## Unreleased

### Added
- Rule strength: every core practice is marked **Must** (gate, never compromised), **Should** (default, deviations reported) or **Consider** (judgement), derived from its evidence class. The validator and tests check the labels against the evidence; they do not check or enforce agent behaviour.
- `humanized-writing` skill for plain, specific and accurate documentation and user-facing text.
- `codebase-knowledge-acquisition` skill for evidence-backed mapping of unfamiliar codebases before changing them.
- `latest-compatible-dependencies` skill for keeping dependencies, runtimes, CI actions and tools on the latest stable, compatible and tested versions.
- Eight source records (plain-language guidelines, Google developer style, Wikipedia signs of AI writing, C4 model, Diátaxis, Semantic Versioning, endoflife.date, OSV) and nine evaluation scenarios.
- Selection-guide routes for dependency currency, codebase onboarding and documentation writing.

### Changed
- Rebranded as E2 — Engineering Excellence Framework with an E² logo (PNG) and an agent-led installation section.
- Pinned GitHub Actions to commit hashes and disabled persisted checkout credentials.
- Workflow-instance validation rejects invalid workflow names; text files are read as UTF-8 on every platform.
- Replaced the Python scripts and unit tests with one Rust command-line tool, `e2` (`validate`, `check-sources`, `export`, `score`, `validate-instance`, `build-workflows`), and Rust integration tests. Behaviour and messages are unchanged, except that `export --install-guidance` without `--target` now fails before anything is copied. CI runs `cargo fmt`, `clippy`, `e2 validate` and `cargo test` on stable Rust.

## 0.8.0 — Process execution and assurance overlays

### Added
- 20 machine-readable process workflow definitions with ordered activities, required inputs, accountable roles, approval gates, agent boundaries, exception handling and completion records.
- Cross-process dependency/handoff graph with explicit receiving acknowledgement contracts.
- Workflow-instance validator and JSON schema to reject unsupported completion claims and incomplete approval records.
- Lifecycle execution matrices and control-instantiation guidance across all 15 sector packs.
- Jurisdiction starter packs for India, EU, US and UK, each grounded in official discovery portals and bounded as non-legal-advice references.
- Host-agent compatibility protocol and structured run-result template.
- Scheduled weekly source reachability review workflow with retained artifacts.

### Changed
- Operating protocol now requires process workflow, handoff, sector and jurisdiction overlays when applicable.
- Repository validation and CI now cover process workflow specs, handoff graph and jurisdiction starter packs.
- Corrected implementation status and validation counts; clarified that repository governance artifacts exist but do not constitute assigned human stewardship.


## 0.5.0 — Governance and release-readiness hardening

- Added project governance for decision classes, skill lifecycle, evidence/source maintenance, semantic versioning, human accountability, security/privacy, conflicts and sector extensions.
- Added evidence-based release checklist and reusable sector/jurisdiction extension proposal template.
- Added offline local Markdown-link validation and integrated it into CI.
- Hardened the skill exporter against invalid/path-traversal names and symlinked output targets; added regression tests.
- Expanded CI validation across Python 3.10, 3.11 and 3.12; smoke-tested full-catalogue export to all four adapters.
- Corrected evaluation documentation to match the scorer’s six supported dimensions and expanded the controlled baseline/treatment and multi-agent evaluation protocol.
- Updated implementation status to distinguish completed local repository work from external release gates.


## 0.4.0 — Enterprise-wide professional skill coverage

- Further expanded the catalogue from 106 to 132 skills with granular operational workflows for AP/AR, general-ledger close, billing, expenses, vendor management, inventory, warehouse, logistics, production planning, support tickets/escalations/SLAs, customer and employee onboarding, leave/attendance, performance, commissions, CPQ, territories, portfolios, capacity, time/expense, project billing, subcontractors and records.
- Increased the evaluation inventory from 318 to 396 scenarios; every skill retains baseline, edge-case and tradeoff coverage.
- Added a third-party skill-library review documenting license checks and why vendor-specific instructions were not imported wholesale.
- Added a business-agent evaluation protocol informed by public benchmark methods: frozen task contracts, independent ground truth, executable checks, matched baseline/treatment runs, repeated attempts, held-out variants and stateful process testing.

- Expanded the library to 106 operational skills, adding 58 cross-functional business and organizational skills alongside the existing engineering disciplines.
- Added `professional-foundations` as the universal task-classification and skill-routing entry point; retained `engineering-foundations` for engineering-heavy work.
- Added business strategy, business models, market research, product management/discovery, marketing, brand, digital marketing, SEO, content, demand generation, GTM, product marketing, sales development/engineering/operations/negotiation, RevOps, customer success/support/experience, pricing, finance/accounting, FP&A, tax support, treasury, people operations, recruitment, workforce planning, employee relations, payroll/benefits, learning, procurement, supply chain, projects, operations, service management, GRC, contracts, internal audit, board governance, business continuity, partnerships, business development, corporate development, investor relations, ESG, knowledge, facilities and innovation capabilities.
- Added APQC PCF 13-category enterprise crosswalk and documented industry/jurisdiction extension boundaries.
- Added 11 cross-cutting business principles covering customer outcomes, unit economics, process-before-automation, handoff accountability, claims, incentives, high-impact human oversight, metrics, strategy tradeoffs and stakeholder impacts.
- Expanded source registry to 101 records and evaluation inventory to 318 scenarios (three per skill).
- Generalized root agent instructions and operating protocol to require professional task classification, domain skill selection and relevant multi-agent recommendations beyond software engineering.
- Strengthened selection-guide validation to check every skill reference and added regression coverage for professional foundations and enterprise-domain mapping.

## 0.3.1 — Repository integrity fixes

- Corrected the skill-selection guide so every named installable skill exists; AI-agent safety research is clearly identified as supporting evidence rather than a skill directory.
- Removed a duplicate `multi-agent-coordination` key from the skill-to-source YAML map.
- Strengthened repository validation to detect duplicate skill-map keys and nonexistent skill references in the selection guide.
- Added regression tests for skill-reference integrity and duplicate mapping keys.

## 0.3.0 — Agent operating and multi-agent coordination

- Added a central agent operating protocol requiring applicable instructions and selected skills to be applied transparently within the host instruction hierarchy.
- Added explicit multi-agent assessment, specialist role guidance, bounded work-package contracts, file ownership, handoff, integration and independent review protocols.
- Added a dedicated multi-agent-coordination skill and three evaluation scenarios.
- Added Claude Code and GitHub Copilot repository instruction entry points, plus target-specific instruction bootstrap templates for Copilot, Claude Code, Codex and generic agents.
- Extended the exporter with opt-in guidance installation that preserves existing instruction files by default.
- Added multi-agent plan and work-package templates.

## 0.2.0 — Expanded local implementation

- Expanded the engineering library with operational workflows, 15 standalone principles, a curated source registry, research notes, evaluation scenarios, target-aware exporters and utility tests.

## 0.1.0 — Initial implementation

- Added universal engineering constitution and initial principle catalogue.
- Added cross-domain engineering skills, source registry, evaluation scenarios and scoring protocol.
- Added ADR, threat model, benchmark and review templates, validator and agent adapter guidance.


## 0.6.0 - 2026-12-19

### Added
- 20 end-to-end cross-functional value-stream playbooks with accountable roles, lifecycle stages, decision gates, specialist skill bundles, artifacts, measures, failure modes and AI authorization boundaries.
- Machine-readable process catalogue and process selection/routing guide.
- Eight specialist role cards for integrator, process owner, domain specialist, reviewer, risk/control owner, analyst, QA and operations owner.
- Process charter, decision brief, control specification and specialist work-package templates.
- 60 process-level evaluation scenarios and a JSON Schema.

### Changed
- README and implementation status now distinguish individual skill coverage from end-to-end process coverage.


## 0.7.0 - 2026-12-19

### Added
- 15 sector operating packs with sector value chains, lifecycle/control priorities, roles, evidence, metrics, failure modes and jurisdiction/authority boundaries.
- 45 sector evaluation scenarios across baseline, edge-case and tradeoff conditions.
- Sector catalogue and structural/evaluation coverage validator, integrated into CI.
