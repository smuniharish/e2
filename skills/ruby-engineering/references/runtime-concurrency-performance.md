# Runtime, concurrency and performance

Freshness: checked against the Ruby 3.4, 4.0 and 4.1 release announcements on ruby-lang.org and the Rails 7.2 release notes; last reviewed 2027-01. Ruby 3.3 is in legacy maintenance until its expected end of life on 2027-03-31; plan upgrades to 3.4 or 4.x.

## 1. The GVL in practice
CRuby holds a Global VM Lock per Ractor. Within the main Ractor only one thread executes Ruby bytecode at a time. A thread releases the GVL when it:
- blocks on I/O (sockets, files, `sleep`, database drivers that release it while waiting);
- calls a C extension function that explicitly releases it (many database adapters and compression libraries do);
- is preempted by the timer thread after its time slice (about 100 ms) so other threads can run.

Consequences for services:
- A Puma process with 3 threads overlaps database and HTTP waits, but two CPU-heavy requests in the same process take turns. Measured symptom: latency rises with thread count while CPU per process stays below one core.
- Rails lowered the default Puma thread count from 5 to 3 in Rails 7.2 because well-optimised apps spent time waiting for the GVL. Treat 3 as the starting point, then measure.
- GVL wait can be measured with the GVL instrumentation API (Ruby 3.2+), exposed by gems such as `gvltools`, or visualised with the `vernier` profiler, which records GVL state per thread.

Thread-safety rules that still apply under the GVL:
```ruby
class Counter
  def initialize
    @mutex = Mutex.new
    @count = 0
  end

  # `@count += 1` is read-modify-write and can interleave between threads.
  def increment = @mutex.synchronize { @count += 1 }
  def value = @mutex.synchronize { @count }
end
```
- The GVL does not make compound operations atomic; `||=` on shared hashes, memoised class-level caches and lazy initialisation race.
- Prefer `Queue`/`SizedQueue` for hand-off (bounded `SizedQueue` provides back-pressure), and `Concurrent::Map` or per-request objects over global mutable state.
- Class-level memoisation such as `@@cache ||= {}` or `self.class.cache[key] ||= ...` is a common source of intermittent bugs under Puma and Sidekiq threads.

M:N threads: Ruby 3.3 added an M:N scheduler (opt in with `RUBY_MN_THREADS=1` for the main Ractor); Ruby 4.1 made it scale with the number of waiting threads and Ractors. Benchmark before enabling in production.

## 2. Fibers and the fiber scheduler
Since Ruby 3.0 a fiber scheduler can intercept blocking operations (`IO#read`, `sleep`, `Socket`, `Timeout`) so other fibers run while one waits. The scheduler is supplied by a library; `async` is the common choice.
```ruby
require "async"
require "async/http/internet"

Async do |task|
  internet = Async::HTTP::Internet.new
  bodies = urls.map do |url|
    task.async { internet.get(url).read } # each request runs in its own fiber
  end.map(&:wait)
ensure
  internet&.close
end
```
Rules:
- Only libraries that use Ruby's standard blocking primitives (or are scheduler-aware) yield. A C extension that blocks without releasing control stalls every fiber on the thread.
- CPU-heavy work in a fiber starves the others; move it to a thread pool, a process or a job.
- Bound concurrency explicitly (for example `Async::Semaphore`) so a fan-out cannot exhaust sockets or downstream rate limits.
- Falcon is a fiber-based web server built on this model; Puma is thread-based. Do not mix assumptions between them.

## 3. Ractors
Ractors provide parallel execution with isolated heaps. Objects crossing a boundary are copied or moved unless they are shareable (deeply frozen, or made shareable with `Ractor.make_shareable`).

Ruby 4.0 API (the `Ractor.yield`/`Ractor#take` pair was removed):
```ruby
results = Ractor::Port.new
workers = 4.times.map do |i|
  Ractor.new(results, i) do |out, id|
    out << [id, (1..5_000_000).sum { it * id }] # `it` block parameter: Ruby 3.4+
  end
end
workers.each(&:join)                 # Ractor#join added in Ruby 4.0
4.times.map { results.receive }.sort
```
Ruby 4.1 runs GC per Ractor, allows receiving with `timeout:`, restricts modifying classes owned by another Ractor and raises `Ractor::IsolationError` for `at_exit` in non-main Ractors. The `Ractor.new` experimental warning is gone in 4.1, but the feature is still described as experimental.

When to use: isolated CPU-bound computation (parsing, hashing, numeric work) that benchmarks faster than forking. Most gems, including Rails, are not designed to run inside non-main Ractors; keep framework code in the main Ractor.

## 4. JIT compilers
| Ruby | YJIT | ZJIT |
|---|---|---|
| 3.3 | Production-ready; `RubyVM::YJIT.enable` can turn it on at run time | - |
| 3.4 | Unified memory limit `--yjit-mem-size` (default 128 MiB), `--yjit-log` | - |
| 4.0 | Available | New method JIT, opt in with `--zjit`; release notes advise against production use yet |
| 4.1 | Windows (mswin) support; `RubyVM::YJIT.max_compile_time_ns=` spreads warm-up | Release notes call it ready for production; faster than YJIT on some benchmarks, about 3% slower on average on the application-like ones |

