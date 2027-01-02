# Decision patterns and review prompts

Reusable patterns for recording an AI solution-selection decision and for inviting the requester to scrutinise it. Freshness: provider prices and model capabilities change often; the patterns here are technology-neutral. Last reviewed 2027-01.

## Criteria matrix
Typical characteristics by solution class; hard constraints remain pass/fail gates rather than weights.

| Criterion | Rules / algorithms | Statistics / classical ML | Deep learning | LLM / RAG | Agents |
| --- | --- | --- | --- | --- | --- |
| Determinism and audit | Strong | Good with interpretable models | Weak | Weak; needs validation layer | Weakest |
| Labelled data needed | None | Hundreds to millions of rows | Thousands+, or pretrained | Few or none | Few or none |
| Error tolerance fit | Zero-tolerance tasks | Measurable, cost-weighted | Measurable | Tolerant with review | Tolerant with checkpoints |
| Typical latency | Microseconds to ms | Milliseconds | Milliseconds to seconds | Hundreds of ms to seconds | Seconds to minutes |
| Unit cost | Negligible | Negligible | Low to moderate | Scales with tokens | Scales with steps x tokens |
| Change handling | Explicit edits | Retrain on drift | Retrain on drift | Prompt or index update | Prompt, tool and policy update |
| Best input form | Well-formed structured | Tabular | Perceptual, raw signals | Unstructured language | Open-ended goals |

## 1. Hybrid rules-first router
```python
import re

ALLOWED_LABELS = {"billing_refund", "billing_other", "technical", "account", "other"}
INVOICE_ID = re.compile(r"\bINV-\d{6}\b")

def classify_ticket(text: str, llm_classify) -> dict:
    # Deterministic path handles the high-volume, well-specified cases.
    if not text.strip():
        return {"label": "other", "source": "rule"}
    if INVOICE_ID.search(text) and "refund" in text.lower():
        return {"label": "billing_refund", "source": "rule"}
    # Ambiguous residue goes to a model; output is validated before use.
    result = llm_classify(text)
    if result.get("label") not in ALLOWED_LABELS:
        return {"label": "needs_human_review", "source": "fallback"}
    return {**result, "source": "model"}
```
Log `source` for every decision. The share routed by rules bounds model cost; the share reaching `needs_human_review` sizes the review queue.

## 2. Back-of-envelope monthly cost
```
monthly_cost = requests_per_month
  * calls_per_request                # >1 for chains, query rewriting, agents
  * (avg_input_tokens  * price_per_input_token
   + avg_output_tokens * price_per_output_token)
  * (1 + retry_rate)
```
Take prices from the provider's current price list at decision time; do not rely on remembered prices. Multipliers people forget are listed in [Cost and latency estimation](cost-latency-estimation.md).

## 3. Decision record skeleton
```
Decision: <solution class> for <task>
Hard constraints: ...
Candidates evaluated: A (baseline), B, C
Golden set: N cases (typical/edge/adversarial split), labelled by ...
Results per candidate: quality, severe-error rate, p95 latency, cost per 1k requests
Chosen: ... because ...
Rejected: ... because ...
Assumptions and unknowns: ... (each with how it would be checked)
Guardrails: validation, abstention, human review triggers
Revisit when: volume > X, quality < Y, cost > Z, provider/model change
```

## 4. Calibrated post-answer review prompt
A recommendation is only as good as the assumptions behind it, and the requester usually knows context the selector does not (hidden constraints, data quality, how often rules change, who will maintain the result). A short, specific prompt after the recommendation invites them to check those points without burying the answer.

**Should:** After a selection recommendation, add a brief review prompt that names the two or three concrete assumptions or unknowns most likely to change the choice, states the direction each would push the decision, and suggests how to check it.

Writing the prompt:
1. Pick items from the decision record that are both uncertain and decision-relevant: an estimated label count, an assumed error tolerance, an unverified latency budget, a guessed change rate, a data-residency assumption, or an untested golden-set coverage.
2. Make each item falsifiable and specific to this task: "I assumed fewer than 5% of tickets lack an invoice ID; if it is nearer 30%, the rules path covers too little and the model path dominates cost" rather than "please check the assumptions".
3. Give a quick check for each (count a sample, ask the owner, run the baseline on last week's data).
4. Keep it to a few lines, placed after the recommendation, and do not hedge the recommendation itself into vagueness.

When to omit the prompt (to avoid noise):
- The answer is a factual lookup, a routine follow-up in an agreed plan, or a restatement of a decision the requester has already reviewed.
- Every material assumption was supplied by the requester or verified during the work; say so briefly instead.
- The same assumptions were listed in the immediately preceding answer and nothing has changed.
- The requester has asked for the answer only, or the output is machine-consumed and has no human reader.

Do not use a fixed, generic caveat on every answer; repeated boilerplate trains readers to ignore it. Where a residual risk is high-impact (safety, legal status, money movement), escalate it in the main answer rather than relegating it to the review prompt.

Example, appended to a recommendation for a rules-first ticket router:
```
Before you act on this, three things would change the recommendation:
- Invoice IDs: I assumed most refund tickets include one. If fewer than half do, the rules path
  shrinks and model cost roughly doubles; check 100 recent refund tickets.
- Review capacity: I assumed about 20 fallback tickets a day can be reviewed by hand. If the team
  cannot absorb that, lower the model's abstention threshold only after measuring its error rate.
- Queue stability: I assumed the five labels are stable for a year. If queues are reorganised
  often, keep the label list in configuration and re-run the golden set after each change.
```
