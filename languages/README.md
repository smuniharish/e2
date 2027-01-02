# Language intelligence

E2 recognises hundreds of languages without writing a shallow skill for each one. [`registry.json`](registry.json) separates three things:
- **Recognition:** names, aliases, extensions and filenames.
- **Parsing:** a pinned Tree-sitter grammar.
- **Engineering depth:** a profile, a recorded toolchain and specialist skills.

```mermaid
flowchart LR
    R[recognised<br/>id, aliases, extensions] --> P[parsed<br/>pinned grammar]
    P --> F[profiled<br/>baseline profile]
    F --> T[tool-aware<br/>formatter or linter, tests,<br/>package or build, compiler]
    T --> S[specialist<br/>skill names the language]
    S --> E[evaluated<br/>tagged scenario for that skill]
```

**Parser availability is not expertise.** Maturity is computed from evidence by `e2 validate languages`, and the declared value must equal the computed one:
- A language with a grammar but no profile is only *parsed*.
- *Specialist* requires an E2 skill whose SKILL.md gives guidance for that language.
- *Evaluated* additionally requires an evaluation scenario tagged with the language and run against that skill.

## Sources and provenance

- **Grammar inventory.** It comes from [`xberg-io/tree-sitter-language-pack`](https://github.com/xberg-io/tree-sitter-language-pack) (MIT), pinned to a commit recorded in `pack.pinned_commit`. That repository was formerly `kreuzberg-dev/…` and `Goldziher/…`. Each grammar records its own repository, pinned revision, licence and licence evidence, because grammars in one pack do not share a licence.
- **Grammar licences.** These were read from each grammar's licence file at the pinned revision and cross-checked against the pack's declarations. Disagreements, unknowns and manifest-only licences are listed in `licence_review_required` for human review. E2 records grammars for recognition and provenance and does not redistribute them.
- **Names, aliases and extensions.** These are cross-checked with GitHub Linguist. Categories for languages without an E2 profile are Linguist defaults, which is why many are `other`.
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

- **No E2 specialist skill yet** for hardware description languages (Verilog, SystemVerilog, VHDL, Chisel, Bluespec) or for several mainstream languages, including Ruby, PHP, Dart, Elixir, Haskell, OCaml, Zig and Julia. These languages are profiled only. See [`../audit/technology-coverage.json`](../audit/technology-coverage.json).
- **Human review needed** for language profiles, toolchain facts and grammar licence assessments.
