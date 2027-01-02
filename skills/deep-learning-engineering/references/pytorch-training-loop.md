# PyTorch training loop reference

A complete, minimal single-GPU classification loop that is correct under fp32, bf16 and fp16, supports gradient accumulation and clipping, evaluates without gradients, and checkpoints everything needed for an exact-step resume. Adapt the model, loss and metric; keep the ordering.

Freshness: verify against current PyTorch documentation for the installed version; last reviewed 2026-12. Names such as `torch.amp.GradScaler("cuda")` replaced older `torch.cuda.amp.*` spellings, and `torch.load` defaults to `weights_only=True` since PyTorch 2.6.

## Ordering rules that must hold
1. `model.train()` at the start of every training epoch; `model.eval()` at the start of every evaluation.
2. Zero gradients once per optimiser step (not per micro-batch when accumulating).
3. Forward and loss inside `torch.autocast`; `backward()` outside it.
4. Divide the loss by the accumulation count so the effective gradient is an average.
5. With fp16: `scaler.scale(loss).backward()` -> (after the last micro-batch) `scaler.unscale_(optimizer)` -> clip -> `scaler.step(optimizer)` -> `scaler.update()`.
6. `scheduler.step()` after the optimiser step, once per optimiser step for step-based schedules.
7. Evaluation inside `torch.inference_mode()` (or `torch.no_grad()` if tensors must later participate in autograd).

## Full example
```python
import math
import os
import torch
import torch.nn.functional as F

def make_amp(device: torch.device):
    if device.type != "cuda":
        return False, torch.float32, torch.amp.GradScaler("cuda", enabled=False)
    if torch.cuda.is_bf16_supported():
        return True, torch.bfloat16, torch.amp.GradScaler("cuda", enabled=False)
    return True, torch.float16, torch.amp.GradScaler("cuda", enabled=True)

@torch.inference_mode()
def evaluate(model, loader, device, use_amp, amp_dtype):
    model.eval()
    loss_sum, correct, n = 0.0, 0, 0
    for x, y in loader:
        x, y = x.to(device, non_blocking=True), y.to(device, non_blocking=True)
        with torch.autocast(device_type=device.type, dtype=amp_dtype, enabled=use_amp):
            logits = model(x)
        # compute the loss in fp32 for a stable metric
        loss_sum += F.cross_entropy(logits.float(), y, reduction="sum").item()
        correct += (logits.argmax(dim=1) == y).sum().item()
        n += y.numel()
    return {"loss": loss_sum / n, "accuracy": correct / n}

def save_checkpoint(path, model, optimizer, scheduler, scaler, epoch, step, best):
    state = {
        "model": model.state_dict(),
        "optimizer": optimizer.state_dict(),
        "scheduler": scheduler.state_dict(),
        "scaler": scaler.state_dict(),
        "epoch": epoch,
        "step": step,
        "best_metric": best,
        "torch_rng": torch.get_rng_state(),
        "cuda_rng": torch.cuda.get_rng_state_all() if torch.cuda.is_available() else [],
    }
    tmp = path + ".tmp"
    torch.save(state, tmp)
    os.replace(tmp, path)  # atomic on the same filesystem

def load_checkpoint(path, model, optimizer, scheduler, scaler):
    state = torch.load(path, map_location="cpu", weights_only=True)
    model.load_state_dict(state["model"])
    optimizer.load_state_dict(state["optimizer"])
    scheduler.load_state_dict(state["scheduler"])
    scaler.load_state_dict(state["scaler"])
    torch.set_rng_state(state["torch_rng"])
    if state["cuda_rng"]:
        torch.cuda.set_rng_state_all(state["cuda_rng"])
    return state["epoch"], state["step"], state["best_metric"]

def train(model, train_loader, val_loader, epochs=10, lr=3e-4, accum=4,
          max_norm=1.0, warmup=500, ckpt="last.pt", patience=3):
    device = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    model.to(device)  # move before creating the optimizer
    use_amp, amp_dtype, scaler = make_amp(device)
    optimizer = torch.optim.AdamW(model.parameters(), lr=lr, weight_decay=0.01)
    total_steps = epochs * math.ceil(len(train_loader) / accum)

    def lr_lambda(s):
        if s < warmup:
            return (s + 1) / warmup
        p = (s - warmup) / max(1, total_steps - warmup)
        return 0.5 * (1 + math.cos(math.pi * min(1.0, p)))

    scheduler = torch.optim.lr_scheduler.LambdaLR(optimizer, lr_lambda)
    start_epoch, step, best, bad_epochs = 0, 0, -float("inf"), 0
    if os.path.exists(ckpt):
        start_epoch, step, best = load_checkpoint(ckpt, model, optimizer, scheduler, scaler)
        start_epoch += 1

    for epoch in range(start_epoch, epochs):
        model.train()
        optimizer.zero_grad(set_to_none=True)
        for i, (x, y) in enumerate(train_loader):
            x, y = x.to(device, non_blocking=True), y.to(device, non_blocking=True)
            with torch.autocast(device_type=device.type, dtype=amp_dtype, enabled=use_amp):
                logits = model(x)
                loss = F.cross_entropy(logits, y) / accum
            if not torch.isfinite(loss):
                raise FloatingPointError(f"non-finite loss at epoch {epoch} batch {i}")
            scaler.scale(loss).backward()
            last_in_epoch = (i + 1) == len(train_loader)
            if (i + 1) % accum == 0 or last_in_epoch:
                scaler.unscale_(optimizer)
                grad_norm = torch.nn.utils.clip_grad_norm_(model.parameters(), max_norm)
                scaler.step(optimizer)   # skipped automatically if grads hold inf/NaN
                scaler.update()
                optimizer.zero_grad(set_to_none=True)
                scheduler.step()
                step += 1
        metrics = evaluate(model, val_loader, device, use_amp, amp_dtype)
        if metrics["accuracy"] > best:
            best, bad_epochs = metrics["accuracy"], 0
            torch.save(model.state_dict(), "best_model.pt")
        else:
            bad_epochs += 1
        save_checkpoint(ckpt, model, optimizer, scheduler, scaler, epoch, step, best)
        if bad_epochs >= patience:
            break  # early stopping on the validation metric
    return best
```

