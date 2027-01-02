# Inference engine selection

How to choose an LLM serving engine by evidence rather than reputation. The comparison summarises what each project's own documentation stated when reviewed; engines change monthly, so re-read the documentation for the exact version before committing, and benchmark on your own workload. This is not a ranking. Last reviewed 2027-01-02.

## 1. Engines in scope
| Engine | What it is | Status noted in its documentation (2027-01) |
|---|---|---|
| vLLM | Open-source LLM serving engine with paged KV cache, continuous batching and an OpenAI-compatible server | Active; frequent releases; stable and developer-preview documentation tracks |
| SGLang | Open-source serving framework for LLMs and multimodal models, with RadixAttention prefix caching | Active; v1.0 announced December 2026 |
| Hugging Face Text Generation Inference (TGI) | Launcher and server for popular open models | **Archived**: the GitHub repository has been read-only since 2026-03-21, so no fixes, including security fixes, will ship; the project pointed users to vLLM, SGLang, llama.cpp or MLX. Do not start new deployments on it and plan migration for existing ones |
| NVIDIA TensorRT-LLM | NVIDIA library for optimised LLM inference on NVIDIA GPUs, with a PyTorch-based LLM API | Active; some features (for example disaggregated serving) marked beta |
| NVIDIA Triton Inference Server | General model server for many frameworks and backends (TensorRT, PyTorch, ONNX, OpenVINO, Python, vLLM and TensorRT-LLM backends) | Active; part of NVIDIA AI Enterprise |
| llama.cpp (`llama-server`) | C/C++ inference for GGUF models on CPUs and GPUs, with an HTTP server | Active; MIT licence |
| ONNX Runtime generate() API (onnxruntime-genai) | Generation loop for ONNX models on ONNX Runtime execution providers | **Preview; API subject to change** |
| Ollama | Local model runner and API built around packaged models | Active; aimed at local and developer use |

## 2. Comparison by dimension
Cells summarise documented capabilities; "check" means the reviewer did not confirm it in the project's documentation and it must be verified before relying on it.

| Dimension | vLLM | SGLang | TGI | TensorRT-LLM (+ Triton) | llama.cpp | ONNX Runtime GenAI | Ollama |
|---|---|---|---|---|---|---|---|
| Hardware | NVIDIA (Volta onward, feature support varies by generation), AMD, Intel GPU, CPU; TPU via a separate plugin | NVIDIA, AMD, Intel Xeon, Google TPU, Ascend NPU, Moore Threads MUSA | NVIDIA and other accelerators per its docs (check) | NVIDIA GPUs only; Triton itself also serves CPU, ARM and Inferentia for other backends | CPU, Apple silicon, NVIDIA, AMD and other GPU back ends | Whatever ONNX Runtime execution providers support (CPU, CUDA, DirectML and others; check per model) | CPU and consumer GPUs on macOS, Windows and Linux (check per platform) |
| Quantisation | Many formats (GPTQ, AWQ, FP8 and others); support varies by hardware; TorchAO integration marked deprecated | Several formats including FP8 and FP4 variants (check per model) | bitsandbytes and GPTQ | FP8 on Hopper and later, FP4 on Blackwell, other schemes via its quantisation toolkit | GGUF integer quantisation at several bit widths | Quantised ONNX models produced by its model builder (check) | GGUF-based packaged quantisations |
| Batching and scheduling | Continuous batching, chunked prefill, automatic prefix caching, speculative decoding | Continuous batching, RadixAttention prefix reuse, speculative decoding | Continuous batching, paged attention | In-flight batching, paged KV cache with reuse, chunked prefill, speculative decoding (EAGLE, MTP, n-gram); Triton adds dynamic and sequence batching for general models | Continuous batching with parallel slots | Single-process generation loop; batching limited (check) | Local request queue; not designed for high-concurrency serving |
| Structured output | JSON schema, regex and grammar constraints through grammar back ends | JSON schema, regex, EBNF and Lark through XGrammar (default), Outlines or llguidance; one constraint per request | "Guidance" grammar for JSON and tools | Guided decoding (check supported grammar forms) | GBNF grammars and schema-constrained JSON | Structured output for tool calling | JSON schema via request format (check) |
| Multi-LoRA | Yes; not compatible with speculative decoding per the compatibility matrix; LoRA applies only to the language backbone of multimodal models | Yes; per-request adapter selection, runtime load/unload, cap on distinct adapters per batch | Check | Multi-adapter (Hugging Face and NeMo formats) | LoRA adapters (check hot-swap and per-request use) | Check | Adapters through model packaging (check) |
| Observability | Prometheus metrics endpoint | Prometheus metrics (`--enable-metrics`) | OpenTelemetry tracing and Prometheus metrics | `trtllm-serve` exposes `/health`, `/metrics` (beta) and `/version`; Triton exposes health, utilisation, throughput and latency metrics | `/health`, `/slots` and, with `--metrics`, a Prometheus `/metrics` endpoint | Application-level only (check) | Minimal; logs (check) |
| API surface | OpenAI-compatible | OpenAI-compatible | Own API plus an OpenAI-compatible Messages API | LLM API (Python); `trtllm-serve` OpenAI-compatible server; Triton or other front ends | OpenAI- and Anthropic-compatible routes | C, C++, C#, Python and other bindings | Own REST API plus OpenAI compatibility (check) |
| Operational maturity | Broad production use; fast-moving defaults, pin versions | Broad production use; fast-moving | Archived; no fixes or security updates | Vendor-supported; NVIDIA-only lock-in | Mature for local and edge; single-node | Preview | Developer and desktop use |

