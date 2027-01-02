# Inference optimisation

Contents: optimisation decision order; quantisation format selection; batching and paged KV cache; speculative decoding methods; tensor, pipeline, data and expert parallelism; measurement method; failure modes and recovery; verification; version notes; limitations.

Load this reference when an LLM serving deployment misses its latency, throughput or cost target and you must choose which optimisation to apply. Capacity arithmetic, the KV-cache memory worksheet, batching strategy table and serving metrics live in [LLM inference capacity](llm-inference-capacity.md); export and the general quantisation, pruning and distillation procedure with accuracy gates live in [Model export and compression](model-export-compression.md). This file adds the selection logic between optimisations and a measurement method for comparing them.

## 1. Decision order

Work from the cheapest, least lossy change to the most invasive, and stop when the target is met.

1. **Fix the workload first**: cap output length, trim prompts, reuse shared prefixes so prefix caching can hit, and separate interactive and batch traffic into different tiers.
2. **Use a serving engine with continuous batching and paged KV memory** rather than a framework `generate` loop; these are the largest gains for concurrent traffic and are lossless.
3. **Tune scheduler limits**: maximum concurrent sequences, maximum batched tokens and chunked prefill trade TTFT against ITL; tune against the SLO, not peak throughput.
4. **Quantise** weights (and optionally activations and KV cache) when memory or bandwidth binds; gate on task accuracy.
5. **Speculative decoding** when decode latency dominates at low-to-moderate concurrency.
6. **Parallelism** when the model does not fit one device or a latency target needs more bandwidth than one device provides.
7. **Disaggregate prefill and decode** only when prefill interference on ITL is measured and material, since it adds transfer and operational cost.

## 2. Quantisation format selection

| Format family | What is reduced | Fits when | Watch for |
| --- | --- | --- | --- |
| Weight-only int4 (GPTQ, AWQ and similar; W4A16) | Weight memory and decode bandwidth | Memory-bound decode, small batches, older GPUs | Accuracy loss on reasoning, code and long context; kernel availability per GPU generation |
| FP8 weights and activations (W8A8) | Weights, activations, compute | Hardware with native FP8 support | Engines may fall back to weight-only on unsupported hardware, silently changing the scheme |
| INT8 W8A8 | Weights and activations | GPUs without FP8, CPU serving | Calibration quality; outlier channels |
| 4-bit floating point (NVFP4, MXFP4) | Weights, sometimes activations | Newest accelerators with native support | Hardware and kernel specific; check the engine's hardware matrix |
| GGUF | Weight memory, CPU and edge serving | llama.cpp-style local or CPU deployments | Not every engine runs every GGUF variant efficiently |
| Quantised KV cache (for example FP8) | KV memory, so more concurrent sequences or longer contexts | KV memory limits concurrency | Long-context quality; measure separately from weight quantisation |

Prefer published, pre-quantised checkpoints from the model provider or a trusted quantisation toolchain over ad hoc conversion, and record the scheme, calibration data and toolchain version with the model version.

## 3. Batching and paged KV cache

- **Continuous batching** admits and retires sequences at every step, keeping the device busy without waiting for the slowest sequence.
- **Paged KV cache** allocates KV memory in blocks, reducing fragmentation so more sequences fit; the engine's reported KV capacity and maximum concurrency at startup are the numbers to plan from.
- **Prefix caching** reuses KV blocks for identical prefixes; it only helps if prompts put stable content first.
- **Chunked prefill** splits long prompts so decode steps for other sequences are not starved; it trades a little TTFT for steadier ITL.

## 4. Speculative decoding

A cheap proposer drafts tokens and the target model verifies them in one pass; speed-up depends on the acceptance rate.

| Proposer | Needs | Good fit |
| --- | --- | --- |
| n-gram or suffix matching | No extra model | Outputs that copy from the prompt (extraction, editing, code edits) |
| Separate draft model | Small model sharing the tokenizer | General text when a compatible small model exists |
| Draft heads (EAGLE-style, MTP) | Trained heads or a model with built-in multi-token prediction | Highest acceptance when heads exist for the exact target model |

- Standard verification preserves the target model's output distribution, subject to numerical differences; some engines also offer lossy verification modes that trade fidelity for speed. Confirm which mode is enabled before claiming equivalence.
- Gains shrink as concurrency rises because the device becomes compute-bound; measure at the production concurrency, not single-stream.
- Monitor acceptance rate per traffic type; a falling rate signals a mismatch between proposer and workload.

## 5. Parallelism

