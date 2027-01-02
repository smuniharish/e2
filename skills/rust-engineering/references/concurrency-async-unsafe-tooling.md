# Concurrency, async, unsafe and tooling

Freshness: verify against current Rust, Cargo, tokio and tool documentation; last reviewed 2026-12. Crate APIs shown (tokio, proptest) are for their current major versions.

## 1. Threads, channels and shared state

Scoped threads borrow from the parent stack without `Arc`:
```rust
fn parallel_sum(data: &[u64]) -> u64 {
    let mid = data.len() / 2;
    let (left, right) = data.split_at(mid);
    std::thread::scope(|s| {
        let a = s.spawn(|| left.iter().sum::<u64>());
        let b = s.spawn(|| right.iter().sum::<u64>());
        a.join().expect("left worker panicked") + b.join().expect("right worker panicked")
    })
}
```

Channels for producer/consumer:
```rust
use std::sync::mpsc;
use std::thread;

let (tx, rx) = mpsc::sync_channel::<String>(100); // bounded: provides backpressure
let producer = thread::spawn(move || {
    for i in 0..1_000 {
        if tx.send(format!("item-{i}")).is_err() {
            break; // receiver dropped
        }
    }
});
for msg in rx {
    // the loop ends when every sender is dropped
    process(&msg);
}
producer.join().expect("producer panicked");
```

Shared mutable state:
```rust
use std::sync::{Arc, Mutex};

let counter = Arc::new(Mutex::new(0u64));
let handles: Vec<_> = (0..4)
    .map(|_| {
        let counter = Arc::clone(&counter);
        std::thread::spawn(move || {
            for _ in 0..1_000 {
                *counter.lock().expect("mutex poisoned") += 1;
            }
        })
    })
    .collect();
for h in handles {
    h.join().expect("worker panicked");
}
```
Notes:
- A `Mutex` is poisoned when a thread panics while holding it; `lock()` then returns `Err`. Decide whether to propagate (common) or recover with `into_inner()` on the error.
- Keep critical sections short; never call unknown code or perform I/O while holding a lock.
- For a simple counter, `AtomicU64::fetch_add(1, Ordering::Relaxed)` is sufficient when no other memory is synchronised through it.
- Lock ordering: acquire multiple locks in one global order to avoid deadlock.

## 2. Async with tokio

Runtime entry point:
```rust
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    run().await
}
```

Rules:
- Never block an executor thread: no `std::thread::sleep`, blocking file or socket I/O, long CPU loops or blocking database drivers inside `async fn`. Use async equivalents (`tokio::time::sleep`, `tokio::fs`, async clients) or offload.
- Offload blocking or CPU-heavy work:
```rust
let digest = tokio::task::spawn_blocking(move || compute_digest(&bytes)).await?;
```
  `spawn_blocking` uses a separate, large thread pool meant for blocking I/O; for sustained CPU-parallel work use a dedicated pool (for example rayon) and send results back through a `tokio::sync::oneshot` channel.
- Bound every await on external systems:
```rust
use std::time::Duration;
use tokio::time::timeout;

let response = timeout(Duration::from_secs(2), client_call())
    .await
    .map_err(|_elapsed| anyhow::anyhow!("upstream timed out"))??;
```
  The first `?` handles the timeout, the second the call's own error (assuming `client_call` returns a `Result` convertible to the function's error type).
- Bound concurrency instead of spawning unboundedly:
```rust
use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

async fn fetch_all(urls: Vec<String>) -> anyhow::Result<Vec<String>> {
    let limit = Arc::new(Semaphore::new(16));
    let mut set = JoinSet::new();
    for url in urls {
        let permit = Arc::clone(&limit).acquire_owned().await?;
        set.spawn(async move {
            let _permit = permit; // released when the task finishes
            fetch(&url).await
        });
    }
    let mut out = Vec::new();
    while let Some(joined) = set.join_next().await {
        out.push(joined??);
    }
    Ok(out)
}
```
  Dropping a `JoinSet` aborts its remaining tasks, which ties task lifetime to scope.
- `Send` futures: `tokio::spawn` requires `Send + 'static`. Values such as `Rc`, a `RefCell` borrow, or a `std::sync::MutexGuard` must be dropped before any `.await`:
```rust
async fn update(state: &std::sync::Mutex<State>) {
    let snapshot = {
        let guard = state.lock().expect("poisoned");
        guard.snapshot()
    }; // guard dropped here, before the await
    persist(snapshot).await;
}
```
- Cancellation: a future stops at its current `.await` when dropped (for example the losing branch of `tokio::select!`, or a timed-out call). Code between awaits must leave state consistent; check each method's cancel-safety documentation before using it in `select!` loops.
- Graceful shutdown: listen for `tokio::signal::ctrl_c()` (and SIGTERM via `tokio::signal::unix` on Unix), broadcast a shutdown signal (a `tokio::sync::watch` channel or a cancellation token from tokio-util), stop accepting work, then await in-flight tasks with a deadline.