## 3. Selection criteria
Apply hard constraints first, then compare the survivors by measurement.

1. **Hardware and procurement.** The accelerators you can actually buy or rent decide the shortlist: NVIDIA-only engines are out if you run AMD, TPU, Apple silicon or CPU-only fleets.
2. **Model and format support.** Confirm the exact architecture, context length, multimodal inputs and quantisation format are supported on your hardware for the engine version you will run. Check feature compatibility matrices (for example LoRA with speculative decoding).
3. **Workload shape.** High-concurrency online chat favours engines with continuous batching and prefix caching; shared long system prompts favour strong prefix reuse; offline batch jobs favour throughput; single-user or on-device use favours llama.cpp, ONNX Runtime or Ollama.
4. **Required features.** Structured output grammars, per-request multi-LoRA, speculative decoding, tool calling, embeddings or reranking on the same server.
5. **Operations.** Metrics and tracing, health endpoints, graceful drain, model hot reload, container images, security update cadence, licence, and whether a vendor support contract is needed.
6. **Maintenance status.** Avoid new deployments on archived projects, or on projects in maintenance mode or preview, for production-critical paths unless the gap is accepted and recorded; plan migration for existing ones.
7. **Team fit.** Language and build toolchain, debugging depth available, and existing platform (for example, an existing Triton estate serving non-LLM models).

**Should:** Record the engine decision with the version, hardware, model revision, quantisation, features relied on, the benchmark evidence, rejected alternatives with reasons and a re-evaluation trigger (new model family, hardware change, maintenance-status change or a major release).

