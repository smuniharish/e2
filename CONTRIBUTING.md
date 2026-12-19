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
4. Link to relevant source IDs in `evidence/source-registry.yaml` where claims depend on external material.
5. Include at least one evaluation scenario or update an existing one.
6. Avoid duplicating the universal constitution unnecessarily.
7. Distinguish mandatory requirements from recommendations and hypotheses.

## Evidence changes

When adding a source, record its publisher/author, source type, canonical URL, applicable domains, limitations, access date and redistribution status. Do not label a source `empirical` merely because it contains numbers. Describe the study design and scope where known.

## Validation

Run:

```bash
python scripts/validate_repo.py
python scripts/run_evaluations.py
python scripts/check_local_links.py
python -m unittest discover -s tests -v
```

Review the generated report manually. These scripts check repository structure and scenario metadata; they do not establish that the advice is correct or that an AI agent follows it.

## Pull request checklist

- [ ] Scope and intended user are clear.
- [ ] No unsupported universal claims.
- [ ] Sources and licensing are checked.
- [ ] Limitations and counterexamples are included.
- [ ] Evaluation scenario is present or updated.
- [ ] Validation scripts pass.
- [ ] Documentation and examples are consistent.
