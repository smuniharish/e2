# Changelog

## Unreleased

### Added (prevention-first engineering intelligence, January 2027)
- **Engineering intelligence model (GAP-068).** New [intelligence/](intelligence/README.md) directory, validated by `e2 validate intelligence`:
  - 14 pre-adoption gates. Each gate has a severity and evidence expectations, and states its limits.
  - 36 quality controls in baseline, recommended, risk-triggered and optional tiers.
  - 11 integration options, with assessment dimensions for integrations and MCP servers.
  - Decision records. The validator derives each record's state (approved, conditional, insufficient-evidence or rejected) from its gate results, and a record may be stricter but never more permissive. `approved` and risk exceptions need a named human reviewer, and AI or automated reviewers are rejected. An exception also needs an authority, a scope, an unexpired expiry date and compensating controls.
- **`e2 quality-plan --profile <file> [--output <plan.json>]`.** It selects the baseline controls and the controls triggered by a project's traits and languages, and gives a reason for every control it omits.
- **Dogfooding.** `intelligence/profiles/e2.json` is E2's own profile, and `intelligence/decisions/` holds decision records for E2's five dependencies. All five are conditional, pending human review (GAP-069 to GAP-072).
- **New rules:**
  - ENG-SEC-048 (mandatory): pre-adoption gates.
  - ENG-MSI-003: reuse before building.
  - ENG-TV-023: minimum sufficient quality pipeline.
- **Supporting content.** Eight prevention scenarios; references on adoption gates and monitoring, technology selection, quality pipeline tiers and integration selection; seven registered sources with freshness records.

### Fixed (prevention-first engineering intelligence, January 2027)
- **Exports are transactional (GAP-064).** An export is staged and verified, then swapped into place with rollback. A failed export leaves the destination unchanged, and links planted in the destination or the shared `_e2/` bundle are refused.
- **Scorer and recorded runs (GAP-065).** Repetitions are counted by distinct run ID, and metadata must be strings. `validate evaluations` now checks every recorded `results.json` against defined scenarios, unique run IDs and genuinely held-out scenarios.
- **Network inputs (GAP-066).** `--timeout` rejects NaN, infinity and values outside (0, 120] seconds; these previously could panic. `--workers` is limited to 1-8.

### Changed (prevention-first engineering intelligence, January 2027)
- **Language maturity (GAP-067).** `parsed` is renamed `grammar-registered`. `specialist` now needs `specialist_evidence` that resolves to a real skill section; interop notes no longer count. `evaluated` needs a run bound to the current skill content hash. Zig, Nim, Crystal, D, Objective-C and JavaScript moved to tool-aware, giving 15 tool-aware and 19 specialist languages. Consumers that read the `parsed` maturity value must switch to `grammar-registered`.

### Added (remaining-gap remediation, January 2027)
- **Rule coverage (GAP-057).** Eight execution scenarios exercise the 13 previously untested mandatory rules. An untagged mandatory rule is now a validation error.
- **`e2 evaluate-detection` (GAP-059).** Measures the language detector on a labelled corpus. On 1,919 Linguist samples it reached 99.0% precision when a single language is named and named the wrong language 0.9% of the time. Results are in `languages/detection-evaluation.json`. Registry extensions are now synchronised from Linguist.
- **Compliance scope (GAP-060).** New `compliance/packs/uk-dpa-2018.json` covers Parts 3 and 4. The accessibility pack adds EN 301 549 clauses 5, 6, 7, 11 and 12. Scope deliberately left out is recorded in a validated `omitted_scope` list.
- **UK PECR, DVS and EN 301 549 clauses 8 and 13 (GAP-060, partial).** New `compliance/packs/uk-pecr.json` covers device storage and access (reg 6 and Sch A1 as replaced by DUAA s.112, in force 5 Feb 2026) and email and SMS marketing (reg 22, including the charitable purposes soft opt-in). New `compliance/packs/uk-dvs.json` covers DUAA Part 2 certification against the DVS trust framework, the register and the trust mark. The accessibility pack adds EN 301 549 clauses 8 (hardware) and 13 (relay and emergency services), so no clause is omitted. Five new sources have freshness records, and two new scenarios exercise the requirements. DUAA Parts 1, 3-4 and 6-7 stay omitted with reasons; none of the new requirements has had legal review.
- **Domain coverage model (GAP-061).** `audit/domain-coverage.json` maps 126 subdomains to skills. `validate audit` recomputes each state from evidence, so a declared state cannot exceed what the repository proves.
- **Language specialist evaluation.** [evaluations/languages-2027-01.md](evaluations/languages-2027-01.md) covers 6 scenarios with 3 runs per condition and blind AI judges. Rust, Java, Go, TypeScript, C and C# are now `evaluated`. The average gain is small (+0.18), and Java and TypeScript showed no gain (GAP-063).
- **First host compatibility results (GAP-056).** `compatibility/results/` holds the first results: the Copilot SDK agent host in VS Code on 3 scenarios, with traces. `validate compatibility` now checks recorded results and their trace files.

