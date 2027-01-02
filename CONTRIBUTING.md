# Contributing

## Contribution principles

- Prefer a precise, testable improvement over broad generic advice.
- Keep core guidance language- and vendor-neutral. Put ecosystem-specific material in focused extensions.
- Do not present an opinion, marketing claim or single benchmark as universal proof.
- Do not copy third-party content without verifying its license and attribution requirements.
- State limitations, prerequisites and failure modes.

## Governance and specialist review

Follow [`GOVERNANCE.md`](GOVERNANCE.md). Changes to legal, tax, finance, employment, privacy, security, safety-critical or regulated-sector guidance require appropriately qualified review within a declared scope. If no such reviewer is available, mark the content provisional and preserve human approval boundaries. Sector-specific work must use [`templates/SECTOR_EXTENSION.md`](templates/SECTOR_EXTENSION.md).

## Adding or changing a skill

Every skill must:
1. Have a lowercase-hyphenated directory and matching `name` in YAML frontmatter.
2. Have a concise `description` that helps an agent decide when to load it.
3. Define scope, inputs/context, workflow, decision criteria, verification, failure modes and output expectations.
4. Where guidance depends on external material, express its substance in the skill's `## Core practices` section in original wording, marked **Must:** (E1 standards, specifications, law), **Should:** (E2â€“E3 established or measured practice) or **Consider:** (E4â€“E5 heuristics) according to the source's evidence class. Record the source IDs from `evidence/source-registry.yaml` for the skill in `evidence/skill-source-map.yaml`. Do not add a references section or source names to `SKILL.md`; the skill text stays self-contained.
5. Include at least one evaluation scenario or update an existing one.
6. Avoid duplicating the universal constitution unnecessarily.
7. Distinguish mandatory requirements from recommendations and hypotheses.
8. Stay within 20 KB (`SKILL.md` is loaded whole). Move detail into linked files under `references/`; every file in the skill directory must be linked.
9. Have an entry in `skills/routing.json`, a row in `skills/README.md` and a route in `skills/SELECTION.md`. A specialist skill declares its parent skills and selection signals; each parent must name the specialist, and the specialist must name its parent. `e2 validate routing` rejects orphans and parent cycles.
10. Have baseline, edge-case and tradeoff scenarios that test execution (for example tuning a real query plan), not definitions.

## Evidence changes

When adding a source, record its publisher/author, source type, canonical URL, applicable domains, limitations, access date and redistribution status. Do not label a source `empirical` merely because it contains numbers. Describe the study design and scope where known.

- Significant, high-risk or version-sensitive recommendations get a record in `evidence/claims.jsonl` (`e2 validate claims`). A **Must** claim needs legal, normative or versioned official backing and verified status.
- Sources whose version matters get a record in `evidence/source-freshness.json`. A changed source opens a review; never rewrite skills automatically from upstream changes.
- An inspected external skill repository gets a per-file record in `evidence/external-audit/<source_id>.json`; regenerate the matrix with `e2 build-coverage-matrix`. Mark it `partial` unless every relevant file was read.
- Never mark expert review as approved for AI or self review (`evidence/expert-reviews.json`).

## Rules, compliance, languages and exports

- **Engineering rules** (`principles/engineering-rules.json`, see [`principles/README.md`](principles/README.md)): give a unique ID and name, rationale, applicability, exceptions, verification and source IDs. New rules stay `authored-unreviewed` until a qualified reviewer records otherwise. Tag the scenarios that exercise a rule with its ID in `evaluations/scenarios.jsonl`; `cargo run -- validate rules` reports untagged rules.
- **Compliance** (`compliance/`, see [`compliance/README.md`](compliance/README.md)): a framework without a pack needs a `pack_decision` (`covered-by-pack` with the covering requirement IDs, or `omitted`) and a reason. Every control maps to rules or records a `no_rule_reason`. Requirements that need legal interpretation keep their legal-review flag; do not clear it without a recorded review.
- **Languages** (`languages/registry.json`, see [`languages/README.md`](languages/README.md)): maturity is computed from evidence. `specialist` requires `specialist_evidence` naming a real skill section, and `evaluated` requires a successful recorded run bound to the current skill content. When an extension is shared between languages, list it on each one. `cargo run -- detect-language <path>` then reports the ambiguity rather than guessing. After changing detection rules or extensions, re-run `cargo run -- evaluate-detection --corpus <linguist>/samples --report languages/detection-evaluation.json` against the labelled corpus described in the languages README.
- **Domain coverage** (`audit/domain-coverage.json`): map each subdomain to skills and signal terms. `validate audit` recomputes the state from evidence. Declare only the state it computes, and name a gap for anything below `documented`.
- **Host compatibility results** (`compatibility/results/*.json`): record only behaviour a saved trace shows. Use `null` for checks the scenario did not exercise, list limitations, and remove local paths and identities from traces.
- **Exports**: a selective export includes the foundation skills and the routing parents of each selected skill. Pass `--no-dependencies` only when the host already provides them. Check an export end to end with `cargo run -- export --target <host> --repository <dir> --skills <name>`.
- **Gaps**: record a gap you cannot close in `audit/gap-register.json`. Use `done` only with evidence, and `deferred` only with a reason.
- **Engineering intelligence** (`intelligence/`, see [`intelligence/README.md`](intelligence/README.md)): record each gate result with dated evidence; `validate intelligence` derives the decision state and rejects a record that claims more. Only a named human reviewer can set `approved` or authorise an exception, and AI or automated reviewers are rejected. Leave `human_review` pending until that review happens. New quality controls need a tier, a trigger from the listed traits unless they are baseline, and existing skills and rules.

## Validation

Run:

```bash
cargo run -- validate
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

Requires a current stable Rust toolchain (install with [rustup](https://rustup.rs)); CI uses the latest stable release. `cargo run -- validate` runs every offline check; name one to run it alone, for example `cargo run -- validate links`. `cargo run -- check-sources --network` optionally checks remote URL reachability. `validate evaluations` checks the scenario inventory and does not invoke an agent; score recorded runs with `cargo run -- score --input results.json --output summary.json` (see [`evaluations/README.md`](evaluations/README.md)). After editing a playbook, regenerate the workflow specs with `cargo run -- build-workflows`. Run `cargo run -- --help` for every command.

Review the generated report manually. These checks repository structure and scenario metadata; they do not establish that the advice is correct or that an AI agent follows it.

## Pull request checklist

- [ ] Scope and intended user are clear.
- [ ] No unsupported universal claims.
- [ ] Sources and licensing are checked.
- [ ] Limitations and counterexamples are included.
- [ ] Evaluation scenario is present or updated.
- [ ] Validation scripts pass.
- [ ] Documentation and examples are consistent.
