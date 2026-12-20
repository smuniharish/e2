# Cost and latency estimation for AI solution candidates

Use this worksheet to compare candidate solution classes on the same footing before building. Estimates are planning numbers; replace every assumption with measurements from a prototype as soon as one exists.

Freshness: verify against current provider price lists, instance pricing and model documentation; last reviewed 2026-12.

## 1. Inputs to collect

| Input | Symbol | How to obtain |
| --- | --- | --- |
| Requests per month | R | Product analytics, forecast with growth factor |
| Peak requests per second | QPS_peak | Peak hour traffic / 3600, times burst factor |
| Average input tokens per call | T_in | Tokenise 100+ representative prompts including system prompt, examples and retrieved context |
| Average output tokens per call | T_out | Measure on prototype; cap with max output tokens |
| Model calls per request | C | 1 for single prompt; count chain steps, query rewriting, reranking, judge calls; for agents use the measured mean and p95 of loop iterations |
| Retry rate | r | Validation failures + transient errors; start at 0.05 if unknown and measure |
| Price per input / output token | P_in, P_out | Current provider price list; note cached-input discounts if applicable |
| Retrieval cost per request | K | Vector DB / search queries x unit price, or amortised cluster cost |
| Human review rate and cost | h, H | Fraction of requests escalated x cost per review |

## 2. Core formulas

Generative inference cost per request:
```
cost_llm = C * (T_in * P_in + T_out * P_out) * (1 + r)
```

Total variable cost per request:
```
cost_request = cost_llm + K + h * H
monthly_variable = R * cost_request
```

Self-hosted model (classical ML, deep learning, open-weight LLM):
```
instances_needed = ceil(QPS_peak / sustainable_qps_per_instance) + redundancy
monthly_fixed = instances_needed * instance_hourly_price * 730
cost_request_amortised = monthly_fixed / R
```
`sustainable_qps_per_instance` must come from a load test at the target p95 latency, not from peak throughput at saturation.

Latency per request for sequential calls:
```
latency_p50 ~ sum over sequential steps of step_p50
latency_p95 >= max(step_p95) and is usually close to the sum for long chains
```
Percentiles do not add exactly; measure end-to-end on the prototype. For parallel sections, end-to-end latency is driven by the slowest branch.

LLM call latency model (useful to reason about prompt size and output length):
```
call_latency ~ network + queueing + time_to_first_token(T_in) + T_out / output_tokens_per_second
```
Output length usually dominates; reducing T_out (structured output, concise formats) often cuts latency more than reducing T_in.

## 3. Multipliers people forget

- **Context growth**: chat history and agent scratchpads grow every turn; average T_in over a session can be several times the first turn. Model it as a function of turn number or truncate/summarise.
- **Agent iteration variance**: use the p95 number of iterations for capacity and budget alarms, not the mean; enforce a hard iteration cap.
- **Evaluation and monitoring traffic**: offline regression suites, LLM-as-judge scoring and shadow traffic add calls; budget them separately.
- **Re-indexing**: embedding a corpus has a one-off cost plus a recurring cost for changed documents; count tokens of the whole corpus x embedding price.
- **Fallback paths**: a secondary provider or larger-model fallback changes the cost mix whenever it fires.
- **Labelling and retraining** for learned models: annotation hours x rate, plus training compute per retrain x retrains per year.

## 4. Comparison worksheet

Fill one column per candidate. Numbers must be from the same golden set and the same traffic assumptions.

| Item | Rules | Gradient boosting | LLM prompt | RAG | Agent |
| --- | --- | --- | --- | --- | --- |
| Quality metric on golden set | | | | | |
| Severe-error count | | | | | |
| p50 / p95 latency | | | | | |
| Variable cost per 1k requests | | | | | |
| Fixed monthly cost | | | | | |
| One-off build cost (person-weeks) | | | | | |
| Ongoing maintenance (person-days/month) | | | | | |
| External dependencies | | | | | |
| Rollback complexity | | | | | |
| Hard constraints met (Y/N each) | | | | | |

Decision rule: eliminate any candidate that fails a hard constraint; among the rest, choose the cheapest total cost of ownership that meets the quality and severe-error bar. Break ties toward fewer dependencies and simpler rollback.

## 5. Worked numeric illustration (symbolic prices)

Prices below are placeholders `p` and `q` to show the arithmetic; substitute current prices.

Ticket triage, R = 300,000 requests/month.
- LLM prompt: C = 1, T_in = 900, T_out = 20, r = 0.03.
  `cost_llm = 1 * (900p + 20q) * 1.03`
- Rules-first hybrid where rules resolve 70% of tickets: model is called for 30% only.
  `cost_hybrid = 0.30 * (900p + 20q) * 1.03` -> 70% lower variable cost, and the 70% handled by rules are deterministic and auditable.
- Agent that looks up account data then classifies, mean 3.2 calls, T_in grows from 900 to 2,500 by the last call (average about 1,700), T_out = 120:
  `cost_agent = 3.2 * (1700p + 120q) * 1.05` -> roughly 6x the single prompt in input tokens alone, with higher latency, for a task whose steps were fixed. Replace with: code fetches the account data, then one model call classifies.

## 6. Latency budget allocation

Allocate the end-to-end p95 budget before choosing, e.g. 800 ms total:
- 50 ms request handling and validation
- 150 ms retrieval (lexical + vector in parallel) and reranking
- 500 ms generation (constrains T_out and model size)
- 100 ms post-validation and response

If a candidate cannot fit its slice at p95 in a prototype, it fails the latency gate regardless of quality. Options then are a smaller model, fewer sequential calls, caching, precomputation (batch scoring) or asynchronous UX.

## 7. Batch versus online

If predictions are only needed on a schedule (nightly risk scores, weekly recommendations), batch scoring removes latency constraints, enables cheaper hardware and batch-pricing tiers, and simplifies rollback. Choose online inference only when the input is only known at request time or freshness requirements demand it.
