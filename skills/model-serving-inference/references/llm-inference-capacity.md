# LLM inference capacity

Worksheets and strategies for sizing and tuning large language model inference. All numbers below are formulas or illustrative arithmetic, not benchmarks; measure on the actual hardware, runtime and model.

Freshness: verify serving-runtime features (continuous batching, paged KV cache, prefix caching, chunked prefill, speculative decoding support) against current documentation of the chosen runtime; last reviewed 2026-12.

## Metrics vocabulary
| Metric | Definition | Driven by |
|---|---|---|
| TTFT (time to first token) | Request arrival to first output token | Queueing, prompt length (prefill), scheduler policy |
| ITL / TPOT (inter-token latency, time per output token) | Average gap between output tokens after the first | Decode efficiency, batch size, memory bandwidth |
| End-to-end latency | TTFT + ITL x (output tokens - 1) | Both phases and output length |
| Output tokens per second (system) | Total generated tokens per second across all requests | Batch size, hardware, kernels |
| Goodput | Requests per second that meet all SLOs | The figure to optimise and to size on |

Define SLOs on TTFT and ITL percentiles separately; interactive chat cares about TTFT and smooth streaming, offline summarisation cares about total throughput.

## Memory worksheet
1. **Weights**: parameters x bytes per parameter. bf16 = 2 bytes, int8 = 1 byte, 4-bit = 0.5 byte plus scales and zero-points (often a few percent extra).
   - 8B parameters: bf16 about 16 GB; int8 about 8 GB; 4-bit about 4-5 GB.
2. **KV cache per token**: 2 (K and V) x layers x KV heads x head dim x bytes per element. Grouped-query or multi-query attention uses fewer KV heads than query heads and shrinks the cache proportionally.
3. **KV cache total**: per-token bytes x sum over active sequences of (prompt + generated tokens).
4. **Activations and workspace**: temporary buffers for the largest prefill chunk; runtimes typically reserve a fraction of memory; measure.
5. **Headroom**: keep a safety margin for fragmentation and spikes; paged allocation reduces but does not remove it.

Worked example (illustrative architecture: 32 layers, 8 KV heads, head dim 128, bf16 cache):
- Per token: 2 x 32 x 8 x 128 x 2 bytes = 131,072 bytes (128 KiB).
- One 8,192-token sequence: 1 GiB.
- With 80 GiB device memory, 16 GiB weights, and 10 GiB reserved for activations and headroom, about 54 GiB remains for KV: 54 x 8,192 = roughly 442K tokens, or about 54 sequences at 8K tokens, or about 216 at 2K tokens.
- Halving KV precision (where the runtime supports an 8-bit KV cache and accuracy holds) roughly doubles concurrent tokens.

## Code and worksheet
Loading a Transformers LLM in 4-bit for memory-bound serving (requires the bitsandbytes and accelerate packages on a supported backend, mainly NVIDIA CUDA GPUs; verify arguments and hardware support for the installed version):
```python
import torch
from transformers import AutoModelForCausalLM, BitsAndBytesConfig
qcfg = BitsAndBytesConfig(load_in_4bit=True, bnb_4bit_quant_type="nf4",
                          bnb_4bit_compute_dtype=torch.bfloat16)
model = AutoModelForCausalLM.from_pretrained(ckpt, quantization_config=qcfg, device_map="auto")
```

Assisted (speculative) generation with a small draft model sharing the tokenizer:
```python
out = model.generate(**inputs, assistant_model=draft_model, max_new_tokens=256)
```

KV-cache sizing:
```
kv_bytes_per_token = 2 * n_layers * n_kv_heads * head_dim * bytes_per_elem
example: 32 layers, 8 KV heads, head_dim 128, bf16 (2 bytes)
       = 2 * 32 * 8 * 128 * 2 = 131,072 bytes = 128 KiB per token
4,096-token context x 32 concurrent sequences = 131,072 tokens -> 16 GiB of KV cache
```

## Bandwidth and compute intuition
- **Decode** at small batch is memory-bandwidth-bound: each step reads all weights once (shared across the batch) plus each sequence's KV cache. An upper bound for single-sequence decode speed is roughly memory bandwidth / bytes read per step. Example: 2 TB/s and 16 GB of weights give at most about 125 steps per second at batch 1, before KV reads and overheads.
- Increasing batch amortises weight reads across sequences, so system tokens per second rise nearly linearly until compute or KV bandwidth saturates; per-sequence ITL rises slowly at first, then sharply.
- **Prefill** is compute-bound: FLOPs are about 2 x parameters x prompt tokens for the dense layers, plus attention terms that grow with the square of prompt length. Long prompts delay other requests' decode steps unless the runtime chunks prefill.
- Weight-only quantisation helps decode (fewer bytes per step) more than prefill; activation quantisation or faster kernels help prefill.

