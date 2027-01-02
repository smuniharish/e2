# Quality pipeline tiers: the minimum sufficient pipeline

Freshness: method-level guidance; tool candidates come from the language registry. Last reviewed 2027-01.

More checks do not automatically mean more assurance. Every control costs runtime, maintenance and attention. **A control belongs in the pipeline only when it addresses a risk the project actually has** (rule [ENG-TV-023](../../../principles/engineering-rules.json)).

## 1. Tiers

The controls and their triggers are defined in [intelligence/quality-controls.json](../../../intelligence/quality-controls.json).

| Tier | Meaning | Examples |
|---|---|---|
| Baseline | Expected in every maintained project | Formatting, linting, type checking where the language supports it, unit and regression tests, locked clean builds, secret scanning, review, documentation that changes with behaviour |
| Risk-triggered | Required when the project has the trait | Fuzzing and property tests for parsers; contract tests for independently deployed parties; load tests for networked services with performance requirements; accessibility tests for user interfaces; SBOM and provenance for released artefacts |
| Recommended | Valuable for the trait; skipping needs a reason | SAST for untrusted input; coverage as a gap finder; dead-code detection for long-lived code |
| Optional | Useful with a clear justification | Complexity metrics; reproducible builds |

## 2. Deriving the plan

1. Declare the project's traits and record the ones deliberately not claimed, with reasons. [intelligence/profiles/e2.json](../../../intelligence/profiles/e2.json) is an example.
2. Run `e2 quality-plan --profile <file>`. It lists the required, recommended and optional controls, tool candidates for each language, and the omitted controls with the reason each was omitted.
3. Compare the plan with the current pipeline:
   - A required control that is missing is a gap.
   - A present control that no trait requires is a candidate for removal.
4. Choose tools with the adoption gates. Prefer one tool per concern, and add a second only for assurance the first does not provide.
5. Revisit the plan when traits change, for example when the project adds a public API or starts parsing untrusted input.

## 3. Keeping expensive controls affordable

- Run mutation testing incrementally, on changed files or critical paths.
- Run fuzzing continuously or nightly, and keep a regression corpus in the normal test run.
- Run load and soak tests on release candidates rather than on every change.
- Treat coverage as a way to find untested risk, never as a merge target that invites assertion-free tests (ENG-TV-018).

## 4. What a passing pipeline means

A green pipeline shows that the selected controls found nothing they were designed to find. It does not prove correctness. **Report what ran, what was skipped and why, and the limitation of each control.**
