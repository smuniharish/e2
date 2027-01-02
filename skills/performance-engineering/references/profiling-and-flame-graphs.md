# Profiling, Flame Graphs and Regression Gates

Profile before optimising, and make the profile answer a specific question: where is on-CPU time going, where are threads waiting, what allocates, what contends.

## 1. Choose the profile type

| Question | Profile type | What it shows | Blind spots |
|---|---|---|---|
| What burns CPU? | Sampling on-CPU | Stacks of running threads, sampled at a fixed rate | Time spent blocked or waiting |
| Why is it slow with idle CPUs? | Off-CPU / wall-clock | Stacks of threads while blocked (I/O, locks, sleep, scheduler) | Needs care to separate idle worker threads from real waits |
| Why so much GC or memory churn? | Allocation | Bytes and objects allocated by stack | Retention; use heap snapshots for leaks |
| What holds memory? | Heap snapshot / live objects | Retained size by type and path to roots | Short-lived garbage |
| Which lock hurts? | Lock / mutex contention | Wait time per lock site | Contention in lock-free structures (cache-line effects) |
| Hardware efficiency? | Hardware counters | Instructions per cycle, cache misses, branch misses | Needs host access; noisy in VMs |
| Where does a single request spend time across services? | Distributed tracing | Span timings per service and call | Intra-process detail |

Starting point by symptom:

| Symptom | Start with |
|---|---|
| High CPU, throughput limited | Sampling CPU profiler, on-CPU flame graph |
| Low CPU but slow | Off-CPU or wall-clock profiler, lock contention profile, trace spans |
| GC pauses, memory churn | Allocation profiler (bytes and objects by stack), GC logs |
| Slow only under concurrency | Lock/mutex profile, scheduler latency, connection pool wait time |
| Slow startup | Wall-clock profile of startup path, class/module load and I/O trace |
| Database dominated | Query plans and wait events before touching application code |

Start with traces or the USE method to find the component, then profile that component.

## 2. Tools by runtime

Commands are representative; confirm flags in the installed version's help before use.

| Runtime | CPU | Allocation / heap | Off-CPU, locks |
|---|---|---|---|
| Linux native (C, C++, Rust, Go binaries) | perf record -F 99 -g; eBPF profile tools | heaptrack, jemalloc or tcmalloc profiling | eBPF offcputime; perf sched |
| JVM | async-profiler (cpu, itimer modes); JDK Flight Recorder | async-profiler alloc mode; JFR allocation events; heap dumps | async-profiler wall and lock modes; JFR thread park events |
| Go | net/http/pprof or runtime/pprof CPU profile | heap and allocs profiles | block and mutex profiles (enable rates first) |
| Python | py-spy record (sampling, attaches to a running process); cProfile for deterministic call counts | tracemalloc; memray | py-spy with idle threads included; wall-clock mode |
| .NET | dotnet-trace; dotnet-counters | dotnet-gcdump; allocation events | dotnet-trace thread time |
| Node.js | --cpu-prof; inspector sampling | --heap-prof; heap snapshots | async hooks tracing; event loop delay metrics |
| Browser | Performance panel | Memory panel | Long tasks, layout and paint timings |

Deterministic profilers (instrument every call) distort short functions heavily; prefer sampling profilers for "where is time going" and deterministic ones for call counts.

Freshness: profiler names and modes change with runtime releases; last reviewed 2026-12.

### Practical settings
- Sample at an odd rate such as 99 Hz or 997 Hz to avoid lockstep with periodic activity.
- Keep frame pointers or unwind information so stacks are complete; missing frames appear as truncated towers or "unknown".
- Provide symbols: debug info for native code, perf map files or agent support for JIT runtimes.
- Profile under the representative workload from the load test, not under an idle system.
- Capture long enough to get thousands of samples in the region of interest (30-60 s at 99 Hz per core is a reasonable start).
- Production profiling: use low-overhead sampling, get authorisation, and treat output as sensitive (it can contain argument values, paths and identifiers).

