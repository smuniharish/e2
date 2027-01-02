# Agent observability and feedback

Contents: what to instrument and why; span model for agent runs; OpenTelemetry GenAI semantic conventions and their status; content capture and privacy; feedback capture; turning traces and feedback into evaluation data; sampling and cost; failure modes and recovery; verification; version notes; limitations.

Load this reference when instrumenting an agent or LLM application, debugging a run you cannot reproduce, or building a loop from production feedback to evaluation. General telemetry design (signals, cardinality, context propagation) is in `observability-engineering`; evaluation design is in `llm-evaluation`.

## 1. Decision guidance

| Need | Instrument | Notes |
| --- | --- | --- |
| Explain one bad answer | Full trace of the run: agent, model calls, tool calls, retrieval | Requires the trace id to be retrievable from the user-facing response |
| Track cost and latency | Token usage and duration per model call and per tool | Metrics, not content; safe to enable everywhere |
| Detect regressions after a change | Online evaluation results attached to traces, plus periodic offline evals | Version prompts, models and tools so traces can be grouped by release |
| Learn what users value | Explicit and implicit feedback linked to the response | Feedback is biased; combine with sampled human review |
| Audit actions with external effect | Tool spans with tool name, call id, outcome and approval record | Keep arguments out of telemetry unless approved and redacted |

Default stance: metrics and structural spans everywhere; message content off by default and enabled only for scoped debugging or approved, redacted datasets.

## 2. Span model for an agent run

```
invoke_agent {agent}                        root for one agent turn or task
  chat {model}                              each model call (inference)
  execute_tool {tool}                       each tool call, child of the agent span
    (MCP client span when the tool is remote)
  retrieval                                 each retrieval step
  invoke_agent {sub-agent} or A2A client     delegation, with the remote task id
```

- Attach run-level identifiers to every span: agent name and version, conversation or session id, prompt template version, model id, tool registry version.
- Record per model call: requested and actual model, token usage (input, output, cached), finish reason, latency to first token where streaming.
- Record per tool call: tool name, call id, type, duration, outcome and error type; record whether an approval gate fired and its decision.
- Propagate trace context across process and network boundaries (W3C Trace Context) so MCP and A2A calls join the same trace.
- Name spans with low-cardinality values (operation and tool name), never with user input.

## 3. OpenTelemetry GenAI semantic conventions

- The GenAI conventions now live in a dedicated repository and had their first standalone release, v0.1.0, on 2026-11-21. Every convention there is at **Development** status: names and attributes can change in breaking ways between releases.
- They define spans and attributes for inference, embeddings, retrieval, agent invocation, tool execution, planning, memory and evaluation, plus MCP and A2A spans.
- `execute_tool` spans (span name `execute_tool {gen_ai.tool.name}`, kind INTERNAL) require `gen_ai.operation.name` and `gen_ai.tool.name`; tool call arguments and results are opt-in attributes, with reference attributes for content stored externally.
- Evaluation results are recorded as a `gen_ai.evaluation.result` event with a required evaluation name, score value or label and explanation, parented to the evaluated span or linked by response id.
- v0.1.0 made breaking changes relative to the conventions previously published in the main semantic-conventions repository (for example the `gen_ai.client.token.usage` histogram was replaced by `gen_ai.client.inference.operation.input_tokens` and `gen_ai.client.inference.operation.output_tokens`, and cache attribute names changed).

Practical consequences of Development status:

- Pin the schema URL or convention version your instrumentation emits and record it in telemetry metadata.
- Isolate attribute names behind one adapter or use a maintained instrumentation library so upgrades touch one place.
- Expect dashboards and queries to break on upgrade; version them with the instrumentation and test them in staging.
- Do not promise external consumers a stable schema based on these conventions.

## 4. Content capture and privacy

- The conventions advise against capturing prompts, responses, system instructions and tool arguments by default and recommend opt-in. Follow that default.
- When content is needed, prefer uploading it to access-controlled storage and recording a reference on the span, so telemetry backends with broad access never hold raw content.
- Redact secrets and personal data before export, not in the backend; test redaction with seeded canaries.
- Set retention by data class; content stores usually need shorter retention and stricter access than metrics.
- Record the lawful basis and purpose for keeping conversation content and feedback; data-subject deletion must reach traces, content stores and any evaluation datasets derived from them (`privacy-engineering`).
- Treat captured content as untrusted when it is later shown to a model (for example an LLM judge reviewing traces); it can contain injection.

