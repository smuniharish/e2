# Model export and compression

Procedures for converting trained PyTorch models into deployable artifacts and shrinking them, each with a verification gate. Never ship an exported or compressed model on the strength of a successful conversion alone.

Freshness: verify against current PyTorch, ONNX Runtime and Transformers documentation for the installed versions; last reviewed 2026-12. Export and quantisation APIs change across releases: the ONNX exporter now defaults to the `torch.export`-based path (`dynamo=True`), TorchScript is deprecated, and quantisation development has moved from `torch.ao.quantization` (scheduled for removal) to the separate torchao library.

## Choosing a target
| Target | Artifact | Typical runtime | Notes |
|---|---|---|---|
| Python server with PyTorch | eager model or `torch.compile` | PyTorch | Fastest path to production; compile after correctness |
| Ahead-of-time or non-Python deployment | `torch.export` ExportedProgram (`.pt2`) | PyTorch AOT tooling, mobile and edge runtimes built on export | Requires a graph without unsupported Python control flow |
| Cross-framework, CPU, many accelerators | ONNX | ONNX Runtime with an execution provider | Check operator coverage and opset |
| Vendor accelerator | Vendor format compiled from ONNX or export | Vendor runtime | Re-validate accuracy; precision defaults differ |
| Legacy | TorchScript | libtorch | Deprecated; migrate to export |

## torch.export with dynamic batch
```python
import torch
model = model.eval()
example = torch.randn(2, 3, 224, 224)
batch = torch.export.Dim("batch", min=1, max=64)
# the key must match the forward() argument name
ep = torch.export.export(model, (example,), dynamic_shapes={"x": {0: batch}})
torch.export.save(ep, "model.pt2")

loaded = torch.export.load("model.pt2").module()
with torch.inference_mode():
    for bs in (1, 7, 64):
        x = torch.randn(bs, 3, 224, 224)
        torch.testing.assert_close(loaded(x), model(x), rtol=1e-4, atol=1e-4)
```
Common blockers: data-dependent control flow (`if x.sum() > 0`), Python side effects, unsupported custom ops. Refactor the forward path or isolate the dynamic part outside the exported graph.

## ONNX export and ONNX Runtime parity
```python
import numpy as np, onnxruntime as ort, torch

batch = torch.export.Dim("batch", min=1, max=64)
onnx_program = torch.onnx.export(
    model.eval(), (example,), dynamo=True,          # the default in current releases
    input_names=["input"], output_names=["logits"],
    dynamic_shapes={"x": {0: batch}},               # key = forward() argument name
)
onnx_program.save("model.onnx")
# if conversion fails, rerun with report=True for a diagnostic report; the legacy
# TorchScript-based exporter (dynamo=False, dynamic_axes=...) is deprecated.
sess = ort.InferenceSession("model.onnx", providers=["CPUExecutionProvider"])
x = np.random.randn(4, 3, 224, 224).astype(np.float32)
onnx_out = sess.run(None, {"input": x})[0]
with torch.inference_mode():
    torch_out = model(torch.from_numpy(x)).numpy()
np.testing.assert_allclose(onnx_out, torch_out, rtol=1e-3, atol=1e-4)
```
Run the parity check on real samples, not only random tensors, and on every batch size and sequence length bucket used in production. Then compare task metrics on the evaluation set; small numeric differences can flip borderline predictions.

## Quantisation options
| Method | What is quantised | Needs | Best for | Watch for |
|---|---|---|---|---|
| Dynamic PTQ | Weights int8 ahead of time; activations quantised on the fly | Nothing extra | Linear and recurrent layers on CPU | Little benefit for convolution-heavy models |
| Static PTQ | Weights and activations int8 with calibrated ranges | Representative calibration set (hundreds of samples) | CPU and edge int8 acceleration | Activation outliers; calibration data mismatch |
| Weight-only int8 or 4-bit (LLMs) | Weights only; compute in bf16/fp16 | Supported kernels | Memory-bound decode, fitting larger models | Accuracy on reasoning, code and long-context tasks; kernel availability |
| Calibrated 4-bit methods (for example GPTQ- or AWQ-style) | Weights, using calibration data to minimise error | Calibration set, quantisation tooling | Better 4-bit accuracy than naive rounding | Calibration domain must match use |
| Quantisation-aware training | Simulated quantisation during fine-tuning | Training pipeline and data | Recovering accuracy lost by PTQ | Extra training cost |
| fp8 | Weights and/or activations | Hardware support | High-throughput serving on supporting GPUs | Scaling recipes; verify accuracy |

