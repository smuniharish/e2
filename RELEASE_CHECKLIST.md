# Release checklist

A release is ready only when the applicable checks below are complete and the release notes state any exception. A checked box means evidence exists; it is not a statement of intent.

## Repository integrity

- [ ] `VERSION`, README and CHANGELOG agree.
- [ ] Skill count, source count, principle count and scenario count are generated or cross-checked against actual files.
- [ ] Every skill has valid metadata, complete required sections, source mappings and baseline/edge-case/tradeoff scenarios.
- [ ] Every process playbook has a matching machine-readable workflow definition, validated steps, role assignments, decision gates and completion contract.
- [ ] Cross-process interfaces have owners, evidence-bearing handoff contracts and receiving acknowledgements.
- [ ] Workflow execution records reject unsupported completion states and incomplete approval records.
- [ ] No stale paths, broken local Markdown links, orphaned files or unreferenced skills remain (except documented intentional assets).
- [ ] Exporter behavior is tested for all supported targets, including preservation of existing user instructions.
- [ ] `e2 validate routing` passes: every skill is routed, specialists name parents and signals, no cycles, and all entry points put `professional-foundations` first.
- [ ] Inventory counts in README and IMPLEMENTATION_STATUS were regenerated with `e2 counts --write` (`e2 validate docs`).
- [ ] No `SKILL.md` exceeds 20 KB; detail lives in linked references.
- [ ] Security review covers path traversal, overwrite behavior, symlinks, untrusted skill names, output permissions and secret handling.

## Evidence and licensing

- [ ] Every source has identity, publisher, canonical URL, evidence class, caveat and redistribution status.
- [ ] Current editions and material changes have been checked for sources used in high-impact guidance.
- [ ] Third-party text, code, images, logos and datasets have documented reuse rights and required notices.
- [ ] `e2 validate claims`, `freshness`, `external` and `reviews` pass, and overdue reviews are triaged rather than suppressed.
- [ ] The latest `e2 check-freshness --network` report has been reviewed; every `changed` source has an impact decision.
- [ ] External audit records marked `partial` are described as partial in release notes.
- [ ] Expert review states are accurate; nothing self- or AI-reviewed is recorded as approved.
- [ ] No source metadata check is misrepresented as a successful remote reachability or legal review.

## Quality and evaluation

- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo run -- validate`, `cargo test` and CI pass on the current stable Rust toolchain.
- [ ] Agent discovery/activation smoke tests are completed on explicitly pinned versions of each claimed host.
- [ ] Baseline/treatment evaluations use comparable settings, repeated runs and independent review.
- [ ] Hard-gate failures, missing data, evaluator disagreements and negative results are reported.
- [ ] Held-out variants test generalization beyond the published scenario prompts.
- [ ] Domain experts review high-impact skill families within their declared sector/jurisdiction scope.
- [ ] Sector lifecycle matrices are instantiated for the actual site/product/process and validated by qualified owners.
- [ ] Jurisdiction-specific obligations are checked against current primary sources, effective dates and qualified local review; starter packs are not treated as legal conclusions.
- [ ] Host compatibility scenarios are run against pinned product/model versions and actual results are retained; scenario inventory alone is not evidence of compatibility.

## Operations and publication

- [ ] Maintainer/reviewer ownership and security contact are current.
- [ ] Deprecation, migration and compatibility notes are documented.
- [ ] Known limitations and unsupported claims are visible in README and release notes.
- [ ] Release tag and artifact checksums are recorded after publication.
- [ ] Post-release issue triage and source-maintenance ownership are assigned.

## Evidence record

For each release, retain a dated record of commit/ref, tool versions, commands, test output, agent/model versions, evaluation methodology, reviewer roles, source-review date and unresolved risks. Do not include secrets or personal data.