## 5. Feedback capture

| Type | Examples | Strength | Bias |
| --- | --- | --- | --- |
| Explicit | Thumbs, rating, correction, flag | Direct signal | Low and skewed response rate; angry or delighted users over-represented |
| Implicit | Copy, accept edit, retry, abandon, escalation to human | High volume | Ambiguous; a retry may mean bad output or a changed mind |
| Expert review | Sampled human grading against a rubric | Calibrated | Costly; sample size limits |
| Automated | Online evaluator scores, guardrail triggers | Continuous | Evaluator error; must be validated against human labels |

- Link every feedback record to the response id and trace id, plus prompt, model and tool versions, so it can be joined to the exact run.
- Store feedback as events with timestamps and the user's consent state; allow withdrawal.
- Never treat feedback as ground truth on its own; route disagreements and high-impact categories to expert review.

## 6. From traces and feedback to evaluation data

1. Sample traces by stratum: negative feedback, guardrail triggers, tool errors, long or costly runs, and a random baseline.
2. Review and label with the rubric used offline (`llm-evaluation`); record labeller and rubric version.
3. Minimise and redact before adding to datasets; keep provenance back to the trace for audit, not raw content.
4. Add confirmed failures to the regression slice; keep a held-out set that never feeds prompt or model tuning.
5. Re-run offline evaluations on each release; compare online metrics before and after with a controlled rollout.

## 7. Sampling and cost

- Keep metrics unsampled; sample traces.
- Use tail-based or rule-based sampling to keep all errors, flagged feedback, approval events and slow runs, plus a small random fraction.
- Content capture, when enabled, should be sampled more aggressively than structural spans.
- Budget for span volume from multi-step agents: one user request can emit dozens of spans.

## 8. Failure modes and recovery

| Failure | Symptom | Recovery |
| --- | --- | --- |
| Broken trace across tool or agent boundary | Orphan spans, no end-to-end view | Propagate trace context in MCP and A2A calls; test with a cross-service trace |
| Personal data in telemetry | Content found in a broadly accessible backend | Disable capture, purge per retention process, fix redaction, record the incident |
| Dashboards break after instrumentation upgrade | Missing series or attributes | Pin convention version; migrate queries together with instrumentation |
| High-cardinality span names | Backend cost spike, unusable aggregation | Use operation and tool names; move ids to attributes |
| Feedback cannot be joined to runs | Ratings without context | Return response and trace ids to the client and include them in feedback events |
| Online evaluator drifts | Scores diverge from human review | Recalibrate on fresh human labels; version the evaluator |

## 9. Verification

- A test run produces one connected trace containing agent, model, tool and retrieval spans with the expected attributes and convention version.
- With content capture disabled, no prompt, response or argument text appears in exported telemetry; with it enabled, seeded secrets and personal data are redacted.
- A feedback event submitted from the client joins to its trace by id.
- Sampling rules retain all error and flagged traces in a synthetic load test.
- Deletion of a test user's data removes it from traces, content storage and derived datasets.

## 10. Version notes

Verified 2026-12-27:

- GenAI semantic conventions repository and v0.1.0 release (2026-11-21, Development status, depends on semantic conventions v1.45.0): https://github.com/open-telemetry/semantic-conventions-genai. The former page at https://opentelemetry.io/docs/specs/semconv/gen-ai/ points to it (registry id `otel-semconv` covers the main conventions).
- Status definitions: https://opentelemetry.io/docs/specs/otel/document-status/.
- W3C Trace Context for propagation: registry id `w3c-trace-context`.

## 11. Limitations

- Convention names quoted here reflect v0.1.0 at Development status and are expected to change; check the release notes before implementing.
- Vendor tracing products add their own attribute names and feedback APIs; map them to these concepts rather than assuming compatibility.
- Observability shows what happened, not whether it was correct; correctness still needs evaluation.