### Linux CPU flame graph pipeline
Verify flags against the installed tools:
```bash
perf record -F 99 -g -p "$PID" -- sleep 30
perf script > out.stacks
stackcollapse-perf.pl out.stacks | flamegraph.pl > cpu.svg
```
Sampling at 99 Hz avoids lockstep with periodic timers. Runtime-specific profilers (py-spy, async-profiler, pprof, dotnet-trace) give better symbolisation for managed code.

## 3. Reading a flame graph

- Each box is a stack frame; its width is the share of samples in which that frame (and its children) was on the stack.
- The y-axis is stack depth: callers below, callees above (or inverted in "icicle" layouts).
- The x-axis is sorted alphabetically to merge identical stacks; **it is not time**. Use a flame chart or timeline view when order in time matters.
- Look for wide plateaus near the top: functions that are themselves expensive ("self time").
- Look for wide towers under a single caller: a call path that dominates.
- Click to zoom; search to highlight a function and see its total share.

Typical findings:
- Serialisation, parsing, regex compilation, logging formatting or reflection repeatedly doing the same work per request.
- Allocation-heavy paths causing GC to show as a large share of CPU.
- Lock acquisition frames wide in a wall-clock profile but absent from the CPU profile: contention.
- Syscall frames (read, write, futex, epoll) wide in off-CPU profiles: I/O or lock waits.

### Differential flame graphs
Collect profiles for baseline and candidate under the same workload, normalise by sample count, then diff. Frames coloured by increase or decrease show where a regression came from. Normalisation matters: a candidate that runs longer collects more samples everywhere.

## 4. Benchmark hygiene

Microbenchmarks are easy to get wrong:
- **Dead code elimination.** If the result is unused, the compiler or JIT may remove the work. Consume results through the harness's sink or blackhole.
- **Constant folding.** Inputs known at compile time can be precomputed. Load inputs from parameters or state.
- **Warm-up.** JIT tiers, caches and branch predictors need warm-up iterations; discard them.
- **Unrealistic inputs.** Tiny inputs fit in L1 cache; random inputs defeat realistic branch prediction. Use representative sizes and distributions.
- **Frequency scaling and turbo.** CPU clock changes between runs. Pin frequency where possible, or alternate baseline and candidate runs in the same job so drift affects both.
- **Noisy neighbours.** Shared CI runners vary by 5-20% or more. Use dedicated runners, more repetitions, or instruction counts as a more stable proxy for CPU-bound code.

Use the language's benchmark harness (for example JMH, criterion-style harnesses, pytest-benchmark, BenchmarkDotNet, Go's testing.B with benchstat) rather than hand-written timing loops.

## 5. Statistical regression gates

A gate must distinguish a real slowdown from noise without flaking. Recipe:

1. Run baseline and candidate in the same job, interleaved (ABAB...) to share environmental drift; at least 10-30 samples each for macro benchmarks.
2. Compare the median (robust to outliers) or a chosen percentile.
3. Compute a confidence interval for the ratio candidate / baseline (bootstrap or a non-parametric test).
4. Fail only if the whole interval lies above 1 + tolerance; warn if the interval straddles the tolerance; pass otherwise.

Executed example (Python 3.14, seeded):

```python
import random, statistics

def bootstrap_ratio_ci(base, cand, iters=2000, seed=1):
    rng = random.Random(seed)
    ratios = sorted(
        statistics.median([rng.choice(cand) for _ in cand])
        / statistics.median([rng.choice(base) for _ in base])
        for _ in range(iters))
    return ratios[int(0.025 * iters)], ratios[int(0.975 * iters) - 1]

rng = random.Random(3)
base = [rng.gauss(100, 5) for _ in range(30)]
cand = [rng.gauss(106, 5) for _ in range(30)]
lo, hi = bootstrap_ratio_ci(base, cand)
print(f"{lo:.3f}..{hi:.3f}")      # observed 1.021..1.081
print("FAIL" if lo > 1.03 else "WARN" if hi > 1.03 else "PASS")
```

The true slowdown was 6%, but with 30 noisy samples the interval (1.021 to 1.081) straddles a 3% tolerance, so the correct verdict is "warn - inconclusive", and the remedy is more samples or less noise, not a silent pass. Picking the tolerance: set it above the run-to-run noise you measure on identical code (an A/A test) and below the smallest slowdown that matters to users or cost.

