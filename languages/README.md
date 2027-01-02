# Language intelligence

E2 recognises hundreds of languages without writing a shallow skill for each one. [`registry.json`](registry.json) separates three things:
- **Recognition:** names, aliases, extensions and filenames.
- **Grammar registration:** a pinned Tree-sitter grammar in the language pack. E2 records it for recognition and provenance; registration alone does not mean E2 parses or analyses that language.
- **Engineering depth:** a profile, a recorded toolchain and specialist skills.

```mermaid
flowchart LR
    R[recognised<br/>id, aliases, extensions] --> P[grammar-registered<br/>pinned grammar]
    P --> F[profiled<br/>baseline profile]
    F --> T[tool-aware<br/>formatter or linter, tests,<br/>package or build, compiler]
    T --> S[specialist<br/>validated specialist_evidence]
    S --> E[evaluated<br/>successful recorded run<br/>bound to current skill content]
```

**Parser availability is not expertise.** Maturity is computed from evidence by `e2 validate languages`, and the declared value must equal the computed one:
- A language with a grammar but no profile is only *grammar-registered*. This level was called `parsed` before 2027-01; it was renamed because E2 does not parse code with these grammars.
- *Specialist* requires at least one validated `specialist_evidence` entry that names a file inside a listed specialist skill:
  - `skill-scope`: the skill's `SKILL.md` description names the language;
  - `reference`: a `references/` file whose title names the language and has at least 400 words;
  - `section`: a level-2 or level-3 heading naming the language with at least 300 words beneath it.

  `interop` entries record guidance that covers only a language boundary (for example Zig, Nim, Crystal and D through the C ABI, or Objective-C from Swift). They are validated but never make a language specialist. Mention counts no longer count as evidence.
- *Evaluated* requires more than a scenario definition. A recorded run (`evaluations/<run>/results.json`) of a scenario tagged with the language must be bound to the specialist skill (`metadata.skill_version` starts with `<skill>@`) and meet the rubric success criterion: treatment condition, complete run metadata, no hard-gate failure and every outcome dimension at least 3. Baseline, failed or low-scoring runs do not count.
- Six languages are currently *evaluated* (Rust, Java, Go, TypeScript, C and C#) from [languages-2027-01](../evaluations/languages-2027-01.md). `evaluated` means a specialist skill produced a passing treatment run; it does not mean the skill beat the baseline, which is reported separately in that write-up. Run-level currency is checked: run metadata records `skill_content_sha256`, a SHA-256 over the skill's `SKILL.md` and `references/*.md` (LF-normalised; see `skill_content_hash` in `src/governance.rs`). If the skill changes, the run no longer counts and `validate languages` reports the evaluation as stale until it is re-run. For the two 2027-01 runs, the hash was derived afterwards from the git tree at each run's recorded `source_version`, not captured at run time.

## Sources and provenance

- **Grammar inventory.** It comes from [`xberg-io/tree-sitter-language-pack`](https://github.com/xberg-io/tree-sitter-language-pack) (MIT), pinned to a commit recorded in `pack.pinned_commit`. That repository was formerly `kreuzberg-dev/…` and `Goldziher/…`. Each grammar records its own repository, pinned revision, licence and licence evidence, because grammars in one pack do not share a licence.
- **Grammar licences.** These were read from each grammar's licence file at the pinned revision and cross-checked against the pack's declarations. Disagreements, unknowns and manifest-only licences are listed in `licence_review_required` for human review. E2 records grammars for recognition and provenance and does not redistribute them.
- **Names, aliases and extensions.** Extensions and filenames were synchronised from GitHub Linguist `languages.yml` at the commit recorded in `extension_source`. Each entry received the extensions of the Linguist language that has the same name, id or alias. Existing entries were kept. Alias-only matches that would have copied another language's extensions (zsh and Octave) and XML's `.rs` are excluded, and the reasons are recorded in `extension_source.exclusions`. Categories for languages without an E2 profile are Linguist defaults, which is why many are `other`.

## Detection accuracy

[`detection-evaluation.json`](detection-evaluation.json) records `e2 evaluate-detection` run against Linguist's labelled `samples/` corpus at the same commit. That corpus has 1,919 files in 314 languages that map to E2. Files in 485 other Linguist languages that E2 does not list were skipped. The report stores file paths and outcomes only; the corpus itself is not redistributed, because its samples have mixed licences.

| Outcome | Files |
|---|---|
| Correct, single candidate | 1,643 (85.6%) |
| Ambiguous, label among candidates | 253 |
| Ambiguous, label missing | 0 |
| Wrong | 17 (0.9%) |
| Unknown | 6 |

When the detector names a single language, it is right 99.0% of the time, and the true label is among the candidates for 98.8% of files. The remaining errors are mostly label granularity: Linguist files re2c sources under C++, zsh scripts under Shell, and some PL/SQL and T-SQL samples contain only portable SQL. Shebang-only Scala scripts are reported as Bash.

**Caveat.** Extensions and the corpus come from the same project, so extension recognition is partly circular. The meaningful part of the measurement is how content markers resolve ambiguous extensions. Rerun the command after changing `MARKERS` in `src/detect.rs` or the registry:

```text
e2 evaluate-detection --corpus <linguist>/samples --report languages/detection-evaluation.json --source <pinned samples URL>
```
- **Languages with no grammar in the pack.** These are listed in `no_grammar` (for example SMT-LIB, Octave, Chisel, Bluespec and JSON Schema) and stay at most *recognised* or *profiled*.

## Profiles

`required_languages` is the minimum coverage target. It spans mainstream, formal-methods, scientific, legacy, hardware-description, shell, configuration, policy, query, interface-definition and markup languages, and each entry has a baseline profile:
- purpose, paradigms and type system;
- memory and runtime model, error handling and concurrency;
- security and performance notes;
- common pitfalls, a toolchain, official documentation and known limitations.

Facts that could not be verified are recorded as `unknown` rather than guessed.

Profiles are baseline guidance. Specialist skills, such as [python-engineering](../skills/python-engineering/SKILL.md), [rust-engineering](../skills/rust-engineering/SKILL.md) and [typescript-engineering](../skills/typescript-engineering/SKILL.md), extend them where deep, verified knowledge adds value. Specialist skills are prioritised by:
- adoption, risk and complexity;
- ecosystem and toolchain importance;
- how feasible it is to evaluate them.

## Ecosystems

- [`ecosystems/python-web-frameworks.json`](ecosystems/python-web-frameworks.json) classifies 16 Python web frameworks and libraries and compares them across 17 selection dimensions. Each entry includes maintenance evidence. Detailed guidance is in the python-engineering references, including [Flask](../skills/python-engineering/references/flask.md). No framework is declared a universal winner.

## Known gaps

- **Evaluation is thin.** Six languages are `evaluated`: Rust, Java, Go, TypeScript, C and C#. Each rests on one scenario with three blind-judged treatment runs in [languages-2027-01](../evaluations/languages-2027-01.md). The scenarios were not held out, the judges are AI, and TypeScript and Java showed no improvement over baseline. The other 19 specialist languages have no recorded run.
- **Shallow coverage remains** for Zig, Nim, Crystal, D and Objective-C (interop guidance only, so they are `tool-aware`), JavaScript (covered only through TypeScript and Node.js guidance, with no JavaScript-titled skill, reference or section, so it is `tool-aware`), and zsh, fish and AWK (baseline profiles). See [`../audit/technology-coverage.json`](../audit/technology-coverage.json).
- **Human review needed** for language profiles, toolchain facts and grammar licence assessments.
