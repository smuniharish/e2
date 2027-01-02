# Serving decisions

Trade-offs for the main model-serving choices. Each row says when to prefer each option; validate the choice with measurements on the target hardware and workload, following the method in [inference optimisation](inference-optimization.md) section 6.

## Decision table

| Decision | Choose A when | Choose B when |
|---|---|---|
| Batch vs online | Predictions can be precomputed for known entities; freshness of hours is acceptable | Inputs are only known at request time or freshness must be seconds |
| CPU vs GPU | Small models, low QPS, strict cost, simple ops | Large models, high QPS, batchable workloads; verify utilisation is high enough to pay for the GPU |
| Dynamic batching on vs off | Throughput-bound, many concurrent requests | Very low QPS or strict per-request latency where waiting dominates |
| ONNX Runtime vs native PyTorch | Portability, CPU or edge targets, supported operator set | Custom ops, rapid iteration, or features not exported cleanly |
| Weight-only int8/4-bit | Memory-bound (LLM decode, large models), need more concurrency | Accuracy margin is thin or kernels for the hardware are missing |
| Weight + activation int8 (static PTQ) | CPU or edge with int8 acceleration, representative calibration data available | Activations have outliers that break accuracy; consider QAT |
| Quantisation-aware training | PTQ loses too much accuracy and retraining is affordable | No training pipeline or data access |
| Distillation | Need large latency reductions and can afford training a student | Small speedup needed; try compression first |
| Speculative decoding | Decode-bound, low to moderate batch, good draft acceptance | High-batch throughput serving where the GPU is already saturated |
| Longer context | Task needs it and memory supports target concurrency | Retrieval or summarisation can shrink prompts more cheaply |

## Recording a decision

- Note the measured evidence behind the choice: latency percentiles, throughput, accuracy delta on the golden set and cost per 1,000 requests.
- Record the conditions that would reverse it, such as a change in request rate, context length, hardware generation or accuracy margin.
- Re-run the comparison when the model, runtime version or traffic shape changes; engine-level choices are covered in [inference engine selection](inference-engine-selection.md).
