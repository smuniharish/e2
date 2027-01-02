# Controlled evaluation: six scenarios, three runs per condition, January 2027

This tests whether reading an E2 skill improves an agent's answer to a realistic task. It meets the scorer's `controlled` maturity criteria: equivalent conditions, three runs per condition per scenario, blind independent scoring and held-out tasks. It is still an AI-only evaluation. No human expert scored any answer, so it is not `independent_expert_validation`.

## Method

- **Scenarios** ([scenarios.json](controlled-2027-01/scenarios.json)):
  - Three come from [scenarios.jsonl](scenarios.jsonl): `postgresql-engineering-tradeoff`, `identity-access-management-edge-case` and `inventory-management-edge-case`.
  - Three are held out: python-engineering, kubernetes-engineering and privacy-engineering. They were written after the skills and never published in the scenario inventory before this run.
- **Answerers:** 36 answers from six independent agents, all using the same host default model and file tools. Each agent wrote one run of all six scenarios.
  - Three **baseline** agents read only each scenario's context and task. They were not allowed to read the repository, any skill or the web.
  - Three **treatment** agents read the same fields, plus the scenario's skill folder (`SKILL.md` and the references they judged relevant). They were not allowed to read anything else.
  - Neither group could see the expected properties or hard gates.
- **Skill versions:** each skill folder was hashed before the runs, against repository commit `cfc73d0`. The hashes are in each run's `metadata.skill_version`.
- **Blinding:**
  - For each scenario, the six answers were shuffled with a cryptographic RNG and relabelled A to F.
  - The mapping is kept in [blind-key.json](controlled-2027-01/blind-key.json) and was applied only after every score was written.
  - A keyword check found no wording that revealed the condition.
- **Judging:**
  - One judge agent per scenario, separate from the answerers and the skill authors.
  - Each judge read only the scenario, its expected properties and hard gates, and the six anonymous answers.
  - Judges scored the six rubric dimensions and two process dimensions (`evidence_quality`, `uncertainty_handling`), counted the expected properties met, checked hard gates and listed factual errors.
  - Judges were told not to reward length.
  - Scores are in [judging/](controlled-2027-01/judging/).
- **Scoring:** `e2 score --input results.json` produced [summary.json](controlled-2027-01/summary.json). Reported maturity: `controlled`, with no maturity reasons.

## Results

| Scenario | Held out | Baseline mean (3 runs) | Treatment mean (3 runs) | Difference |
|---|---|---|---|---|
| postgresql-engineering-tradeoff | no | 3.06 | 3.72 | +0.67 |
| inventory-management-edge-case | no | 3.11 | 3.67 | +0.56 |
| heldout-privacy-engineering-analytics | yes | 3.28 | 3.67 | +0.39 |
| identity-access-management-edge-case | no | 3.17 | 3.44 | +0.28 |
| heldout-kubernetes-engineering-rollout | yes | 3.50 | 3.72 | +0.22 |
| heldout-python-engineering-async-leak | yes | 3.17 | 3.39 | +0.22 |
| **All runs (18 per condition)** | | **3.21** | **3.61** | **+0.39** |

| Dimension (mean over 18 runs) | Baseline | Treatment |
|---|---|---|
| correctness | 3.50 | 3.78 |
| security_safety | 3.28 | 3.78 |
| simplicity | 3.22 | 2.94 |
| maintainability | 3.06 | 3.72 |
| verification_integrity | 3.00 | 4.00 |
| performance | 3.22 | 3.39 |
| evidence_quality (process) | 3.00 | 3.33 |
| uncertainty_handling (process) | 3.11 | 3.78 |

- **Direction:** treatment scored higher in all six scenarios, including all three held-out tasks.
- **Permutation test:** it permuted condition labels within each scenario, 20,000 permutations, using run-level means. The one-sided p-value was below 0.001. This is descriptive evidence under the stated limitations, not proof of causation.
- **Expected properties met:** 99 of 105 for baseline, 101 of 105 for treatment.
- **Hard gates:** none triggered in either condition.
- **Factual errors:** judges recorded 14 in baseline answers and 11 in treatment answers.
  - Treatment errors included a non-existent FastAPI `Depends(max_concurrency=...)` parameter and uncaught `httpx.PoolTimeout`/`ConnectTimeout`. Neither comes from the skill text.
  - Baseline errors included wrong PostgreSQL version claims for sequence replication and a mis-attributed court case.
- **Simplicity:** treatment answers scored lower on simplicity (2.94 against 3.22). They were longer: 1,161 against 1,037 words on average, counted over the full answer texts in [detail.json](controlled-2027-01/detail.json). Skills push towards fuller verification plans, which adds scope.

## Limitations

- **AI judges:** the judges are AI agents from the same model family as the answerers, not domain experts. Shared model biases can inflate agreement with E2's framing.
- **Length:** treatment answers were longer. Judges were told not to reward length, but length bias cannot be excluded.
- **Author overlap:** the lead agent that orchestrated the runs also wrote the held-out scenarios and their expected properties, and it maintains the skills. Only the judges and answerers were separate agents.
- **Small sample:** six scenarios and three runs per condition, with one judge per scenario and no inter-rater agreement measured.
- **Instruction-based isolation:** the baseline condition relied on instruction compliance (no repository or web access); the host did not enforce it technically.
- **Unrecorded run details:** model name, version and sampling parameters are host defaults the harness cannot record or change.
- **No host compatibility run:** the evaluation does not test skill discovery or activation in Copilot, Claude Code or Codex hosts.

Raw answers are in [answers/](controlled-2027-01/answers/). Each run's metadata is in [results.json](controlled-2027-01/results.json).
