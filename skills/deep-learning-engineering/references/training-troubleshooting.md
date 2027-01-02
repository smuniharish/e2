# Training troubleshooting reference

Diagnose from evidence. Change one thing at a time, rerun the smallest experiment that reproduces the symptom, and record what changed.

## Triage order
1. Reproduce on a small slice with a fixed seed and deterministic settings.
2. Inspect data: decoded batch, labels, value ranges, NaN/inf in inputs, class counts.
3. Run the one-batch overfit test.
4. Log per-step loss, learning rate, global gradient norm, GradScaler scale, and per-layer gradient norms when gradients misbehave.
5. Only then change architecture, optimiser or scale.

## Rules of thumb
Verify each per project:
- Validation loss rising while training loss falls for several evaluations: overfitting; add regularisation or data, or stop early.
- GPU utilisation persistently well below saturation while the data-loading stage dominates profiles: data-bound; fix the input pipeline before touching the model.
- Gradient-norm spikes several orders of magnitude above the running median: clip (global norm, typically 1.0 for transformers) and investigate data or LR.

## Loss is NaN or inf
| Evidence | Likely cause | Fix |
|---|---|---|
| NaN from the very first step | NaN/inf in inputs or labels; log of zero; division by zero in custom loss; bad normalisation constants | Assert `torch.isfinite(x).all()` on inputs; clamp logs (`torch.log(x.clamp_min(eps))`); use built-in fused losses |
| NaN after some steps, gradient norm spikes first | LR too high, no warmup, no clipping | Lower LR, add warmup, clip global norm |
| fp16 only; GradScaler scale collapses towards tiny values | Overflow in forward (large activations) or ops that are unsafe in fp16 | Try bf16; keep sensitive ops in fp32; check custom ops run outside autocast with explicit `.float()` |
| Softmax/log computed manually | Overflow in `exp` | Use `log_softmax`, `cross_entropy`, `BCEWithLogitsLoss` |
| NaN only with a specific batch | Corrupt sample or label out of range | Log batch indices; validate dataset offline |
| NaN after resume | Scaler or optimiser state not restored, LR restarted at peak | Restore all state dicts; verify scheduler step |

Use `torch.autograd.set_detect_anomaly(True)` only while debugging; it is slow but reports the op that produced the NaN in backward.

## Loss does not decrease
| Evidence | Likely cause | Fix |
|---|---|---|
| Flat from step 0, cannot overfit one batch | Parameters frozen (`requires_grad=False`), optimiser built before unfreezing or before `model.to(device)` with a re-created model, wrong labels | Print trainable parameter count; build optimiser after final model setup |
| Loss stuck near log(num_classes) | Predicting uniform distribution; labels shuffled relative to inputs; softmax before cross-entropy | Check label alignment; pass raw logits |
| Decreases then plateaus high | LR too low or too high; schedule decays too early | LR range test; inspect LR curve vs steps |
| Training loss falls, validation does not | Overfitting, or train/val distribution or preprocessing mismatch | Compare preprocessing; add regularisation or data; check for leakage in the other direction |
| Validation better than training | Dropout/augmentation active only in training; regularised training loss | Usually benign; confirm eval mode and identical metrics |

## Exploding or vanishing gradients
- Exploding: global norm grows by orders of magnitude, loss spikes. Clip global norm, lower LR, add warmup, check initialisation, add normalisation, check for a residual branch without scaling.
- Vanishing: early-layer gradient norms near zero while late layers are non-zero. Use ReLU-family/GELU activations, residual connections, normalisation layers, appropriate initialisation; for recurrent nets prefer gated cells and gradient clipping.
- Per-layer gradient norm logging:
```python
norms = {n: p.grad.detach().norm().item()
         for n, p in model.named_parameters() if p.grad is not None}
```

