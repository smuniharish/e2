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
4. Where guidance depends on external material, express its substance in the skill's `## Core practices` section in original wording, marked **Must:** (E1 standards, specifications, law), **Should:** (E2–E3 established or measured practice) or **Consider:** (E4–E5 heuristics) according to the source's evidence class. Record the source IDs from `evidence/source-registry.yaml` for the skill in `evidence/skill-source-map.yaml`. Do not add a references section or source names to `SKILL.md`; the skill text stays self-contained.
5. Include at least one evaluation scenario or update an existing one.
6. Avoid duplicating the universal constitution unnecessarily.
7. Distinguish mandatory requirements from recommendations and hypotheses.

## Evidence changes

When adding a source, record its publisher/author, source type, canonical URL, applicable domains, limitations, access date and redistribution status. Do not label a source `empirical` merely because it contains numbers. Describe the study design and scope where known.

## Validation

Run:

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

Requires Python 3.10+ and the standard library only; CI runs Python 3.10, 3.11 and 3.12. `python scripts/check_source_links.py --network` optionally checks remote URL reachability. `run_evaluations.py` validates the scenario inventory and does not invoke an agent; score recorded runs with `python scripts/score_evaluation.py --input results.json --output summary.json` (see [`evaluations/README.md`](evaluations/README.md)).

Review the generated report manually. These scripts check repository structure and scenario metadata; they do not establish that the advice is correct or that an AI agent follows it.

## Pull request checklist

- [ ] Scope and intended user are clear.
- [ ] No unsupported universal claims.
- [ ] Sources and licensing are checked.
- [ ] Limitations and counterexamples are included.
- [ ] Evaluation scenario is present or updated.
- [ ] Validation scripts pass.
- [ ] Documentation and examples are consistent.