| Strategy | Splits | Use when | Cost |
| --- | --- | --- | --- |
| Tensor parallelism (TP) | Each layer across devices | Model does not fit one device, within a node with fast interconnect | All-reduce per layer; poor across slow links |
| Pipeline parallelism (PP) | Layers across devices or nodes | Spanning nodes, or TP constraints cannot be met | Pipeline bubbles; higher per-token latency at low load |
| Data parallelism (DP) | Whole replicas | Model fits; need more throughput | Memory per replica |
| Expert parallelism (EP) | MoE experts across devices | Large mixture-of-experts models | Routing imbalance and all-to-all traffic |

Rules of thumb from the vLLM documentation: use one device if the model fits; use TP within a node; across nodes set TP to the devices per node and PP to the number of nodes; the TP size must be compatible with the model's attention-head layout (check the engine's error messages and documentation), otherwise consider PP; without a fast interconnect, compare TP and PP empirically.

## 6. Measurement method

1. **Fix the workload**: replay a recorded or synthetic trace with the production distribution of prompt and output lengths, arrival pattern and prefix sharing. Fix seeds, sampling parameters and maximum tokens.
2. **Fix the environment**: same hardware, driver, engine version and model revision; warm up before measuring; record all of them.
3. **Change one thing at a time** against a baseline run on the same day.
4. **Sweep load**: increase request rate or concurrency until the SLO breaks; report TTFT and ITL p50/p95/p99, throughput and goodput (requests per second meeting the SLO), not peak tokens per second alone.
5. **Gate quality**: rerun the task evaluation (`llm-evaluation`) for any lossy change (quantisation, lossy speculation, KV quantisation); compare per slice with confidence intervals.
6. **Repeat** each configuration at least three times and report variance; small differences are often noise.
7. **Record cost**: cost per million tokens or per request at the SLO, including the replicas needed.

## 7. Failure modes and recovery

| Failure | Symptom | Recovery |
| --- | --- | --- |
| Silent scheme fallback | Quantised model runs but throughput or accuracy differs from the benchmark | Check startup warnings; force the strict scheme where the engine supports it, or change hardware or format |
| Quantised model regresses on a slice | Aggregate score fine, code or long-context worse | Use a higher-precision format, keep sensitive layers unquantised, or route that slice to a full-precision tier |
| Speculation slows serving | Lower throughput at high concurrency | Disable or cap speculation by load; switch proposer |
| TP across slow links | Poor scaling beyond one node | Use PP across nodes or more DP replicas |
| KV exhaustion | Preemption, queueing, TTFT spikes | Lower maximum sequence length or concurrency, quantise KV, or add replicas |
| Benchmark not reproducible | Results vary across runs | Pin versions, warm up, isolate the host, increase repetitions |

## 8. Verification

- Before and after runs under the measurement method, with the configuration diff recorded.
- Accuracy gate passed on the task evaluation for every lossy change.
- Startup log reviewed for the actual quantisation kernels, KV capacity and maximum concurrency.
- Load test at expected peak plus headroom confirms the SLO and no preemption storms.
- Rollback path tested: previous model and configuration can be redeployed.
- Production rollout of a lossy change (quantisation scheme, lossy speculation, KV quantisation) or an engine major-version upgrade is approved by the model owner against the recorded accuracy-gate and load-test evidence, goes out by canary with automatic rollback, and keeps the previous artifact and configuration deployable until a full traffic cycle passes.

## 9. Version notes

Verified 2026-12-27 (engine comparison re-checked 2027-01-02 in [Inference engine selection](inference-engine-selection.md)):

- vLLM latest release v0.36.0 (2026-12-25), https://github.com/vllm-project/vllm/releases. Stable documentation: https://docs.vllm.ai/en/stable/; the `latest` documentation tracks the developer preview.
- Quantisation formats and hardware matrix, including the activation-quantisation fallback warning and `VLLM_STRICT_QUANT_SCHEME`, and the TorchAO integration marked deprecated in the developer-preview docs: https://docs.vllm.ai/en/latest/features/quantization/.
- Speculative decoding methods (n-gram, suffix, draft model, EAGLE, MTP and others, including a lossy verification option): https://docs.vllm.ai/en/latest/features/speculative_decoding/.
- Parallelism and scaling guidance: https://docs.vllm.ai/en/latest/serving/parallelism_scaling/. Benchmarking uses `vllm bench serve`.
- Engine features change quickly; re-verify against the stable docs for the version you deploy.

## 10. Limitations

- Sections 1 to 6 use vLLM as the worked example; other engines differ. The engine comparison, selection criteria and engine benchmark method are in [Inference engine selection](inference-engine-selection.md).
- Gains are workload and hardware specific; no figure here substitutes for measurement.
- Training-time compression (distillation, quantisation-aware training) is covered in [Model export and compression](model-export-compression.md).