Notes on the example:
- The final partial accumulation window in an epoch is stepped with a smaller divisor than intended; this is usually acceptable. If exactness matters, use `drop_last=True` and a length divisible by `accum`.
- `torch.isfinite(loss)` forces a device sync each step; keep it during debugging and replace with periodic checks in long runs.
- Worker RNG state and DataLoader shuffling order are not captured above; for exact mid-epoch resume, checkpoint at epoch boundaries or use a sampler that can skip already-seen indices.
- Saving `best_model.pt` separately keeps the model selected by validation even after early stopping.

## Building blocks

Seeding and worker seeding (debug reproducibility on a single platform):
```python
import os, random
import numpy as np
import torch

def seed_everything(seed: int, deterministic: bool = False) -> torch.Generator:
    random.seed(seed)
    np.random.seed(seed)
    torch.manual_seed(seed)  # seeds CPU and all CUDA devices
    if deterministic:
        # cuBLAS needs this set before the first CUDA call for deterministic matmuls
        os.environ.setdefault("CUBLAS_WORKSPACE_CONFIG", ":4096:8")
        torch.use_deterministic_algorithms(True)
        torch.backends.cudnn.benchmark = False
    g = torch.Generator()
    g.manual_seed(seed)
    return g

def seed_worker(worker_id: int) -> None:
    worker_seed = torch.initial_seed() % 2**32
    np.random.seed(worker_seed)
    random.seed(worker_seed)
```

DataLoader configured for GPU training:
```python
g = seed_everything(1234)
train_loader = torch.utils.data.DataLoader(
    train_ds, batch_size=64, shuffle=True, num_workers=8,
    pin_memory=True, persistent_workers=True, drop_last=True,
    worker_init_fn=seed_worker, generator=g,
)
# in the loop: x = x.to(device, non_blocking=True)
```

Weight-decay parameter groups for AdamW:
```python
decay, no_decay = [], []
for name, p in model.named_parameters():
    if not p.requires_grad:
        continue
    (no_decay if p.ndim < 2 else decay).append(p)  # biases and norm weights are 1-D
optimizer = torch.optim.AdamW(
    [{"params": decay, "weight_decay": 0.01}, {"params": no_decay, "weight_decay": 0.0}],
    lr=3e-4,
)
```