## Batching strategies
| Strategy | How | Good for | Risk |
|---|---|---|---|
| Static batching | Fixed batch runs until all sequences finish | Offline jobs with uniform lengths | Short sequences wait for long ones; idle slots |
| Dynamic batching | Collect requests for a short window, run together | Non-generative models, embeddings | Added queue delay |
| Continuous batching | Insert and remove sequences at every decode step | Interactive LLM serving | Needs scheduler and KV management; prefill interference |
| Chunked prefill | Split long prompts into chunks interleaved with decode | Mixed long-prompt and chat traffic | Slightly higher TTFT for the long request |
| Disaggregated prefill and decode | Separate pools for each phase | Very large deployments with strict TTFT and ITL SLOs | Operational complexity, KV transfer cost |

## Caching
- **Prefix (prompt) caching**: reuse KV for a shared prefix such as a system prompt or few-shot examples; cuts TTFT and compute when many requests share the prefix. Keep the shared part byte-identical and at the start of the prompt.
- **Exact response caching**: only for deterministic settings (temperature 0, fixed parameters) and non-personalised requests; key on model version, full prompt, and generation parameters.
- **Semantic caching**: returns a cached answer for a similar request; can serve wrong answers; require a high similarity threshold, scope by tenant, and evaluate false-hit rate before enabling.
- Invalidate all caches on model, tokenizer, prompt-template or parameter changes.

## Speculative decoding checklist
- Draft and target share the tokenizer (or the runtime handles mapping).
- Check batching support: the Transformers `generate` assisted path is documented for single (unbatched) inputs; serving runtimes implement speculative decoding inside their own batch schedulers.
- Measure acceptance rate on real traffic; speedup falls quickly as acceptance falls.
- Most effective at low to moderate batch where decode is bandwidth-bound and spare compute exists; at high batch the verification cost can erase gains.
- With sampling, use an implementation that preserves the target distribution; confirm by comparing output statistics on a validation set.

## Context-length controls
- Cap `max_new_tokens` per route; reject or truncate prompts above the context budget deterministically.
- Prefer retrieval, summarisation of history and prompt compression over raising the context limit.
- Track the prompt-length distribution in production; a shift towards longer prompts silently reduces capacity.

## Capacity sizing procedure
1. Collect distributions of prompt tokens, output tokens and arrival rate at peak.
2. Benchmark the chosen runtime and hardware with a load generator replaying that distribution, sweeping concurrency.
3. For each concurrency, record TTFT p95, ITL p95, throughput and memory.
4. Pick the highest concurrency meeting both SLOs; that gives goodput per replica.
5. Replicas = ceil(peak goodput needed / goodput per replica) + redundancy for failures and deployments.
6. Cost per 1M output tokens = replica cost per hour / (output tokens per second per replica x 3600) x 1,000,000, adjusted for expected utilisation; compute input-token cost similarly if prefill is significant.
7. Re-run when the model, quantisation, runtime version or traffic mix changes.

## Unit cost and autoscaling
Cost per 1k requests:
```
cost_per_1k = (instance_cost_per_hour / (sustained_rps_per_instance * 3600)) * 1000 / target_utilisation
example: 4.00 per hour, 50 rps sustained at SLO, 60% target utilisation
       = (4.00 / 180,000) * 1000 / 0.6 = 0.037 per 1k requests
```
Use the sustained throughput measured at the SLO, not peak benchmark throughput; for LLMs compute per 1M output and input tokens separately.

Autoscaling signal (conceptual): desired_replicas = ceil(current_in_flight / target_in_flight_per_replica), with target_in_flight_per_replica from Little's law at the SLO latency and a minimum replica floor covering model load time.

## Troubleshooting LLM latency
- TTFT high: long prompts, prefill competing with decode (consider chunked prefill or separate pools), no prefix caching for shared prompts, or queueing at the scheduler.
- ITL high: decode is memory-bandwidth bound; consider weight quantisation, speculative decoding, a smaller batch for a latency tier, or tensor parallelism.

## Production signals for LLM services
- Queue length and queue time; running and waiting sequences.
- KV cache utilisation and preemption or eviction counts.
- TTFT and ITL percentiles by route and prompt-length bucket.
- Tokens in and out per request; truncation and rejection counts.
- Speculative acceptance rate and prefix-cache hit rate where used.
- Error classes: out-of-memory, timeouts, client disconnects, rate limiting.
