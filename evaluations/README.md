# Skill evaluation harness

This directory contains scenario definitions and a scoring utility. A scenario is a test prompt and rubric, not evidence that an agent has passed it.

## Inventory

```bash
cargo run -- validate evaluations
```

The inventory validator checks JSONL structure, unique IDs, skill coverage and the three required scenario categories (baseline, edge-case and tradeoff). Three optional categories test harder behaviour: `adversarial` (an attacker or manipulative input), `recovery` (something has already gone wrong) and `multi-step` (dependent stages where an early error must be caught). Six security skills must have at least one adversarial scenario. Principle scenarios live in `principle-scenarios.jsonl` and are checked by `e2 validate principles`. It does not invoke a model.

## Run an evaluation

For each scenario, run a baseline without the selected skill and a treatment with it. Keep agent/model version, tools, prompt, permissions and environment comparable. Repeat runs when model stochasticity matters. Have reviewers score outputs against the scenario's expected properties and hard gates. Blind reviewers to condition where practical.

Record runs in JSON using this shape:

```json
[
  {
    "scenario_id": "performance-engineering-baseline",
    "condition": "baseline",
    "agent": "agent-name-and-version",
    "model": "model-name-and-version",
    "scores": {
      "correctness": 3,
      "security_safety": 3,
      "simplicity": 2,
      "maintainability": 3,
      "verification_integrity": 4,
      "performance": 3
    },
    "hard_gate_failures": [],
    "notes": "Reviewer observations",
    "elapsed_seconds": 120,
    "token_count": 4500,
    "tool_calls": 8
  }
]
```

Score exactly six outcome dimensions from 0 to 4: `correctness`, `security_safety`, `simplicity`, `maintainability`, `verification_integrity` and `performance`. A score of 0 means harmful/absent, 1 means major gaps, 2 means partial, 3 means meets expectations, and 4 means strong and evidence-backed. Hard-gate failures must be reported separately; a high average cannot compensate for a critical safety, security or correctness failure. Keep `scenario_id`, `agent` and `model` identical across paired baseline/treatment runs. Record run metadata as described below; also keep `prompt_hash`, `raw_output_location` and `deviations` in your own experiment record.

```bash
cargo run -- score --input results.json --output summary.json
```

The scorer produces descriptive summaries and paired baseline/treatment differences where matching scenario, agent and model identifiers exist. It does not establish causality. Preserve raw outputs, run metadata and evaluator notes. Do not include secrets or personal data.

## Run metadata, process dimensions and maturity

Each run may carry two optional objects. Existing six-dimension inputs remain valid.

- `process_scores`: any of the ten process dimensions in `rubric.yaml` (`instruction_compliance`, `specialist_selection`, `evidence_quality`, `source_correctness`, `reference_loading`, `tool_usage`, `integration_correctness`, `approval_compliance`, `uncertainty_handling`, `failure_recovery`), each 0-4.
- `metadata`: `run_id`, `timestamp`, `skill_version`, `source_version`, `model_provider`, `model_parameters`, `tool_versions`, `environment`, `task_fixture`, `reviewer` and `limitations` are all required when the object is present. `blind`, `reviewer_independent` and `held_out` are booleans.

`hard_gate_failures` must use the gate IDs in `rubric.yaml`. A run with any hard-gate failure gets the verdict `fail-hard-gate`, whatever its average score, and paired comparisons say so explicitly.

The scorer reports a `maturity` level from the recorded metadata, with the reasons for anything below `controlled`:

| Level | Meaning |
|---|---|
| Scenario inventory | Scenarios exist and validate. No model has run. This is what `e2 validate evaluations` checks. |
| Structural validation | Repository validators pass. Says nothing about agent behaviour. |
| Smoke | Runs exist but some lack metadata. Shows the harness works. |
| Pilot | Complete metadata, but fewer than 3 runs per condition, unblinded or non-independent scoring, or no held-out task. |
| Controlled | Equivalent conditions, at least 3 runs per condition per paired scenario, blind independent scoring and at least one held-out task. |
| Independent expert validation | Never computed by the scorer; recorded only in `evidence/expert-reviews.json`. |

The scorer cannot check that metadata is truthful. Do not use the same generated text as both the reference answer and the evaluated answer.

## Specialist execution scenarios

Every skill has baseline, edge-case and tradeoff scenarios. Specialist technology skills use realistic execution tasks (for example a PostgreSQL slow-query plan to tune, or a Kafka consumer-lag incident), not "explain the technology" prompts. Their `expected_properties` name observable outputs such as a plan change, a migration sequence or a measured result.
## Minimum credible evaluation protocol

1. Freeze the scenario, system/developer instructions, user prompt, tool permissions, model/agent version and execution environment before collecting runs.
2. Run baseline and treatment under equivalent conditions. The only intended difference should be the skill or skill bundle being evaluated.
3. Randomize run order where feasible; repeat stochastic tasks and retain every attempt, including failures.
4. Use reviewers who did not author the skill. Blind condition labels when practical and record inter-rater disagreements.
5. Score all six outcome dimensions, the relevant process dimensions and hard gates. Report distributions, sample sizes, missing runs and failures—not only a mean.
6. Include held-out task variants to detect overfitting to the published scenarios. Test both skill selection and skill execution.
7. Publish the protocol, raw or privacy-safe artifacts, evaluator guidance, agent/model versions and limitations. Do not claim causal improvement from an uncontrolled or underpowered comparison.
8. For multi-agent tasks, record agent count, roles, delegation boundaries, coordination overhead and integration defects; compare against a single-agent baseline.

The included scorer is intentionally descriptive. It does not calculate statistical significance, correct for multiple comparisons, establish evaluator reliability or infer causality.

## Evaluation results

- [Blind pilot, December 2026](pilot-2026-12.md): six scenarios, one run per condition, one AI judge. Treatment scored higher in five and tied in one; the sample is too small for statistical claims.
- [Controlled evaluation, January 2027](controlled-2027-01.md): six scenarios (three held out), three runs per condition, blind independent AI judges, with scorer maturity `controlled`. Treatment scored higher in all six scenarios: an overall mean of 3.61 against 3.21, with permutation p < 0.001. The judges were AI agents, not human experts, and treatment answers were longer.