The warmup-then-cosine schedule is the `lr_lambda` inside `train` above; step it once per optimiser step.

## Memory, profiling and launch snippets
Activation checkpointing for a block (recompute in backward to save memory):
```python
from torch.utils.checkpoint import checkpoint
def forward(self, x):
    for block in self.blocks:
        x = checkpoint(block, x, use_reentrant=False)
    return self.head(x)
```

Peak-memory measurement for batch sizing:
```python
torch.cuda.reset_peak_memory_stats()
loss = train_step(batch)
print(torch.cuda.max_memory_allocated() / 2**30, "GiB peak tensors")
print(torch.cuda.memory_summary(abbreviated=True))
```

Profiling a few steps:
```python
from torch.profiler import profile, schedule, ProfilerActivity, tensorboard_trace_handler
with profile(
    activities=[ProfilerActivity.CPU, ProfilerActivity.CUDA],
    schedule=schedule(wait=1, warmup=1, active=3, repeat=1),
    on_trace_ready=tensorboard_trace_handler("./prof"),
    record_shapes=True, profile_memory=True,
) as prof:
    for step, batch in enumerate(train_loader):
        train_step(batch)
        prof.step()
        if step >= 6:
            break
print(prof.key_averages().table(sort_by="self_cpu_time_total", row_limit=15))
```

Distributed launch (single node, 4 GPUs):
```bash
torchrun --standalone --nproc_per_node=4 train.py --config cfg.yaml
```

## Unit tests worth having
```python
def test_gradients_flow(model, batch):
    model.train()
    x, y = batch
    loss = F.cross_entropy(model(x), y)
    loss.backward()
    for name, p in model.named_parameters():
        if p.requires_grad:
            assert p.grad is not None, f"no grad for {name}"
            assert torch.isfinite(p.grad).all(), f"non-finite grad for {name}"

def test_overfit_one_batch(model, batch, steps=300):
    opt = torch.optim.AdamW(model.parameters(), lr=1e-3)
    model.train()
    x, y = batch
    for _ in range(steps):
        opt.zero_grad(set_to_none=True)
        loss = F.cross_entropy(model(x), y)
        loss.backward()
        opt.step()
    assert loss.item() < 0.05

def test_eval_is_deterministic(model, loader, device):
    a = evaluate(model, loader, device, False, torch.float32)
    b = evaluate(model, loader, device, False, torch.float32)
    assert a == b
```
For the overfit test disable dropout-heavy regularisation and augmentation, or use a tiny model; the threshold is a smoke check, not a quality target.

## Distributed (DDP) deltas
| Concern | Single GPU | DDP |
|---|---|---|
| Launch | `python train.py` | `torchrun --nproc_per_node=N train.py` |
| Process group | none | `dist.init_process_group("nccl")` then `torch.cuda.set_device(local_rank)` |
| Model | `model.to(device)` | `DDP(model.to(local_rank), device_ids=[local_rank])` |
| Sampler | `shuffle=True` | `DistributedSampler(ds, shuffle=True)`, loader `shuffle=False`, `sampler.set_epoch(epoch)` |
| Accumulation | as above | wrap non-final micro-batches in `with ddp_model.no_sync():` to skip redundant all-reduces |
| Metrics | local sums | `dist.all_reduce` the sums and counts, then divide |
| Saving | any process | rank 0 only, `ddp_model.module.state_dict()`; `dist.barrier()` before other ranks read it |
| Effective batch | `batch * accum` | `batch * accum * world_size` |

FSDP replaces the DDP wrapper and changes how full state dicts are gathered for saving; follow the state-dict APIs for the installed version and test save and load round-trips before a long run.

## Gradient accumulation arithmetic
- Effective batch B_eff = micro_batch x accum x world_size.
- Each optimiser step sees B_eff samples; total optimiser steps per epoch = ceil(len(loader) / accum) per rank.
- Schedules defined in steps must use optimiser steps, not micro-batches; otherwise warmup and decay run `accum` times too fast.