## 4. Benchmark method for engine comparison
Use the general method in [Inference optimisation](inference-optimization.md#6-measurement-method), with these engine-specific controls:
1. **Same model, same precision.** Identical model revision and equivalent quantisation; if formats differ (GGUF versus FP8), treat the comparison as model-plus-engine and gate quality separately.
2. **Same tokenizer and chat template.** Verify prompts tokenize to the same lengths on each engine.
3. **Fixed workload distribution.** Replay production-like prompt and output length distributions, prefix-sharing ratio and arrival pattern; fix sampling parameters and maximum tokens; disable caches that would not be warm in production or warm them deliberately.
4. **Concurrency sweep.** Increase concurrency or request rate until the latency SLO breaks; record TTFT and inter-token latency at p50, p95 and p99, output tokens per second, requests per second and goodput (requests meeting the SLO).
5. **Resource view.** Peak accelerator memory, KV-cache capacity, utilisation and cost per million output tokens at the SLO-compliant operating point.
6. **Quality parity.** Run the task evaluation on each candidate's outputs; a faster engine that changes outputs (different quantisation kernels, grammar back end, sampling implementation) must pass the same accuracy gate.
7. **Cold start and operations.** Time from container start to first successful response, model load time, behaviour under overload (queueing versus rejection) and during drain.
8. **Repeat and report variance.** Three or more runs per configuration on the same day and hardware; record engine versions, flags and driver versions. Vendor and project benchmark posts are hypotheses to reproduce, not evidence for your workload.

## 5. Operational notes per engine
Flags and defaults below were read from each project's documentation on 2027-01-02; names change between releases, so confirm them against `--help` for the pinned version.

### SGLang
- Launch with `sglang serve --model-path <model>`; `--tp-size` sets tensor parallelism and `--dp-size` runs data-parallel replicas.
- `--mem-fraction-static` controls the share of accelerator memory reserved for weights and the KV cache pool; lower it when other processes share the device or out-of-memory errors appear under load.
- `--max-running-requests` caps concurrent requests; `--chunked-prefill-size` bounds prefill chunks so long prompts do not stall decode for others.
- `--enable-metrics` turns on Prometheus metrics; `--metrics-server-port` moves `/metrics` off the API port so it can be firewalled separately.
- Set `--api-key`: without it anyone who can reach the port can send requests. Keep `--admin-api-key` (weight updates, LoRA loading, profiling) separate and only enable it when needed.

### TensorRT-LLM (`trtllm-serve`) and Triton
- `trtllm-serve <model>` serves OpenAI-compatible completions and chat routes plus `/health`, `/metrics` and `/version`; some other endpoints are labelled prototype.
- Capacity flags include `--max_batch_size`, `--max_num_tokens`, `--kv_cache_free_gpu_memory_fraction` and the parallelism sizes `--tp_size`, `--pp_size` and `--ep_size`.
- Pass a YAML file with `--config` (the older `--extra_llm_api_options` is an equivalent alias) and keep it in version control with the engine version.
- The metrics endpoint is documented as beta; enabling per-iteration statistics can cost some throughput, so sample them at an interval in production.
- Use Triton when the estate also serves non-LLM models or needs its ensemble, dynamic-batching and model-repository features; otherwise `trtllm-serve` avoids an extra layer.

### llama.cpp (`llama-server`)
- `--host` defaults to 127.0.0.1; binding to other interfaces without `--api-key` (or `--api-key-file`) and TLS (`--ssl-key-file`, `--ssl-cert-file`) or a reverse proxy exposes an unauthenticated server.
- `-np/--parallel` sets the number of slots (default auto); continuous batching is on by default. With a unified KV cache, slots share one context pool, so per-request context is smaller than `-c/--ctx-size` suggests when many slots are busy.
- `-ngl/--n-gpu-layers` decides how many layers sit in accelerator memory; partial offload trades memory for much lower throughput.
- `-ctk/-ctv` select KV cache types (default f16); quantised KV caches save memory but must pass the same quality gate as weight quantisation.
- `/health` is public (no key check); `/slots` is enabled by default and shows per-slot state, so disable it with `--no-slots` on shared networks; `/metrics` needs `--metrics`.
- Every flag has an `LLAMA_ARG_*` environment variable, which suits container configuration.

### ONNX Runtime generate() API
- The API is documented as preview and subject to change: pin the package version, wrap it behind your own interface and re-run parity tests on every upgrade.
- Throughput depends on the execution provider chosen for the target device; benchmark each provider you plan to ship rather than assuming GPU parity with server engines.

### Ollama
- The server binds 127.0.0.1:11434 by default; changing `OLLAMA_HOST` to 0.0.0.0 exposes the API to the network, so put authentication and TLS in front of it.
- The default context window is 4,096 tokens unless `OLLAMA_CONTEXT_LENGTH` or a per-request option raises it; set it explicitly for long-prompt workloads and check prompt token counts in tests.
- Models stay loaded for 5 minutes after use by default (`OLLAMA_KEEP_ALIVE` or the per-request `keep_alive` changes this), which affects cold-start latency and memory.
- Concurrency: `OLLAMA_NUM_PARALLEL` (parallel requests per model; default 1 on most back ends), `OLLAMA_MAX_LOADED_MODELS` (default 3 per GPU, or 3 on CPU, if memory allows) and `OLLAMA_MAX_QUEUE` (default 512; beyond it requests get HTTP 503).
- `OLLAMA_KV_CACHE_TYPE` (default f16) and `OLLAMA_FLASH_ATTENTION` trade memory for quality and speed; gate them like any quantisation change.

## 6. Acceptance checks
- Shortlist shows the hard constraints that eliminated each engine.
- Feature claims relied on are confirmed in the documentation for the deployed version.
- Benchmark report covers latency percentiles, goodput, memory, cost, quality parity and cold start, with versions.
- Maintenance status and licence recorded; re-evaluation trigger set.
- Network exposure, authentication and metrics endpoints of the chosen engine reviewed against the operational notes above.
