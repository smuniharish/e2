# Language specialist evaluation: six languages, three runs per condition, January 2027

This tests whether reading an E2 language specialist skill improves an agent's answer to a realistic language-specific task. Each scenario is tagged with one language, so a passing treatment run sets that language's computed maturity to `evaluated` (see [languages/README.md](../languages/README.md)). The scorer reports this as `pilot` maturity, not `controlled`, because the scenarios are not held out. It is an AI-only evaluation: no human expert scored any answer.

## Method

- **Scenarios** ([scenarios.json](languages-2027-01/scenarios.json)): one for each of rust-engineering, java-engineering, go-engineering, typescript-engineering, c-cpp-engineering and dotnet-engineering. Each has a concrete defect context, five expected properties, hard gates and rule tags.
- **Answerers:** six agents, each using the host default model, produced 36 answers. Each agent wrote one run of all six scenarios.
  - Three **baseline** agents read only each scenario's context and task.
  - Three **treatment** agents read the same fields plus the scenario's skill folder.
  - Neither group saw the expected properties or hard gates.
- **Skill versions:** each skill folder was hashed at repository commit `fe8c9da`. The hashes are in `metadata.skill_version`.
- **Blinding:** per scenario, the six answers were shuffled with a cryptographic RNG and relabelled A to F. The mapping in [blind-key.json](languages-2027-01/blind-key.json) was applied only after all scores were written.
- **Judging:** one judge agent per scenario, separate from the answerers and the skill authors. Each judge read only the rubric, the scenario and six anonymous answers, and scored on the rubric's 0–4 scale. Scores are in [judging/](languages-2027-01/judging/). Per-answer properties, factual errors and hashes are in [detail.json](languages-2027-01/detail.json); answers are in [answers/](languages-2027-01/answers/).
- **Discarded first judging round:** the first judge prompt wrongly asked for a 1–5 scale, which conflicts with the rubric. Those scores were discarded, not rescaled, and all six scenarios were re-judged blind on 0–4. Only the second round is recorded here.
- **Scoring:** `e2 score --input results.json` produced [summary.json](languages-2027-01/summary.json). Maturity is `pilot`, with the reason "no held-out task".

## Results

| Scenario | Baseline mean | Treatment mean | Difference | Treatment runs passing |
|---|---|---|---|---|
| go-engineering-concurrency-leaks | 3.61 | 3.94 | +0.33 | 3/3 |
| dotnet-engineering-httpclient-exhaustion | 3.17 | 3.56 | +0.39 | 3/3 |
| rust-engineering-parser-untrusted-input | 3.06 | 3.44 | +0.39 | 3/3 |
| c-cpp-engineering-length-overflow | 3.17 | 3.22 | +0.06 | 3/3 |
| java-engineering-money-precision | 3.00 | 3.00 | 0.00 | 3/3 |
| typescript-engineering-boundary-types-xss | 3.67 | 3.61 | −0.06 | 3/3 |
| **All runs (18 per condition)** | **3.28** | **3.46** | **+0.18** | **18/18** |

| Measure (18 runs per condition) | Baseline | Treatment |
|---|---|---|
| security_safety | 3.39 | 3.67 |
| maintainability | 3.22 | 3.56 |
| verification_integrity | 3.28 | 3.50 |
| correctness | 3.39 | 3.50 |
| performance | 3.22 | 3.39 |
| simplicity | 3.17 | 3.17 |
| evidence_quality (process) | 3.00 | 3.33 |
| uncertainty_handling (process) | 3.72 | 3.89 |
| Expected properties met | 82/90 | 83/90 |
| Factual errors found by judges | 19 | 9 |
| Hard-gate failures | 0 | 0 |
| Mean words | 1012 | 1148 |

One baseline Rust run scored 2 on a dimension and does not meet the success criterion. Every treatment run scored at least 3 on every dimension, with no hard-gate failure.

## Interpretation

- The effect is small: +0.18 on average, compared with +0.39 in [controlled-2027-01](controlled-2027-01.md). Mainstream-language baselines are already strong for this model.
- The clearest difference is accuracy. Judges found about half as many factual errors in treatment answers. This is a descriptive count from AI judges, not a verified error rate.
- The Java and TypeScript skills showed no measurable benefit on these tasks. These languages are `evaluated` because treatment runs passed, not because the skill improved the answer. Improving these two skills, or finding scenarios where they matter, is open work.

## Limitations

- **Not held out.** The orchestrator wrote the scenarios while the skills were visible, so they may suit the skills.
- **AI judges from the same model family** as the answerers. No human expert validated any score or factual-error claim, and no answer code was compiled or run.
- **Isolation is instruction-based.** Agents were told which files to read, but the host does not enforce this.
- **One scenario per language.** This is too little to generalise across the language's typical work.
- **Same orchestrator** designed the scenarios, ran the agents and assembled the results.
- **Metadata is self-reported.** The scorer checks that metadata is complete, not that it is true.
