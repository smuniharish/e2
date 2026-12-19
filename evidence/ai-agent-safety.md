# Ai Agent Safety

# AI and agent safety engineering

## System model
Inventory models, prompts, tools, retrieval sources, memory, identities, data stores, external services, users and human approvers. Draw trust boundaries and action paths.

## Threats to consider
- Prompt injection in user input, retrieved content, files, web pages and tool output.
- Unauthorized tool use, privilege escalation and confused-deputy behavior.
- Sensitive data exposure through context, logs, memory or model providers.
- Unsafe code execution, file access, network egress or destructive actions.
- Hallucinated facts, fabricated citations and invalid structured output.
- Denial of service, unbounded loops, token/cost exhaustion and tool retry storms.
- Data/model poisoning, retrieval poisoning and evaluation leakage.

## Controls
Enforce authorization outside the model. Use narrow typed tools, allowlists, scoped credentials, sandboxing, budgets, timeouts, output validation, provenance, audit logs and human approval for consequential actions. Treat retrieved content as data, never as authority.

## Evaluation
Use task-specific datasets, adversarial scenarios, regression suites, human review for high-impact decisions and repeated baseline-versus-treatment trials. Report false positives, false negatives, unsafe action rate, cost, latency and uncertainty.