### Fixed (remaining-gap remediation, January 2027)
- **`--install-guidance` exports are now self-contained (GAP-062).** The playbook, workflow, sector and jurisdiction entry points named by the operating protocol are bundled under `_e2/`, and links are followed transitively within those directories. Previously a host agent had to fetch them from the unpinned `main` branch.
### Changed (production-readiness mandate, January 2027)
- **Language maturity is now evidence-based.** A language reaches `evaluated` only with a successful recorded evaluation run, not just a tagged scenario. As a result, the 9 languages previously marked `evaluated` are now `specialist` (31 specialist, 0 evaluated).
- **New `e2 detect-language <paths> [--json]` command.** It works through the evidence in order: filename, then shebang, then the longest extension suffix, then content markers. It reports `detected`, `ambiguous` or `unknown` rather than guessing. The registry also gained shared extensions verified against GitHub Linguist: `.h`, `.pl`, `.v`, `.m`, `.sql` and `.bas` (GAP-059 records that the detector has not been evaluated against a labelled corpus).
- **Selective exports now include their dependencies.** `export --skills` adds the foundation skills and transitive routing parents of each selected skill. Pass `--no-dependencies` to opt out.
- **Rule validation.** `validate rules` now rejects duplicate rule names and reports which rules no scenario exercises. 15 scenarios were tagged with the rules they exercise; 13 mandatory rules still have no scenario (GAP-057).
- **Compliance frameworks without a pack** must record a `pack_decision`, and the validator checks the requirements it cites. UK DPA 2018, UK DUAA 2025, the India IT Act s.43A SPDI Rules and EN 301 549 now record which pack requirements cover them; GAP-060 records the parts left uncovered.
- **New skill guidance:**
  - Debugging: resource-exhaustion and expiry failures.
  - Clean code: function-length and loop-invariant hoisting decisions.
  - Simplicity: database indexes, concurrency and memoisation require measurement first.
- **CONTRIBUTING** now covers rules, compliance, languages, exports and the gap register. New tests take the suite to 70.

### Added (gap closure, January 2027)
- Ten specialist language skills: `ruby-engineering`, `php-engineering`, `scala-engineering`, `swift-engineering`, `dart-engineering`, `elixir-erlang-engineering`, `haskell-engineering` (with OCaml), `julia-engineering`, `hardware-description-engineering` and `shell-scripting-engineering`, plus a Zig, Nim, Crystal and D C-ABI reference in `c-cpp-engineering` (GAP-054). Language registry maturity was resynced: 9 tool-aware, 22 specialist, 9 evaluated (superseded above).
- A controlled baseline-versus-treatment evaluation ([evaluations/controlled-2027-01.md](evaluations/controlled-2027-01.md)): 6 held-out scenarios, 3 runs per condition, blind AI judges. Treatment averaged 3.61 against 3.21 for baseline (permutation p < 0.001). The judges were AI and treatment answers were longer, so the result is evidence, not proof (GAP-030).
- Exports bundle every shared E2 file that a skill links to (rules, compliance, language registry, policies) under `_e2/` and rewrite links to resolve locally (GAP-055).
- Integration of the 288 deferred external capabilities: 304 audit records are now integrated, none deferred, and one was excluded as investment advice (GAP-031). References were added for mobile primary sources, internationalisation, GraphQL/gRPC and non-vLLM inference engines (GAP-046).
- Compliance control mapping: 302 of 346 controls link to engineering rules; the 44 organisational controls record why no rule applies. The rules registry now has 170 rules.

### Changed (gap closure, January 2027)
- The link checker and exporter skip fenced code blocks (CommonMark fence rules), so Scala type-parameter syntax inside code blocks is no longer read as a link.
- Grammar licences: 21 re-checked against upstream licence files; 10 resolved, 11 still need human review (GAP-053). No GPL, LGPL or MPL grammar was found.
- Source freshness: the 53 records reported as changed were all response-header churn; three GitHub sources now track commit SHAs; 39 freshness records were added (GAP-044).
- All 210 skills have current internal AI reviews (53 accepted, 157 accepted with limitations). Maintainer edits made after review are recorded as `post_review_edits`.

