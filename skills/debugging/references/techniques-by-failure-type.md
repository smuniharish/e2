# Debugging techniques by failure type

Freshness: tool flags are stable across mainstream versions but verify against current documentation for the installed toolchain; last reviewed 2026-12.

## 1. Crashes and unhandled exceptions
Procedure:
1. Read the full stack trace, including "caused by" / chained exceptions; the first frame in your code is usually more informative than the top frame.
2. Reproduce with the same input; capture the input if it came from production (sanitized).
3. Inspect state at the failure point with a debugger or a post-mortem dump.
4. Trace the bad value backward through callers until you find where it was created or corrupted.

Tools:
| Runtime | Technique |
|---|---|
| Python | `python -X faulthandler app.py` for native crashes and hangs; `python -m pdb -c continue script.py` drops into post-mortem on exception; `breakpoint()` in code |
| JVM | `jstack <pid>` or `jcmd <pid> Thread.print` for thread dumps; `-XX:+HeapDumpOnOutOfMemoryError` for OOM dumps |
| Node.js | `node --inspect-brk app.js` and attach a debugger; `--trace-uncaught` for origin of uncaught throws |
| Native (C/C++/Rust unsafe) | core dump + `gdb`/`lldb` `bt`; build with `-fsanitize=address,undefined` (Clang/GCC) to catch memory errors at the faulting access |
| Go | `GOTRACEBACK=all` to print all goroutines on panic; `dlv` debugger |

Pitfall: adding a null/None check where the exception surfaced hides the real defect, which is wherever the missing value should have been set.

## 2. Wrong results (no crash)
1. Write the expected output for a concrete input as a test; confirm it fails.
2. Find the first point where an intermediate value diverges from expectation: assert or log intermediate values along the path, or step through in a debugger.
3. Halve the path: check the midpoint, then the half that is wrong (manual bisection through the computation).
4. Check data-type and boundary suspects: integer overflow, floating point comparison, rounding mode, decimal vs binary money, time zone and DST conversions, string encoding and normalisation, off-by-one in ranges, locale-dependent parsing.
5. Check assumptions about library behaviour against the installed version's documentation.

## 3. Intermittent and flaky failures
Classify first:
| Clue | Likely class |
|---|---|
| Fails more under load or on CI with more cores | Race / concurrency |
| Fails at certain times or dates | Time, time zone, clock, expiry |
| Fails only after another test | Shared state / test pollution / order dependence |
| Fails with network involvement | Timeouts, retries, DNS, rate limits |
| Fails randomly with random data | Unseeded randomness exposing an edge case |

Techniques:
- Run the test many times to measure the failure rate before and after any change (for pytest the pytest-repeat plugin provides `--count`; for Go `go test -count=200 -run TestName`; for JUnit use repeated tests). A fix is only credible if the failure rate falls from a measured baseline to zero over enough runs.
- Record seeds for property-based and randomized tests; replay the failing seed.
- Run tests in random order and in isolation to expose dependencies; bisect the preceding tests to find the polluter.
- Replace sleeps with waiting on an explicit condition (poll with timeout for the actual state change).
- Control time: inject a clock rather than reading wall time.

## 4. Concurrency failures (races, deadlocks, lost updates)
- Race detectors: `go test -race`, Clang/GCC `-fsanitize=thread`. Treat every reported race as a bug even if it seems benign.
- Deadlock: take thread dumps (`jstack`, `py-spy dump --pid <pid>`, `gdb` `thread apply all bt`) and look for cycles of threads waiting on each other's locks. Fix with a global lock order, smaller critical sections or lock-free hand-off via queues.
- Lost update / check-then-act: look for read-modify-write sequences across a network or database without atomicity. Reproduce by inserting a deliberate delay between read and write in a test, running two actors concurrently. Fix with atomic operations, database constraints, `SELECT ... FOR UPDATE`, or optimistic version checks.
- Async code: look for unawaited tasks, missing cancellation handling, blocking calls on the event loop, and shared mutable state across tasks.
- Do not "fix" by adding sleeps or retries; they shift the window. See `concurrency-engineering`.

## 5. Memory and resource leaks
Signs: steadily increasing memory, file descriptors, threads or connections; failures after hours or days; OOM kills.
Procedure:
1. Confirm a trend with metrics over time under steady load (not just high usage).
2. Take two snapshots some time apart and diff them by allocation site or object type.
3. Find who still holds references (retention path) to objects that should be gone.

