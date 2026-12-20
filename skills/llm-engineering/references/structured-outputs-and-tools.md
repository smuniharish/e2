# Structured outputs and tools

Freshness: verify structured-output and tool-calling parameters against current provider and library documentation; last reviewed 2026-12.

## 1. Structured outputs

### 1.1 Enforcement options

| Mechanism | Guarantee | Notes |
| --- | --- | --- |
| Instructions plus examples only | None; format drifts | Acceptable only for prototypes |
| JSON mode (valid JSON, no schema) | Syntactically valid JSON | Fields and types still unchecked |
| Schema-constrained decoding (provider strict schema mode, grammar or regex guided decoding in self-hosted servers) | Output conforms to the supported schema subset | Supported keywords vary; check which JSON Schema features are honoured |
| Tool or function call with argument schema | Arguments follow the declared schema (strictness varies) | Natural fit when output triggers an action |
| Post-hoc validation plus repair | Detects any violation; repair may still fail | Always required, even with constrained decoding, for semantic checks |

Constrained decoding guarantees shape, not truth: a schema-valid invoice total can still be wrong. Semantic validation belongs in code.

### 1.2 Schema design rules
- Keep schemas flat and small; deep nesting and large unions increase errors.
- Use enums for closed sets, numeric ranges, string formats and maximum lengths.
- Make fields required and use explicit null or an "unknown" enum value rather than optional fields the model may omit inconsistently.
- Include a status field: for example `"status": {"enum": ["ok", "insufficient_information", "out_of_scope"]}`.
- Put free-text reasoning, if wanted, in a field before the answer fields, and never parse it.
- Describe each field (JSON Schema description) with units and conventions (currency code, ISO 8601 dates).

Example:

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": ["status", "category", "priority", "summary"],
  "properties": {
    "status":   {"type": "string", "enum": ["ok", "insufficient_information"]},
    "category": {"type": "string", "enum": ["billing", "technical", "account", "other"]},
    "priority": {"type": "integer", "minimum": 1, "maximum": 4},
    "summary":  {"type": "string", "maxLength": 300}
  }
}
```

### 1.3 Validation and repair loop
1. Parse JSON; on syntax error go to repair.
2. Validate against the schema (for example the Python jsonschema package or Pydantic models).
3. Apply semantic checks in code: cross-field consistency, totals equal sum of lines, referenced ids exist, values within business limits.
4. On failure, send one repair request containing the invalid output and the specific validation errors; ask for corrected JSON only.
5. Cap attempts (one or two). On final failure, return a typed error, route to a fallback (simpler model, rules, human queue) and log the case for the evaluation set.
6. Track the first-pass valid rate and the repair success rate; a rising repair rate is an early regression signal.

Never use `eval` or similar dynamic execution on model output, and never interpolate it into SQL, shell commands, HTML or URLs without the same encoding and parameterisation used for any untrusted input.

## 2. Tool and function calling

### 2.1 Tool contract design
- **Narrow purpose**: one tool per action ("get_order_status(order_id)"), not a general "run_query(sql)".
- **Typed, bounded parameters**: enums, patterns, ranges, maximum lengths; no free-form fields that are executed or interpreted.
- **Descriptions that disambiguate**: when to use and when not to use the tool, units, side effects. Overlapping tools cause wrong selection; merge or clearly separate them.
- **Few tools in context**: offer only the tools relevant to the current step or user role; large tool lists raise selection errors and token cost.
- **Read vs write separation**: distinct tools for reading and for changing state; writes carry an idempotency key.
- **Authorisation outside the model**: the tool implementation checks the end user's permissions with the user's identity, not the agent's service identity alone.
- **Human approval for impactful writes**: payments, deletions, external messages, permission changes (`agent-engineering`).

Example declaration (generic JSON Schema shape used by most tool-calling APIs):

```json
{
  "name": "issue_refund",
  "description": "Refund a captured payment for an order the current customer owns. Use only after the customer confirmed the refund amount. Not for partial refunds above the policy limit.",
  "parameters": {
    "type": "object",
    "additionalProperties": false,
    "required": ["order_id", "amount_cents", "reason_code", "idempotency_key"],
    "properties": {
      "order_id": {"type": "string", "pattern": "^ord_[A-Za-z0-9]{12}$"},
      "amount_cents": {"type": "integer", "minimum": 1, "maximum": 50000},
      "reason_code": {"type": "string", "enum": ["damaged", "not_received", "duplicate_charge"]},
      "idempotency_key": {"type": "string", "maxLength": 64}
    }
  }
}
```

### 2.2 Execution loop
1. Receive proposed call; validate arguments against the schema and business rules.
2. Check authorisation and approval requirements; if approval is needed, pause and ask the human with a clear summary of the effect.
3. Execute with timeouts, retries only for idempotent operations, and resource limits.
4. Return a structured result. Treat the result as untrusted data when it goes back into the model context.
5. Enforce a maximum number of tool calls per request and a total token and time budget.

### 2.3 Error returns
Return errors the model can act on, without leaking internals:

```json
{"ok": false, "error": {"code": "ORDER_NOT_FOUND", "message": "No order with that id belongs to this customer.", "retryable": false}}
```

- Use stable error codes and short, actionable messages; distinguish retryable from permanent errors.
- Do not include stack traces, SQL, internal hostnames or other customers' data.
- On validation errors, name the offending field and constraint so the model can correct the call.
- Count repeated identical failing calls and stop the loop after a small threshold.

## 3. Testing checklist
- [ ] Schema-valid rate and semantic-check pass rate measured on the evaluation set.
- [ ] Malformed, truncated and adversarial outputs exercised against the parser and repair loop.
- [ ] Each tool tested with invalid arguments, unauthorised users, timeouts and duplicate calls.
- [ ] Tool selection accuracy measured on items with similar-looking tools.
- [ ] Loop limits and budgets verified by tests that force repeated failures.
- [ ] No model output reaches an interpreter, query or renderer without encoding or parameterisation.