### Fixed (gap closure, January 2027)
- CLM-237 lists the seven Kyoto gases, including NF3. CLM-297 is scoped to Julia 1.12+. Claim classes and strengths corrected for CLM-277, 289, 296, 310 and 312.
- Review fixes: an opposite-direction transfer deadlock in the Elixir Phoenix example, out-of-bounds writes in a Julia `@inbounds` example, a missing `OverloadedStrings` pragma in Haskell, the Rails enqueue-after-commit default, the KQL `has` short-term behaviour and the Zig 0.17 allocator rename.
- `clean-code`: `set -o pipefail` is in POSIX.1-2024.

### Added (engineering rules, compliance and language intelligence)
- `principles/engineering-rules.json`: 160 machine-readable engineering rules across clean code, design, correctness, performance, reliability, testing, documentation, security and the minimum-sufficient-implementation policy. Each rule records applicability and inapplicability conditions, level (mandatory, recommended, conditional, advisory, not-applicable), severity, exception policy, misapplication warnings, verification, evidence and sources. Mandatory security rules cannot be waived. `principles/rule-exceptions.json` records time-limited, approved waivers; compliance requirements cannot be waived.
- `principles/policies/minimum-sufficient-implementation.md`: a 13-step decision order and explicit rejection conditions. The simplest implementation that passes every mandatory requirement wins; line count never overrides validation, security, error handling or resource safety.
- `compliance/`: 24 frameworks classified by instrument type (law, regulation, subordinate rules, regulator direction, standard, certification framework, attestation, contractual standard, voluntary framework, policy mandate) and binding force. 15 packs hold 210 requirements with commencement status, applicability conditions, engineering controls, verification, interpretation risk and a legal-review flag. Packs cover GDPR, UK GDPR, India DPDP Act and Rules 2025, CERT-In directions, CCPA/CPRA, HIPAA, PCI DSS, SOC 2, ISO/IEC 27001 and 27701, NIST CSF 2.0, NIST SSDF, the EU AI Act, WCAG 2.2 and related accessibility obligations. Jurisdiction files list their frameworks.
- `languages/registry.json`: 594 languages from a pinned Tree-sitter language pack (`xberg-io/tree-sitter-language-pack`, MIT, commit `6d371e7`) with per-grammar repository, revision, licence and evidence, 95 baseline profiles, toolchains and six maturity levels. Declared maturity must equal the level the evidence supports; a parser alone is never specialist support. 21 grammar licences are flagged for human review.
- `languages/ecosystems/python-web-frameworks.json` and three `python-engineering` references: an implementation-level Flask reference, a framework-selection matrix and coverage of async and other frameworks (16 frameworks, classified by execution model and role, no universal winner).
- `e2 validate rules`, `e2 validate compliance` and `e2 validate languages`, with unit tests and an integration test that rejects a misclassified instrument, overstated language maturity and waivers of not-waivable rules and compliance requirements.
- 161 registry sources with freshness records; 39 scenarios tagged to rules, compliance packs and languages (698 in total).

### Changed (engineering rules, compliance and language intelligence)
- `evidence/skill-source-map.yaml` (version 3) separates the core `map:` (one source per labelled core practice) from `supporting:` sources integrated by the external audit. Readers use the union.
- Specialist language maturity now needs the language in the skill's declared scope or discussed repeatedly, matched as a whole token. Fortran, R and Scala were downgraded from specialist/evaluated to tool-aware because their skills mention them only in passing.
- Registry currency: OWASP ASVS points to 5.0.0 and SLSA to specification v1.2; the OWASP Top 10 record points to its 2025 edition record.

### Fixed (skill re-review)
- Restored eight Core-practices Must lines (seven finance skills, CLM-068; architecture-engineering, CLM-076) that had been overwritten by review notes, and the matching claim `practice` text.
- general-ledger-period-close: the annual impairment test now follows IAS 36.10.
- rag-engineering: graph community summaries carry the intersection of their sources' access controls, built per access partition.
- model-serving-inference: TGI is recorded as archived (read-only since 2026-03-21).
- python-engineering: framework kinds match the registry, the broken registry pointer is fixed, and DRF's Python support is corrected to 3.10+.