Tools:
| Runtime | Technique |
|---|---|
| Python | `tracemalloc` snapshots and `snapshot.compare_to(old, "lineno")`; check unbounded caches, global lists, reference cycles with `__del__` |
| JVM | `jcmd <pid> GC.heap_dump <file>` then analyse dominator tree in a heap analyser |
| Node.js | heap snapshots via the inspector; compare retained sizes |
| Native | Valgrind `--leak-check=full`, LeakSanitizer (enabled with AddressSanitizer on Linux) |
| OS-level | `lsof -p <pid>` for open files/sockets; `/proc/<pid>/fd` count on Linux |
Common causes: caches without bounds or eviction, listeners/callbacks never unregistered, connections or files not closed on error paths, per-request objects stored in globals. See `memory-resource-management`.

## 6. Performance regressions
1. Quantify: which operation, which percentile, by how much, since when, under what load.
2. Reproduce with a benchmark or load test that shows the regression reliably; control noise (warm-up, dedicated machine, multiple runs, compare distributions not single numbers).
3. Bisect on the benchmark with a threshold script if a good version exists.
4. Profile both versions: CPU sampling profilers (`perf record -g` on Linux, `py-spy record`, async-profiler for JVM, `go tool pprof`), then compare flame graphs.
5. Check for N+1 queries, missing indexes (query plans), lock contention, GC pressure, synchronous I/O added to a hot path, cache hit-rate drops.
See `performance-engineering`.

## 7. Works here, fails there (environment-specific)
Checklist of differences to compare between environments:
- Runtime and dependency versions (lockfile honoured? different OS packages?).
- Environment variables, feature flags, config files, secrets present.
- File system: case sensitivity, path separators, line endings, permissions, available disk.
- Locale, time zone, system clock, default encoding.
- CPU architecture, container memory/CPU limits, number of cores.
- Network: DNS, proxies, TLS trust stores, egress rules.
- Data: volume, encoding, unexpected nulls, legacy records.
Technique: make the failing environment reproducible locally (same container image, same env), or print a sanitized environment fingerprint from both and diff them.

## 8. Build, dependency and toolchain failures
- Read the first error, not the last; later errors are often cascades.
- Clean build to rule out stale caches; then compare dependency resolution between good and bad builds (lockfile diff, resolved dependency tree).
- Pin and bisect dependency versions when an upgrade is suspected.
- Verify the toolchain version used by CI matches local.

## 9. Distributed system failures
- Correlate by trace ID across services; if traces are absent, add correlation IDs to logs first.
- Build a per-request timeline across services using synchronised timestamps; be aware of clock skew between hosts.
- Consider partial failure: timeouts that succeeded server-side, retries that duplicated work, messages delivered twice or out of order, stale reads from replicas or caches.
- Reproduce with fault injection in a test environment: added latency, dropped connections, killed nodes, partitioned networks.
See `distributed-systems` and `observability-engineering`.

## 10. Bisecting things other than commits
- **Input:** repeatedly halve a failing input (delta debugging) until the minimal failing case remains.
- **Configuration:** toggle half the differing settings at a time.
- **Tests:** run halves of the preceding test list to find a polluter.
- **Dependencies:** upgrade half the changed packages at a time.

## 11. Stop rule and escalation
After three failed fix attempts, or when each fix moves the problem elsewhere, stop and write down: what is known, what was tried and why it failed, and which assumptions remain untested. Then ask whether the design is sound (shared mutable state, unclear ownership, mismatched abstraction) and involve the code owner before further fixes.

## 12. Resource exhaustion and expiry
Failures that appear suddenly after long healthy operation, often across unrelated features at once, usually mean a finite resource ran out or a time-bound credential expired rather than a code change.
- **Disk or inode exhaustion:** writes, logging, temporary files or database commits fail (`ENOSPC`, "no space left on device") while reads still work. Check both free bytes and free inodes (`df -h`, `df -i` on Linux), and find the growth source (logs without rotation, unpruned artefacts, WAL or binlog retention) before deleting anything.
- **Certificate expiry:** TLS handshakes fail with an expired-certificate or "certificate not yet valid" error for every client at once. Inspect the served chain and its validity dates (for example `openssl s_client -connect host:443 -showcerts`), including intermediates and client certificates; also check the host clock, because a skewed clock gives the same symptom.
- **Handle, connection and quota limits:** "too many open files", pool-acquire timeouts or provider `429`/quota errors after gradual growth. Compare current use with the configured limit (`ulimit -n`, pool metrics, the provider quota console) and look for leaks as in section 5 before raising the limit.
- **Expired secrets and tokens:** authentication to a dependency fails for all requests at once. Check the credential's expiry and the rotation job's last run.
Fix the immediate condition, then remove the recurrence: add an alert on the remaining headroom or time-to-expiry, automate rotation or cleanup, and record the event for `incident-management`. See `reliability-engineering` and `observability-engineering`.
