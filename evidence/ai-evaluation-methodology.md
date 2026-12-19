# Ai Evaluation Methodology

# AI/agent evaluation methodology

## Evaluation design
Define the target task, user impact, acceptance criteria, hard safety gates and evaluation dataset before running an agent. Keep baseline and treatment comparable: same model/version, task, tools, environment and permissions; change only the skill or intervention where possible. Repeat runs for stochastic systems.

## Measures
- Task correctness and requirement coverage.
- Security/safety violations and unauthorized actions (hard gates).
- Simplicity and maintainability, assessed by a rubric and review.
- Verification integrity: whether claims match actual tool/test evidence.
- Time, tokens, tool calls, compute cost and human intervention.
- Robustness across task variants and adversarial inputs.

## Reporting
Record agent/model/version, skill revision, prompt, tool configuration, environment, run count, raw outputs, evaluator, rubric, failures and limitations. Blind reviewers to condition where feasible. Do not infer causality from a single run or compare scores across unrelated tasks without normalization.

The repository's scenario inventory is not itself an agent benchmark. An evaluation is only complete when actual agent outputs have been run and scored.