Dynamic int8 quantisation of Linear layers with torchao (the successor to `torch.ao.quantization.quantize_dynamic`; config class names change between torchao releases, so check the installed version):
```python
import torch
from torchao.quantization import quantize_, Int8DynamicActivationInt8WeightConfig
model = model.eval()
quantize_(model, Int8DynamicActivationInt8WeightConfig())   # in place; Linear layers by default
```
Measure latency on the target CPU or GPU afterwards: speedups depend on kernels available for the hardware (some paths expect `torch.compile`), and the accuracy gate below still applies.

## Pruning
- **Unstructured** (individual weights): high sparsity possible but dense hardware rarely gets faster; mainly reduces compressed size.
- **Structured** (channels, heads, layers): real speedups on standard hardware; needs fine-tuning to recover accuracy.
```python
import torch.nn.utils.prune as prune
prune.l1_unstructured(layer, name="weight", amount=0.3)   # adds a mask
prune.remove(layer, "weight")                             # make permanent
```
Measure latency after pruning; do not assume sparsity equals speed.

## Distillation
```python
import torch.nn.functional as F
def distillation_loss(student_logits, teacher_logits, labels, T=2.0, alpha=0.5):
    soft = F.kl_div(
        F.log_softmax(student_logits / T, dim=-1),
        F.softmax(teacher_logits / T, dim=-1),
        reduction="batchmean",
    ) * (T * T)                      # keeps gradient scale comparable across temperatures
    hard = F.cross_entropy(student_logits, labels)
    return alpha * soft + (1 - alpha) * hard
```
Run the teacher under `torch.inference_mode()` (or precompute its logits), use unlabelled in-domain data to expand the transfer set, and evaluate the student on the same slices as the teacher.

## Accuracy gate procedure
1. Freeze the evaluation set, slices and metrics used to approve the original model.
2. Define tolerances before measuring (overall and per slice, plus calibration if scores drive thresholds).
3. Evaluate original and compressed models on identical inputs; bootstrap the paired difference.
4. Inspect disagreements: sample cases where predictions differ and check whether they cluster (rare classes, long inputs, specific languages).
5. Re-select decision thresholds if score distributions moved.
6. Record method, precision, calibration data, tool versions, and results in the model card.
7. Reject or iterate (different method, exclude sensitive layers from quantisation, QAT) if any gate fails.

## Latency verification after optimisation
Harness for model-only latency (warm up, synchronise the device, report percentiles):
```python
import time, numpy as np, torch

@torch.inference_mode()
def bench(model, make_batch, n_warmup=20, n_iter=200, device="cuda"):
    model.eval()
    for _ in range(n_warmup):
        model(make_batch())
    if device == "cuda":
        torch.cuda.synchronize()
    times = []
    for _ in range(n_iter):
        x = make_batch()
        t0 = time.perf_counter()
        model(x)
        if device == "cuda":
            torch.cuda.synchronize()   # otherwise you time the kernel launch, not the work
        times.append((time.perf_counter() - t0) * 1000)
    p50, p95, p99 = np.percentile(times, [50, 95, 99])
    return {"p50_ms": p50, "p95_ms": p95, "p99_ms": p99}
```
This measures model time only; also load-test the full service with an open-loop generator so queueing and coordinated omission are captured.

- Benchmark on the target hardware with production batch sizes and sequence lengths, after warm-up, with device synchronisation, reporting p50/p95/p99 and throughput.
- Compare against the unoptimised baseline in the same environment; attribute gains to each change separately.
- Check memory (peak and steady state) and, for edge, power and thermal throttling during sustained runs.
