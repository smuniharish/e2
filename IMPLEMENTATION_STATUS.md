# Implementation status and boundaries

**Repository version: 0.8.0 (local working copy).**

## Implemented locally

- 189 operational skills: technology-neutral domain skills, plus 54 specialist and technology-specific skills (for example, security specialisms, AWS, Azure, Kubernetes, PostgreSQL, PyTorch-based deep learning, RAG, TypeScript, Rust and Python). Specialist skills keep detailed material in linked `references/` files, loaded only when needed. Together they span engineering, product, strategy, market research, marketing, brand, digital channels, sales, revenue operations, customer success/support, finance/accounting, tax support, treasury, people, talent, learning, procurement, supply chain, projects, business operations, governance, legal/contract operations, audit, continuity, sustainability, analytics and organizational capabilities.
- A `professional-foundations` router skill for substantive cross-domain work, plus `engineering-foundations` for engineering-heavy work.
- 26 cross-cutting professional and engineering principles with counterexamples and practical checks.
- 312 curated source records with evidence classes, domains, canonical URLs, redistribution notes and caveats.
- Third-party licence and integration records (`evidence/third-party-sources.yaml`, `THIRD_PARTY_NOTICES.md`) for the agent-skill, security, engineering, cloud and ML sources used. All E2 text is independently authored; no third-party text, code, scripts or assets are reproduced.
- Skill-to-source traceability map in `evidence/`, checked so every skill is mapped to registered sources; skill files themselves stay self-contained.
- An enterprise-domain crosswalk mapped to APQC's 13 cross-industry process categories, with explicit vertical-industry and jurisdictional boundaries.
- 16 research/implementation notes covering technical, agent, systems and enterprise/business topics.
- 567 skill-level evaluation scenarios: baseline, edge-case and tradeoff for every skill.
- 20 end-to-end process playbooks, a machine-readable process catalogue, process routing guide, eight role cards and reusable operating-model templates.
- 20 machine-readable workflow specifications with ordered steps, inputs, roles, gates, agent permissions, exception handling and completion contracts; a 21-edge process handoff graph; and workflow-instance validation.
- 60 process-level evaluation scenarios with a dedicated schema and validator.
- 15 expanded sector operating packs covering semiconductor manufacturing, software/SaaS, banking, insurance, healthcare, pharma/biotech, aerospace/defense, automotive, energy/utilities, construction, retail/e-commerce, telecommunications, public sector, education and agriculture/food. Each pack includes sector lifecycle priorities, specialist roles, evidence expectations, measures, failure modes, lifecycle execution matrices, control-instantiation guidance and authority/compliance boundaries.
- 45 sector evaluation scenarios (baseline, edge-case and tradeoff for each pack) with a dedicated validator.
- Evaluation scenario schema, inventory validator, baseline/treatment scoring utility and protocol.
- ADR, threat model, benchmark, engineering review, skill evaluation, multi-agent plan and agent work-package templates.
- Target-aware exporters for GitHub Copilot, Claude Code, OpenAI Codex and generic Agent Skills directories, with skill-name validation and symlink/path-escape protections.
- Four jurisdiction starter packs (India, EU, US, UK) with official-source discovery portals and applicability workflows; a host-agent compatibility test protocol and structured results template; and scheduled source reachability review.
- Central agent operating protocol and host-specific instruction entry points, including multi-agent assessment, bounded delegation, integration ownership and independent review guidance.
- Repository validator, source metadata/link checker, local Markdown-link checker, integration tests and GitHub Actions workflow, implemented as the Rust `e2` command-line tool.
- Project governance covering decision classes, evidence and skill lifecycle, semantic versioning, human accountability, security/privacy, contributions and sector extensions.
- Release-readiness checklist and sector/jurisdiction extension template.
- Evaluation documentation aligned to the scorer’s six dimensions, with a more rigorous baseline/treatment protocol and multi-agent measurement guidance.
- Apache-2.0 license for original repository material; third-party standards and linked content are not reproduced wholesale.

## Verified locally

The repository, source metadata, skill evaluation, process-playbook, sector, machine-readable workflow, jurisdiction, compatibility-scenario and local Markdown-link validators (`cargo run -- validate`), formatting and lint checks and the 30 integration tests (`cargo test`) were run locally. The full skill catalogue, including reference files, was also exported successfully to each of the four documented adapter targets in temporary directories. The results are recorded in the current validation run; remote source reachability is not claimed unless the scheduled network check completes; the weekly workflow has been added but has not yet run in GitHub Actions. The source registry has 312 metadata records; the skill catalogue has 189 skills and 567 inventory scenarios.

Structural validation does not establish that a specialist skill is technically complete or correct. The specialist and deepened skills and their references were written by AI agents and have not had independent expert review. Version-sensitive facts were checked against current primary documentation, and runnable code examples were executed where a toolchain was available, but some sources (mainly paid standards and some regulator pages) could only be read through public overview pages. Facts that change over time (cloud service limits, library APIs, cryptographic parameters, TLS settings, legal thresholds) carry a review date and must be checked against current documentation before use.

## Additional skills

- `humanized-writing`: plain, specific and accurate documentation and user-facing text without generated-prose patterns.
- `codebase-knowledge-acquisition`: evidence-backed mapping of an unfamiliar codebase before changing it.
- `latest-compatible-dependencies`: keeping runtimes, packages, actions and tools on the latest stable versions compatible with the supported matrix and verified by tests.
- Eight new source records support these skills; each new skill has baseline, edge-case and tradeoff scenarios.