Also:
- Track results over time; a series of individually tolerated 1% regressions adds up. Compare against a fixed reference as well as the previous commit.
- Gate on resource counters that are less noisy (allocations per operation, instructions, queries per request) alongside time.
- Record environment metadata with every result so outliers can be explained.

## 6. From profile to fix

| Finding | Typical fix | Verify |
|---|---|---|
| Repeated expensive computation | Hoist, memoise with bounded size, precompute at startup | CPU per request; cache size bounded |
| N+1 queries or chatty RPC | Batch, join, or prefetch | Queries per request; downstream load |
| Allocation churn | Reuse buffers, avoid intermediate collections, stream | Allocations per op; GC time |
| Lock contention | Narrow critical sections, shard locks, use concurrent structures | Lock wait time; throughput at N |
| Serialisation cost | Cheaper format or codec, avoid re-encoding | CPU profile share |
| Blocking I/O on event loop | Move to async I/O or worker pool | Event loop delay; tail latency |
| Algorithmic | Better complexity or data structure | Benchmark across input sizes |

After each fix, re-profile: the next bottleneck is often somewhere else, and the expected improvement may be capped by Amdahl's law (if the fixed part was 30% of time, the best possible speed-up is about 1.43x).

## 7. Iterative optimisation experiment loop

For a series of small optimisation attempts, whether run by a person or an agent:

1. **Set up once:** the metric command (a script that builds, runs the benchmark and prints one number), the direction (lower or higher is better), the correctness command (tests that must pass), the editable scope, the trial budget (number of trials or hours) and the noise threshold from an A/A run of the unchanged code (section 5).
2. **Baseline:** run the metric command repeatedly on the starting commit and record the median and spread.
3. **One change per trial,** committed on a working branch.
4. **Measure** with repeated runs (interleaved with the baseline where possible) and apply the gate in section 5: keep the change only if correctness passes and the improvement clears the noise threshold; otherwise revert the commit.
5. **Journal every trial,** including failures and reverts: trial number, commit, hypothesis, change summary, metric samples and median, verdict, notes. The journal prevents repeating failed ideas and is the evidence for the final result.
6. **Stop rules:** stop when the budget is spent, when a set number of consecutive trials (for example five) fail to improve beyond the threshold (plateau), or when the target is met. On a plateau, re-profile before continuing rather than trying more variants of the same idea.
7. **Confirm at the end:** re-run the final state against the original baseline with a fresh set of samples, because small accepted gains can be noise that accumulates.

| Trial | Commit | Hypothesis | Samples (median, spread) | Verdict | Notes |
|---|---|---|---|---|---|

## 8. Web page performance investigation

1. **Confirm what was measured.** For every run record the served build identity (commit or build ID from a header or asset hash), the configuration and feature flags, device and network profile, and browser version. A run against a cached or different build is invalid.
2. **Control builds from the merge base.** Compare the candidate against a build of the merge-base commit measured in the same session and conditions, not against yesterday's production numbers.
3. **Keep every run.** Retain failed and outlier runs with their traces; explain outliers rather than deleting them, and report medians and the spread across runs.
4. **Check user-centred metrics,** not only a custom "ready" mark: the Largest Contentful Paint candidate element and time (good is 2.5 s or less at the 75th percentile of page loads; it includes server response time), Cumulative Layout Shift (each shift scores impact fraction times distance fraction), and long tasks over 50 ms on the main thread. A custom readiness improvement that moves the LCP element later, adds layout shift or creates long tasks is not a win.
5. **Critical-path arithmetic:** for a blocking chain (HTML, render-blocking CSS, fonts, hero image), add the durations along the chain; an improvement off the critical path changes nothing until it becomes the longest path. State the slack each resource has before it would become critical.
6. **Event-loop ordering:** work scheduled with microtasks (promise callbacks) runs before the browser can render; long chains of them delay paint just like a long task. Timers and `requestAnimationFrame` callbacks run at different points of the frame; do not assume a callback has run before paint.
7. **Field data decides:** confirm lab findings against real-user measurements at the 75th percentile before claiming a user-visible improvement.