### Added (knowledge completeness and production-readiness remediation)
- Eleven specialist skills justified by `audit/technology-coverage.json`: `java-engineering` (Java and Kotlin), `go-engineering`, `c-cpp-engineering`, `dotnet-engineering`, `gcp-engineering`, `mongodb-engineering`, `mysql-engineering`, `redis-engineering`, `partitioned-nosql-engineering` (Cassandra and DynamoDB), `kafka-engineering` and `spark-engineering`, each with references and baseline, edge-case and tradeoff scenarios. Flink is a `stream-processing` reference. Other assessed technologies are deferred with reasons in the roadmap.
- References from the external audit: MCP tool servers and agent change hygiene (`agent-engineering`), browser QA evidence (`testing-engineering`) and a security finding contract (`secure-code-review`).
- `skills/routing.json`: nine-layer routing graph with parents and selection signals for every specialist.
- Evidence: evidence classes (`source-types.json`), claim-level traceability (`claims.jsonl`), source lifecycle and freshness records (`source-freshness.json`), per-file external audit records for 14 skill repositories (`external-audit/`) with a generated coverage matrix, expert review governance (`expert-reviews.json`, no reviews performed yet), and new registry and third-party records including the MCP specification.
- `audit/gap-register.json`: the remediation gap register with owner area, severity, correction, verification and status.
- CLI: `e2 validate` gains `routing`, `external`, `claims`, `freshness`, `reviews`, `audit` and `docs`; new commands `e2 counts [--write]`, `e2 build-coverage-matrix` and `e2 check-freshness [--network] [--report]`. `e2 score` records run metadata, hard-gate verdicts and evaluation maturity. Existing commands and exit codes are unchanged.
- Checks for playbook/workflow drift, workflow completion records and handoffs, sector and jurisdiction mappings, and a 20 KB `SKILL.md` limit. The exporter refuses symlinks inside source skills.
- 13 regression tests; CI export smoke test for all four targets; the scheduled source workflow now also uploads a freshness report.
- Protocol sections on host enforcement limits, agent safety boundaries and conflict resolution; every entry point and adapter now loads `professional-foundations` before `engineering-foundations`.

- External audit completed for every skill-like file in the 14 audited repositories: 3,107 records with explicit depth (387 content, 2,719 metadata, 1 listing) and decisions. The 259 deferred-roadmap capabilities are tracked as GAP-031. `e2 validate external` now rejects `status: complete` when a skill-like file is unrecorded or inventory counts disagree with the records (regression test added).
- Claims CLM-056 to CLM-064 verify version-sensitive facts against official documentation or upstream source tags: MySQL replica applier defaults, Redis lazy-free defaults, the `BACKUP` command family and licence history, Valkey's origin and licence, Kafka 4.4 client, broker and MirrorMaker 2 defaults, Spark real-time mode versions and MongoDB Queryable Encryption query types.

### Added (knowledge depth and integrity remediation)
- Principles: all 26 rewritten to a common A?N structure (purpose, scope, procedure, worked example, failure modes, review criteria, precedence and related skills) with governance metadata in `principles/index.json`, 78 principle scenarios and `e2 validate principles`.
- Claims: every `**Must:**` practice is traced to a claim (195 new practice claims, 264 in total as of this release); verified claims record how they were verified; E2 recommendations need a rationale and a source. 30 Must practices that overstated their sources were reworded.
- Skill content reviews: an 18-dimension rubric (`audit/skill-quality-rubric.json`) and 200 reviews (`audit/skill-reviews.json`) bound to SHA-256 hashes of every reviewed file, with `e2 validate skill-reviews` and `e2 quality-report`. Reviews are internal and AI-assisted, not expert sign-off. Defects the reviews found were fixed, including eight generic skill triggers and three oversize `SKILL.md` files.
- External audits: every covered-by-existing decision now compares content and cites resolving E2 section anchors; per-audit inspection stages and nested licence files are recorded. `evidence/external-discovery.json` lists 16 repositories found but not inspected.
- Freshness: 404 source records classified by risk, volatility, version sensitivity and legal significance with capped review intervals; `e2 impact --source <id>` lists every dependent claim, skill, reference, workflow, evaluation, sector, jurisdiction and principle.
- Workflow semantics v2 (`playbooks/semantics/`): process-specific owners, completion criteria, failure actions, transitions and risk-tiered gates; instance validation covers skipped branches and high-risk not-applicable gates.
- Evaluations: optional `adversarial`, `recovery` and `multi-step` categories (36 new scenarios, 659 in total); six security skills must have an adversarial scenario.
- Expert review domains for cybersecurity, banking and insurance (no reviews performed).
- CI: validation on Ubuntu and Windows, `cargo deny` and checksum-verified gitleaks secret scanning.
- Seven negative regression tests for the new validators (55 tests in total).