Enablement:
- Command line: `ruby --yjit` or `--zjit`; environment: `RUBY_YJIT_ENABLE=1`; Rails 7.2+ enables YJIT from an initializer on Ruby 3.3+ (`config.yjit`).
- For ZJIT in Rails on 4.1 the release notes recommend `config.yjit = false` and calling `RubyVM::ZJIT.enable` in an initializer so boot-only code is not compiled.
- Both JITs need a Ruby built with Rust support; check `ruby --version` output for `+YJIT` or `+ZJIT`.

Verification: compare p50 and p99 latency, throughput and RSS with and without the JIT under the same load for at least the warm-up period; inspect `RubyVM::YJIT.runtime_stats` (for example code region size and ratio of instructions executed in JIT code). Keep the JIT choice per service, not per fleet.

## 5. Garbage collection and memory
CRuby uses a generational, incremental mark-and-sweep collector with size-classed heaps (Ruby 4.1 increased the number of slot sizes from 5 to 12 and switched allocation to a bump pointer). Useful statistics:
```ruby
s = GC.stat
s.values_at(:count, :minor_gc_count, :major_gc_count, :heap_live_slots, :total_allocated_objects)
GC.latest_gc_info          # reason for the last GC (:newobj, :malloc, :oldgen ...)
ObjectSpace.count_objects  # per-type counts for leak hunting
```
Tuning procedure:
1. Record baseline: requests per second, p99, `GC.stat` deltas per request (`total_allocated_objects`, `major_gc_count`) and RSS after warm-up.
2. Reduce allocation first: avoid building intermediate arrays in hot loops, use `pluck` instead of instantiating models, freeze constant strings, stream large responses.
3. Only then adjust GC settings, one at a time: environment variables such as `RUBY_GC_HEAP_GROWTH_FACTOR` or `RUBY_GC_MALLOC_LIMIT`, or `GC.config` (Ruby 3.4+, for example `rgengc_allow_full_mark`). Confirm names against `GC.stat` and the documentation for your version because slot-size variables changed across releases.
4. Consider `GC.compact` before forking (or `GC.auto_compact = true`) to improve copy-on-write sharing; measure shared versus private memory per worker (`/proc/<pid>/smaps_rollup`).

Allocator:
- glibc malloc creates per-thread arenas; multi-threaded Ruby processes fragment and RSS ratchets up. Either run with jemalloc (`LD_PRELOAD=/usr/lib/.../libjemalloc.so.2`; the Rails 7.2+ generated Dockerfile sets it up) or cap arenas with `MALLOC_ARENA_MAX=2`.
- Verify the change: RSS curve over several hours under representative load, not a short benchmark.

Leak versus bloat:
| Observation | Likely cause | Next step |
|---|---|---|
| `heap_live_slots` grows without bound | Ruby-level retention (global caches, class variables, registries) | `ObjectSpace.dump_all` heap dumps at two times and diff with `heapy` or similar |
| Live slots flat, RSS grows then plateaus | Allocator fragmentation | jemalloc or `MALLOC_ARENA_MAX` |
| Live slots flat, RSS grows steadily | Native extension leak | Reproduce per gem; check the gem's issue tracker; `valgrind` or `heaptrack` on a build with symbols |

## 6. Puma sizing worked example
Container: 2 vCPU limit, 2 GiB memory limit. Measured after warm-up: 380 MiB RSS for the first worker, 180 MiB private memory for each additional forked worker with `preload_app!`, and 40 MiB for the master.
- CPU: 2 workers match the CPU limit. A third worker would only help if requests spend most time waiting on I/O and GVL wait is low.
- Memory: 40 + 380 + 180 = 600 MiB for 2 workers, leaving headroom for growth, YJIT code memory (check `--yjit-mem-size`) and spikes.
- Threads: start at 3 per worker, then load test at 3, 4 and 5; choose the value where throughput stops rising or p99 starts rising.
- Database: pool per process at least equal to threads; total connections = instances x workers x pool, which must fit the database limit (or a pooler such as PgBouncer).
- Timeouts: set `worker_timeout` and rely on the load balancer and `Rack::Timeout`-style middleware only as last resorts; fix slow endpoints instead.

## 7. Profiling procedures
| Question | Tool | Notes |
|---|---|---|
| Where is CPU time spent? | `stackprof` (sampling, `mode: :cpu` or `:wall`), `vernier` | Profile in a production-like environment with the same JIT setting |
| Is the GVL the bottleneck? | `vernier` GVL timeline, `gvltools` metrics | High GVL wait means too many threads for CPU-heavy work |
| Which code allocates? | `memory_profiler`, `stackprof` `mode: :object` | Allocation count drives GC frequency |
| What does a live process do? | `rbspy` (attaches externally without code changes) | Needs ptrace permission; use in staging or with approval |
| Rails boot and per-request memory | `derailed_benchmarks` | Compares gems' require-time memory |

Procedure: reproduce with a fixed load (for example `wrk` or `k6` against one instance), capture a profile for 30-60 seconds, change one thing, repeat, and report before and after numbers with the same load and Ruby version.