## 3. Unsafe code

Policy:
1. Prefer a safe abstraction from std or a well-reviewed crate.
2. If unsafe is necessary, put it in a small module whose public API is safe and whose invariants are enforced by private fields and constructors.
3. Every `unsafe fn` documents its contract in a `# Safety` rustdoc section; every `unsafe { }` block has a `// SAFETY:` comment explaining why the contract holds at that call site.
4. Enable `#![deny(unsafe_op_in_unsafe_fn)]` (warn by default in edition 2024) so unsafe operations inside unsafe functions still need explicit blocks; consider `#![forbid(unsafe_code)]` in crates that need none.

```rust
/// Returns the element at `index` without bounds checking.
///
/// # Safety
///
/// `index` must be less than `values.len()`.
pub unsafe fn get_unchecked_u32(values: &[u32], index: usize) -> u32 {
    // SAFETY: the caller guarantees `index < values.len()`, so the access is in bounds.
    unsafe { *values.get_unchecked(index) }
}
```

Miri detects many kinds of undefined behaviour (out-of-bounds access, use-after-free, invalid aliasing under the current borrow model, data races, uninitialised reads) on the paths your tests execute:
```text
rustup +nightly component add miri
cargo +nightly miri test
```
Miri is slow and does not support arbitrary FFI; run it on targeted test subsets. Sanitizers (AddressSanitizer, ThreadSanitizer) are available on nightly for supported targets as a complement.

## 4. Testing

| Kind | Location | Purpose |
|---|---|---|
| Unit | `#[cfg(test)] mod tests` in the same file | Private functions and invariants |
| Integration | `tests/*.rs` | Public API only, as an external crate would use it |
| Doc tests | Code blocks in `///` comments | Examples that stay correct; use `?` with a hidden `fn main() -> Result<...>` |
| Property | proptest or quickcheck | Invariants over generated inputs (round trips, ordering, idempotence) |
| Async | `#[tokio::test]` | Async functions under a test runtime |

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn rejects_empty_input() {
        assert!(matches!(parse(""), Err(ParseError::Empty)));
    }

    proptest! {
        #[test]
        fn encode_decode_round_trip(s in ".*") {
            let encoded = encode(&s);
            prop_assert_eq!(decode(&encoded).expect("round trip yields valid UTF-8"), s);
        }
    }
}
```
Use `cargo test -- --nocapture` to see output, `cargo test name_filter` to select tests. Binaries keep logic in `lib.rs` (or modules) so it can be tested; `main.rs` stays thin.

## 5. Tooling and CI

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test --workspace --no-default-features      # when default features are optional
cargo doc --workspace --no-deps
cargo audit                                       # RustSec advisories (install cargo-audit)
cargo deny check                                  # advisories, licences, bans, sources (install cargo-deny)
```
Lint configuration can live in `Cargo.toml`:
```toml
[lints.rust]
unsafe_code = "forbid"

[lints.clippy]
unwrap_used = "warn"
```
Workspace-wide: `[workspace.lints]` plus `[lints] workspace = true` in members.

## 6. Packaging

Features must be additive (enabling one never removes behaviour), because Cargo unifies features across the dependency graph:
```toml
[features]
default = ["std"]
std = []
serde = ["dep:serde"]

[dependencies]
serde = { version = "1", optional = true, features = ["derive"] }
```

Workspace with shared dependency versions:
```toml
# Root Cargo.toml (virtual manifest)
[workspace]
members = ["crates/core", "crates/cli"]
resolver = "3"            # set it explicitly in virtual workspaces (Cargo warns otherwise); "3" matches the edition 2024 default (use "2" for older toolchains)

[workspace.package]
edition = "2024"
rust-version = "1.85"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }

# crates/core/Cargo.toml
# [package]
# edition.workspace = true
# rust-version.workspace = true
# [dependencies]
# serde = { workspace = true }
```

| Topic | Practice |
|---|---|
| Edition | New crates use the latest stable edition; migrate with `cargo fix --edition`, then update `edition` and re-run tests |
| MSRV | Declare `package.rust-version`; test it in CI with that exact toolchain; raising it is a notable change for libraries |
| Cargo.lock | Commit for binaries; for libraries committing is acceptable and common, but also test fresh resolution periodically |
| Versions | Follow semver; breaking API changes require a major bump (or minor bump for `0.x`) |
| Toolchain pinning | `rust-toolchain.toml` for applications that need reproducible builds |
| Release profile | Consider `lto`, `codegen-units = 1`, `panic = "abort"` only with measured benefit and understood trade-offs |