## Execution and jurisdiction additions in 0.8.0

- Each of the 20 process playbooks now has a structured JSON workflow definition with required inputs, ordered steps, roles, approval gates, skill bundles, expected artifacts, measures, exception handling and agent permission boundaries.
- `workflows/process-interfaces.json` defines upstream/downstream handoff relationships and a minimum handoff contract. These edges are conditional interfaces, not a single mandatory linear lifecycle.
- `e2 validate-instance` validates recorded execution state and prevents a completed status when required steps or approval-gate records are absent. It cannot authenticate approvers or evidence.
- All 15 sector packs now include lifecycle execution matrices and control-instantiation guidance.
- Jurisdiction starter packs cover India, the EU, the US and the UK using official discovery portals. They deliberately do not state that any particular law applies to a particular user or organization.
- A host compatibility protocol and structured result template define reproducible checks for discovery, specialist selection, multi-agent behavior, approval gates, prompt injection resistance and baseline/treatment task outcomes.
- A weekly GitHub Actions workflow records source URL reachability results as an artifact. HTTP reachability is not a substitute for source edition, applicability or legal review.

## Research and reuse policy

- APQC's Process Classification Framework is used as a high-level enterprise coverage taxonomy, not copied as a detailed process library. The current APQC cross-industry version is 8.0; its 13 categories help identify horizontal business functions and gaps.
- The MIT-licensed ERP•AI Skills repository (251 SKILL.md files, including 181 department skills according to its README) was reviewed as a source of department-level coverage patterns and examples. Its ERP-specific content and organization-size variants were not copied wholesale into the canonical library; the repository's business skills were authored as technology-neutral workflows and mapped to professional sources.
- The `astDeniss/business-skills` repository was reviewed as a discovery index. No explicit license was found during review, so no text or assets were copied or adapted from it.
- Standards and professional frameworks support process design; their existence or adoption does not prove that a particular agent skill improves outcomes.

## Not claimed as completed

- The 312-source registry is curated, not an exhaustive audit of every relevant publication, company, standard or individual.
- Remote URLs and product-specific discovery conventions can change; a metadata pass does not prove all URLs are reachable or all editions current.
- Evaluation scenarios are test cases, not agent benchmark results. A six-scenario blind pilot ([evaluations/pilot-2026-12.md](evaluations/pilot-2026-12.md)) showed higher judged scores with skills in five of six scenarios, but it is too small and too narrowly judged to establish effectiveness. No controlled, adequately powered baseline-versus-treatment study is claimed.
- Export path support does not prove that a particular agent/version discovers, loads or follows every skill. Repository instruction files cannot force third-party agents to comply.
- No independent domain-expert review has been completed for every skill. Finance, tax, legal, employment, investment, safety-critical and regulated-sector tasks require qualified human review.
- The APQC crosswalk shows broad horizontal coverage; it does not prove that every Level 2–5 process, activity or task has a dedicated skill.
- The 15 sector packs are structured operating overlays, not exhaustive industry standards libraries or deep specialist certification. Further sector-specific control libraries, current standards mappings and qualified reviews remain necessary for high-assurance production use.
- No external GitHub repository has been created or modified.

## Maturity gates for a public 1.0 release

The local repository structure and governance artifacts are now implemented. The gates below are external validation and stewardship work; they cannot be truthfully completed by editing local files alone.

1. Run discovery and workflow smoke tests against pinned versions of Copilot, Claude Code and Codex.
2. Run repeated baseline/treatment evaluations on representative engineering and business tasks; publish raw methodology and limitations.
3. Review source versions, URLs, licensing and attribution with maintainers.
4. Obtain domain-expert reviews for specialist, financial, legal, people and safety-critical skills.
5. Add automated link monitoring and source-version review without treating HTTP failures as definitive.
6. Independently review exporter, validator and scoring utilities.
7. Assign named maintainers and qualified reviewers, confirm sector-extension review ownership, and operate the documented release/deprecation policy. The repository now contains the governance and lifecycle policy artifacts, but policy documents do not assign real people or establish an operating review cadence.

## End-to-end construction added in 0.6.0, sector packs in 0.7.0 and execution overlays in 0.8.0

The repository now includes 20 cross-functional process playbooks rather than relying only on individual skill descriptions. Each playbook defines its trigger, outcome, accountable roles, required context, workflow, human decision gates, specialist skill bundle, required artifacts, measures, common failure modes, agent authorization boundaries and completion report. A machine-readable process catalogue, selection/routing guide, eight specialist role cards, and process charter/decision brief/control specification/work-package templates are included. The process layer has 60 baseline, edge-case and tradeoff evaluation scenarios.

The playbooks cover strategy-to-execution; idea-to-product-launch; requirement-to-verified-delivery; incident-to-restoration; lead-to-cash; procure-to-pay; hire-to-retire; record-to-report; customer-issue-to-resolution; plan-to-produce; order-to-fulfillment; change-to-adoption; risk-to-control-assurance; data-to-decision; contract-to-obligation; portfolio-to-project-delivery; supplier-to-performance; service-design-to-operation; asset-to-retirement; and knowledge-to-capability.

These are complete generic operating patterns, not universal compliance certifications. They must be tailored to the actual entity, sector, jurisdiction, applicable standards, internal authority matrix and risk appetite.

Each sector pack now also includes a lifecycle execution matrix and control-instantiation checklist. Sector packs are structured domain overlays, not exhaustive standards libraries or compliance certifications. They require current jurisdiction-specific primary sources and qualified domain review before use in regulated or safety-critical operations.
