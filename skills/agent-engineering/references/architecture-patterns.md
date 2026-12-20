# Architecture patterns

Choose the simplest pattern that meets the task's success criteria, measure it, and add autonomy only when the simpler pattern demonstrably fails. Patterns compose: a router can send one class of request to a fixed chain and another to an agent loop.

## 1. Workflow vs agent

| Property | Workflow (code-directed) | Agent (model-directed) |
| --- | --- | --- |
| Control flow | Fixed in code | Chosen by the model each step |
| Predictability and testability | High; each step unit-testable | Lower; needs scenario evaluation |
| Cost and latency | Bounded and estimable | Variable; needs budgets |
| Handles novel, open-ended tasks | Poorly | Well, within tool limits |
| Failure analysis | Step-level | Requires full traces |

Decision questions:
1. Can the steps be written down in advance for most inputs? If yes, use a workflow.
2. Are the remaining cases rare enough to route to a human? If yes, workflow plus escalation.
3. Does the task require exploring an environment (codebase, web, data) where the next step depends on what was found? Then an agent loop may be justified.
4. What is the worst action the loop could take? If it is irreversible, add approval gates or keep it a workflow.

## 2. Pattern catalogue

### Prompt chaining
Sequence of model calls where each consumes the previous output, with programmatic checks between steps (for example: outline, check outline covers required sections, draft, check length and citations).
- Use when: a task decomposes cleanly into fixed stages.
- Benefits: each call is simpler and more accurate; gates catch errors early.
- Failure modes: errors propagate if gates are weak; latency adds up.

### Routing
A classifier (model or conventional) assigns the input to one of several specialised handlers, models or prompts.
- Use when: inputs fall into distinct categories with different best handling (refund requests vs technical questions; easy vs hard queries to small vs large models).
- Benefits: specialised prompts, lower cost for easy cases.
- Failure modes: misrouting; measure routing accuracy and provide a fallback route for low-confidence classifications.

### Parallelisation
Run independent model calls concurrently, either splitting work into independent sections or running the same task several times and aggregating (voting, union of findings).
- Use when: subtasks are independent, or diversity improves recall (several reviewers looking for different issue classes).
- Failure modes: aggregation logic is the hard part; correlated errors make votes less informative than they look.

### Orchestrator-workers
An orchestrator model breaks a task into subtasks at runtime, dispatches workers with bounded contracts, and synthesises results.
- Use when: the subtasks are not knowable in advance (changes across an unknown set of files, research across sources).
- Controls: cap the number of workers and depth; give each worker a scoped objective, tools and output schema; the orchestrator validates worker output before synthesis; see `multi-agent-coordination`.
- Failure modes: over-decomposition, duplicated work, inconsistent assumptions across workers, synthesis that hides worker failures.

### Evaluator-optimizer
One call produces a candidate, another evaluates it against explicit criteria and returns feedback, and the loop repeats until criteria pass or an iteration cap is hit.
- Use when: there are clear, checkable criteria and feedback measurably improves output (translation nuance, code that must pass tests, constrained writing).
- Controls: prefer programmatic evaluators (tests, validators) over model judges; cap iterations (2 to 4); stop when the score stops improving.
- Failure modes: evaluator and generator share blind spots; oscillation; cost growth.

### Autonomous agent loop
The model plans and acts in a loop with tools and environment feedback until done or a stop condition fires.
- Use when: open-ended tasks in a sandboxed or reversible environment, with verifiable outcomes (tests pass, file produced).
- Controls: sandbox, tool tiers, approval gates, budgets, checkpoints, trace logging, verification of final state before reporting success.
- Failure modes: loops, drift from the goal, overconfident completion claims, injected instructions from the environment.

## 3. Selection matrix

| Requirement | Chain | Router | Parallel | Orchestrator-workers | Evaluator-optimizer | Agent loop |
| --- | --- | --- | --- | --- | --- | --- |
| Predictable cost | High | High | High | Medium | Medium | Low |
| Handles unknown subtasks | No | No | No | Yes | No | Yes |
| Easy to test | High | High | High | Medium | Medium | Low |
| Needs strong guardrails | Low | Low | Low | Medium | Low | High |

## 4. Design record template

```text
Task and success criteria:
Pattern chosen and why simpler patterns were rejected (with evaluation evidence):
Steps or loop description:
Tools per step with tiers:
Gates and validators between steps:
Budgets and stopping conditions:
Human approval points:
Failure handling and escalation:
Evaluation set and current results:
```

## 5. Anti-patterns
- Using an agent framework for a two-step chain; framework abstractions hide prompts and make debugging harder. Start with direct API calls and add a framework only when it removes real complexity.
- Letting the model decide whether to apply a mandatory step (validation, approval, logging); mandatory steps belong in code.
- Unlimited self-reflection loops presented as quality improvement without measurement.
- Giving every worker every tool.
