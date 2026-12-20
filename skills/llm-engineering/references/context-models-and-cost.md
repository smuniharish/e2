# Context, models and cost

Freshness: verify context window sizes, prices, caching and batch discounts against current provider documentation; last reviewed 2026-12.

## 1. Context budgeting

Allocate the context window explicitly. Example for a model with a 128k-token window serving a support assistant:

| Component | Budget (tokens) | Policy when exceeded |
| --- | --- | --- |
| System and developer instructions | 2,000 | Fixed; review if growing |
| Tool definitions | 1,500 | Offer only tools relevant to the step |
| Conversation summary | 1,000 | Re-summarise |
| Recent turns (verbatim) | 6,000 | Drop oldest turns into the summary |
| Retrieved context | 12,000 | Fewer or compressed chunks |
| User message | 4,000 | Reject or ask to shorten above limit; chunk documents |
| Reserved output | 2,000 | Fixed maximum output tokens |
| Safety margin | 5 percent | Absorb tokenizer and template variance |

Using far less than the full window is deliberate: cost and latency grow with input length, and models can make poorer use of material in very long contexts. Test quality at the budget you choose.

## 2. Context management techniques

| Technique | How | Use when | Risk |
| --- | --- | --- | --- |
| Truncation (oldest first) | Drop oldest turns | Short-lived chats | Loses early constraints such as the user's goal |
| Pinning | Always keep the first user goal, key decisions and constraints | Task-oriented sessions | Pinned set grows; cap it |
| Rolling summarisation | Summarise turns older than N into a running summary | Long conversations | Summary drift and lost details; summaries can carry injected text forward |
| Retrieval over history | Embed past turns or notes; retrieve relevant ones | Very long or multi-session work | Retrieval misses; privacy of stored history |
| Tool result compaction | Keep only fields needed; replace large results with a reference id and summary | Agents with verbose tools | Model cannot re-read details unless a fetch tool exists |
| Map-reduce over documents | Process chunks separately, then combine | Documents larger than the budget | Cross-chunk reasoning lost |

Truncation policy must be explicit, implemented in code and logged when applied. Never let an API silently cut the start of the prompt, which removes instructions.

Summaries and stored memory are derived from untrusted content; keep them as data, and do not promote text from them into the instruction section.

## 3. Model selection

Score candidates against requirements, then confirm with the evaluation set:

| Criterion | Questions |
| --- | --- |
| Capability | Does it pass the task's evaluation set at the required level, including edge and adversarial slices? Does it support needed modalities, languages, tool calling and structured output? |
| Context | Does the window fit the budget with margin? Is quality maintained at the needed length? |
| Latency | Time to first token and total time at p95 for typical output length; streaming support |
| Throughput and limits | Rate limits, concurrency, regional availability, batch APIs |
| Cost | Input and output prices, caching discounts, cost per successful task including retries |
| Data policy | Retention, training use, residency, compliance commitments, ability to opt out |
| Deployment | Hosted API vs self-hosted open weights (`model-serving-inference`); licence terms for open weights |
| Stability | Snapshot pinning, deprecation schedule, change notices |

Patterns:
- **Cascade or routing**: a small, cheap model handles easy or classified-simple requests; escalate to a larger model on low confidence or failed validation. Evaluate the router's misroute rate.
- **Specialised step models**: different models per pipeline step (classification, extraction, drafting).
- **Fallback provider**: a second model behind the same interface for outages; keep it in the evaluation suite so a failover does not surprise users.

## 4. Token cost estimation

Procedure:
1. Collect 200 or more representative requests (or synthesise realistic ones).
2. Measure input tokens per component and output tokens with the target model's tokenizer and chat template; record p50, p95 and max.
3. Add tool round trips: each call adds the call, the result and re-sent context to the next model turn.
4. Add repair and retry rates measured in evaluation.
5. Compute per-request and monthly cost at expected and peak volume.

```text
per_request = sum over model calls of (input_tokens * input_price + output_tokens * output_price)
monthly     = per_request_mean * requests_per_month * (1 + retry_rate + repair_rate)
```

Worked example with illustrative prices (substitute current prices): input 3,000 tokens, output 400 tokens, input price 3 units per million tokens, output price 15 units per million tokens:
- per request = 3,000 x 3 / 1,000,000 + 400 x 15 / 1,000,000 = 0.009 + 0.006 = 0.015 units
- at 50,000 requests per day for 30 days with 5 percent retries: 0.015 x 1,500,000 x 1.05 = 23,625 units per month

Rules of thumb are only for early sizing: many English-centric tokenizers average around three to four characters per token for English prose, while code, non-Latin scripts and numbers often cost more tokens per character. Always measure with the real tokenizer.

Cost controls:
- Set maximum output tokens per call and a per-request total token budget.
- Cache stable prompt prefixes where the provider supports it; place static content first and variable content last to maximise prefix reuse.
- Cache full responses only for deterministic, non-personalised requests, keyed by model, prompt version and normalised input.
- Use batch or asynchronous APIs for offline workloads where offered.
- Alert on cost per tenant, per feature and per day; cap runaway agent loops.

## 5. Checklist
- [ ] Budget table defined and enforced in code; truncation logged.
- [ ] History policy chosen and tested on long conversations.
- [ ] Two or more models compared on the evaluation set with cost and latency.
- [ ] Data policy and residency of the chosen provider approved by the data owner.
- [ ] Token cost measured with the real tokenizer at p50 and p95; monthly estimate includes retries and tools.
- [ ] Cost alerts and per-request limits configured.