## CUDA out of memory
1. Read the error: requested size, total capacity, already allocated, reserved by PyTorch. Large reserved-but-unallocated memory suggests fragmentation.
2. Measure: `torch.cuda.reset_peak_memory_stats()`, one step, `torch.cuda.max_memory_allocated()`, `torch.cuda.memory_summary()`. For timelines, record an allocator snapshot with the memory-visualisation tooling for the installed version.
3. Estimate the static part: parameters + gradients + optimiser state. For AdamW in fp32 this is about 16 bytes per parameter (4 weight, 4 grad, 8 moments) before activations.
4. Reduce in this order, measuring after each:
   - Smaller micro-batch with gradient accumulation to keep the effective batch.
   - bf16/fp16 autocast (activations shrink).
   - Activation checkpointing on the largest blocks.
   - Shorter sequences or lower resolution if acceptable to the task; dynamic padding and length bucketing for text.
   - Memory-lighter optimisers or optimiser state sharding; parameter-efficient fine-tuning for large pretrained models.
   - FSDP or other sharding across GPUs.
5. Fragmentation: allocator options set through `PYTORCH_ALLOC_CONF` (older alias `PYTORCH_CUDA_ALLOC_CONF`), for example `expandable_segments:True`, can reduce fragmentation; verify the option exists for the installed version.
6. Evaluation OOM while training fits: evaluation not under `inference_mode`/`no_grad`, or accumulating GPU tensors (keep `.item()` or move to CPU), or a larger eval batch.
7. Memory grows every step: holding references to graph-attached tensors (for example appending `loss` instead of `loss.item()` to a list).

Catching OOM to retry with a smaller batch is acceptable for exploratory tools; in training jobs prefer deterministic sizing from measurement, because a caught OOM can leave partial gradients and fragmentation.
```python
try:
    loss = train_step(batch)
except torch.cuda.OutOfMemoryError:
    optimizer.zero_grad(set_to_none=True)
    torch.cuda.empty_cache()
    raise  # or split the batch and retry in an exploratory tool
```

## Slow training and low GPU utilisation
| Profile evidence | Cause | Fix |
|---|---|---|
| Long gaps between kernels, data-loader time dominates | Input pipeline bound (decode, augmentation, remote storage) | More workers, `persistent_workers`, `prefetch_factor`, pre-decoded or sharded formats, GPU-side augmentation, local caching |
| Host-to-device copies prominent | Pageable memory, synchronous copies | `pin_memory=True` and `non_blocking=True` |
| Many tiny kernels, CPU launch bound | Small batch or many small ops | Larger batch, fused ops, `torch.compile`, CUDA graphs for static shapes |
| Frequent device syncs | `.item()`, `.cpu()`, printing tensors every step | Log every N steps; accumulate on device |
| Compute bound in fp32 matmuls | No mixed precision or TF32 disabled | Autocast bf16/fp16; allow TF32 matmul where accuracy permits |
| DDP step much slower than single GPU | Communication bound, unused parameters, small buckets | Check interconnect, `find_unused_parameters=False` when possible, `no_sync` during accumulation |

## Distributed hangs and mismatches
- Hang at start: rendezvous address or port wrong, firewall, mismatched world size; check `MASTER_ADDR`, `MASTER_PORT`, and that every rank launches.
- Hang mid-training: ranks took different control-flow paths (one rank skipped a forward or a collective, early stopping decided per rank); broadcast decisions from rank 0 and keep collectives in the same order on every rank.
- Error about parameters not receiving gradients: model has conditional branches; fix the model or enable unused-parameter detection with its overhead.
- Different results per rank: sampler not given `set_epoch`, or per-rank seeds identical when augmentation should differ.

## Determinism checklist for debugging
- Seed Python, NumPy and torch; seed DataLoader workers and pass a generator.
- `torch.use_deterministic_algorithms(True)`; set `CUBLAS_WORKSPACE_CONFIG=:4096:8` for CUDA matmul determinism; `torch.backends.cudnn.benchmark = False`.
- Expect errors from ops without deterministic implementations; choose alternatives or accept nondeterminism with a note.
- Attention kernels may be nondeterministic in backward unless deterministic mode is enforced; results across different attention backends are not bitwise identical.
- Same seed on a different GPU model, driver, or library version may still differ; compare with tolerances.
