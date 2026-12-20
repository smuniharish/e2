# Concurrency testing

Freshness: verify tool names, flags and platform support against current tool documentation; last reviewed 2026-12.

## 1. What each technique can find

| Technique | Finds | Misses | Cost |
|---|---|---|---|
| Dynamic race detector (Go `-race`, ThreadSanitizer) | Data races on executed paths | Races on paths not executed; logical race conditions with proper locking | Roughly 2-20x slowdown (Go) or 5-15x (ThreadSanitizer) and 5-10x memory; run in CI, not production |
| Lock-order checkers (lock-order graphs in sanitizers, Helgrind/DRD, kernel lockdep) | Potential deadlocks from inconsistent acquisition order, even if no deadlock occurred in the run | Deadlocks via non-lock waits (channels, futures) | Moderate |
| Stress tests with injected yields | Atomicity violations, lost updates, ordering bugs | Rare interleavings | Cheap; needs many iterations |
| Deterministic schedulers / systematic exploration (Rust `loom`, `shuttle`, Java `jcstress` for memory-model outcomes, .NET Coyote) | Interleavings exhaustively or randomly but reproducibly, with replayable seeds | State spaces too large for exhaustive search | Requires code to use instrumented primitives |
| Undefined-behaviour interpreters (Rust Miri) | Data races and UB in unsafe code on executed paths | Slow; limited FFI support | High |
| Linearizability / history checking (Porcupine for Go, Knossos-style checkers) | Histories that cannot be explained by any sequential execution | Bugs not reflected in recorded operations | Requires recording operation start/end and results |
| Model checking (TLA+, see `formal-methods`) | Design-level protocol bugs | Implementation divergence from model | Design effort |

Commands (verify against your toolchain version):
```bash
go test -race -count=50 ./pkg/...                 # repeat to explore schedules
clang++ -fsanitize=thread -g -O1 app.cpp -o app   # TSan build; run tests normally
gcc   -fsanitize=thread -g -O1 app.c   -o app
cargo +nightly miri test                          # Miri for unsafe-heavy crates
RUSTFLAGS="--cfg loom" cargo test --release loom_ # loom-gated tests, per crate convention
```

TSan and AddressSanitizer cannot be combined in one build; run them as separate CI jobs.

## 2. Designing a stress harness

1. State the invariant as an executable check (for example: after all workers finish, `sum(accounts) == initial_total`, or no key appears twice in the output).
2. Start all workers at the same moment with a barrier or latch so they actually contend.
3. Run many short iterations rather than one long one; each iteration resets state.
4. Inject scheduling noise: `Thread.yield()`, `runtime.Gosched()`, `await asyncio.sleep(0)` at suspected boundaries, or test-only hooks between read and write.
5. Vary concurrency (2, cores, 4x cores) and constrain CPUs (taskset, container CPU limit) to change interleavings.
6. Record a seed for any randomness and print it on failure so the run can be replayed.
7. Fail fast on invariant violation and dump the operation log.
8. Bound the total runtime with a timeout so a deadlock becomes a test failure, not a hung CI job.

Example (Python, lost-update detector):
```python
import threading

def test_counter_has_no_lost_updates():
    counter = Counter()           # system under test
    n_threads, n_incs = 8, 10_000
    start = threading.Barrier(n_threads)

    def worker():
        start.wait()
        for _ in range(n_incs):
            counter.increment()

    threads = [threading.Thread(target=worker) for _ in range(n_threads)]
    for t in threads: t.start()
    for t in threads:
        t.join(timeout=30)
        assert not t.is_alive(), "worker hung: possible deadlock"
    assert counter.value == n_threads * n_incs
```

## 3. Waiting in tests without sleeps

Replace "sleep 100 ms then assert" with "poll the observable condition until true or a timeout expires, then fail with a descriptive message". Poll at a modest interval (around 10 ms) and read fresh state each iteration. A fixed delay is acceptable only when the behaviour under test is itself time-based (debounce, rate limiter window), and then only after first waiting for the triggering condition, with a comment that states the timing fact.

Prefer injectable clocks for time-dependent logic so tests advance virtual time instead of waiting.

## 4. Deterministic simulation for services

For complex concurrent components (schedulers, replication, caches with invalidation), run the component in a single-threaded simulator where network, disk and timers are fakes driven by a seeded random scheduler. Every failure is reproducible from its seed. This catches ordering bugs that stress tests reach only rarely. Keep simulation fakes faithful: include delays, reordering, duplication and crash-restart.

## 5. Concurrency code review checklist

- [ ] Shared mutable state is listed; each item names its owner or protecting lock.
- [ ] Invariants spanning multiple fields are protected by one lock or one atomic swap.
- [ ] No check-then-act across separate critical sections or separate atomic operations.
- [ ] Lock acquisition order is consistent and documented; no locks held across I/O, awaits or callbacks.
- [ ] Condition waits use predicate loops; notifications occur after state changes under the lock.
- [ ] Lazy initialization uses the platform's once primitive.
- [ ] Atomics with non-default memory ordering have a comment explaining the happens-before edge relied on.
- [ ] Every queue, pool and fan-out has a bound and an overflow policy.
- [ ] Every blocking wait has a timeout; cancellation is propagated and not swallowed.
- [ ] Background tasks are owned (joined, scoped or supervised) and their errors are surfaced.
- [ ] Event-loop code contains no blocking calls or long CPU sections.
- [ ] Tests include a race-detector run and a stress or deterministic-schedule test for the changed code.
- [ ] Shutdown path tested: drains, cancels, joins and releases resources within a deadline.

## 6. Triage of a flaky concurrent test

1. Reproduce at scale: run the single test hundreds of times in a loop, in parallel with CPU-heavy noise.
2. Classify: wrong value (atomicity/visibility), hang (deadlock/lost wakeup/missing cancellation), exception (use-after-close, iterator invalidation), timing assertion (test design).
3. Run under the race detector; fix any reported races first, even if they look benign.
4. Add invariant assertions and operation logging with thread/task IDs and monotonic timestamps.
5. Fix the cause, then keep the high-iteration run in CI for a period to confirm the flake rate drops to zero.