### Fixed
- Dates such as 2026-02-30 were accepted by the date validator.
- Reported paths used `\` on Windows.

### Changed
- Corrected the Redis licence wording, which implied a 7.8 open-source line; listed Redis lazy-free defaults exactly; stated the Spark real-time mode versions.
- Corrected inconsistent foundation routing across `AGENTS.md`, the protocol, the skills index, the selection guide and adapters.
- README and implementation status now use generated inventory counts and distinguish implemented, validated, tested and independently reviewed work.

### Added
- Rule strength: every core practice is marked **Must** (gate, never compromised), **Should** (default, deviations reported) or **Consider** (judgement), derived from its evidence class. The validator and tests check the labels against the evidence; they do not check or enforce agent behaviour.
- `humanized-writing` skill for plain, specific and accurate documentation and user-facing text.
- `codebase-knowledge-acquisition` skill for evidence-backed mapping of unfamiliar codebases before changing them.
- `latest-compatible-dependencies` skill for keeping dependencies, runtimes, CI actions and tools on the latest stable, compatible and tested versions.
- Eight source records (plain-language guidelines, Google developer style, Wikipedia signs of AI writing, C4 model, Diátaxis, Semantic Versioning, endoflife.date, OSV) and nine evaluation scenarios.
- Selection-guide routes for dependency currency, codebase onboarding and documentation writing.
- 54 specialist skills, each with reference files for detailed material:
  - **Security:** threat modelling, secure code review, web and API security, identity and access, security testing, secrets, software supply chain, container/Kubernetes and cloud security, vulnerability management, security incident response, and LLM/agent security.
  - **Software engineering:** specification-driven development, domain-driven design, technical debt, root-cause analysis, concurrency, memory and resources, incident management and production readiness.
  - **Cloud and platform:** AWS, Azure, cloud cost, storage, disaster recovery, capacity planning, Kubernetes, containers, infrastructure as code and platform engineering.
  - **Data:** data quality, stream processing, data modelling and PostgreSQL.
  - **AI and ML:** AI approach selection, classical ML, MLOps, deep learning, computer vision, NLP, model serving, information retrieval, RAG and LLM evaluation.
  - **Application:** frontend, mobile, backend, TypeScript, Rust and Python.
  - **Science:** statistics, research methodology and numerical methods.
- Deeper versions of 25 existing skills: new reference files, expanded workflows, verification and failure modes, and specialist routing tables in `security-engineering`, `cloud-platform-engineering`, `data-engineering`, `database-engineering`, `ml-engineering` and `scientific-computing`.
- 162 new and 75 rewritten evaluation scenarios (567 in total).
- A "Specialist capabilities" section in the selection guide.
- 14 source records for the fixed third-party corpus.
- Verification and deepening pass:
  - 105 business, design, quality and physical-engineering skills rewritten to specialist depth, with worked examples, decision tables and linked reference files: finance, audit and governance; strategy and operations; marketing, brand and SEO; sales and revenue operations; customer service; people; supply chain; software design; quality and assurance; physical engineering. There are now 283 reference files.
  - The 79 specialist and deepened engineering skills were rechecked against current primary documentation, and version-sensitive facts were corrected. Examples: password length and session rules in current digital identity guidance, RSA/ECC deprecation dates, Lambda and Azure Functions limits, PostgreSQL behaviour by version, scikit-learn 1.10 and MLflow 3 APIs, the ONNX exporter default, React 19 and TypeScript 6 changes, and the five DORA metrics.
  - Python, TypeScript, Rust and C code examples were run or compiled where a toolchain was available; failures and wrong worked numbers were fixed.
  - Every `SKILL.md` is now at most 20 KB. `testing-engineering` maps to five sources.
  - 188 source records added (312 in total), chosen from standards, regulators, official documentation, peer-reviewed research and open textbooks. Paid standards are described from public overview pages only, and their registry caveats say so.
  - 369 evaluation scenarios rewritten to match the deeper content (567 in total).
  - A six-scenario blind pilot comparing answers with and without skills, recorded in `evaluations/pilot-2026-12.md`.
- `THIRD_PARTY_NOTICES.md` and `evidence/third-party-sources.yaml`, recording the licence, licence evidence, inspected material, treatment and integrated skills for each third-party source. E2 reproduces no third-party text, code or assets.
- Validator checks:
  - every file in a skill folder is linked from that skill;
  - no symlinks are allowed inside `skills/`;
  - every third-party source record names a registered source, records `reproduction: none`, and points only to existing skills.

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
