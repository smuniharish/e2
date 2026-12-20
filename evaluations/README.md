# Skill evaluation harness

This directory contains scenario definitions and a scoring utility. A scenario is a test prompt and rubric, not evidence that an agent has passed it.

## Inventory

```bash
cargo run -- validate evaluations
```

The inventory validator checks JSONL structure, unique IDs, skill coverage and the three scenario categories (baseline, edge-case and tradeoff). It does not invoke a model.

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

Score exactly six dimensions from 0 to 4: `correctness`, `security_safety`, `simplicity`, `maintainability`, `verification_integrity` and `performance`. A score of 0 means harmful/absent, 1 means major gaps, 2 means partial, 3 means meets expectations, and 4 means strong and evidence-backed. Hard-gate failures must be reported separately; a high average cannot compensate for a critical safety, security or correctness failure. Keep `scenario_id`, `agent` and `model` identical across paired baseline/treatment runs. Include `run_id`, `timestamp`, `reviewer_id` (or an anonymized stable reviewer label), `environment`, `prompt_hash`, `tool_configuration`, `raw_output_location` and `deviations` in your own experiment record even though the minimal scorer does not require these fields.

```bash
cargo run -- score --input results.json --output summary.json
```

The scorer produces descriptive summaries and paired baseline/treatment differences where matching scenario, agent and model identifiers exist. It does not establish causality. Preserve raw outputs, run metadata and evaluator notes. Do not include secrets or personal data.

## Minimum credible evaluation protocol

1. Freeze the scenario, system/developer instructions, user prompt, tool permissions, model/agent version and execution environment before collecting runs.
2. Run baseline and treatment under equivalent conditions. The only intended difference should be the skill or skill bundle being evaluated.
3. Randomize run order where feasible; repeat stochastic tasks and retain every attempt, including failures.
4. Use reviewers who did not author the skill. Blind condition labels when practical and record inter-rater disagreements.
5. Score all six dimensions and hard gates. Report distributions, sample sizes, missing runs and failures—not only a mean.
6. Include held-out task variants to detect overfitting to the published scenarios. Test both skill selection and skill execution.
7. Publish the protocol, raw or privacy-safe artifacts, evaluator guidance, agent/model versions and limitations. Do not claim causal improvement from an uncontrolled or underpowered comparison.
8. For multi-agent tasks, record agent count, roles, delegation boundaries, coordination overhead and integration defects; compare against a single-agent baseline.

The included scorer is intentionally descriptive. It does not calculate statistical significance, correct for multiple comparisons, establish evaluator reliability or infer causality.

## Pilot results

- [Blind pilot, December 2026](pilot-2026-12.md): six scenarios, one run per condition, one AI judge. Treatment scored higher in five and tied in one; the sample is too small for statistical claims.
