# Runtime, async and diagnostics

Freshness: last reviewed 2026-12 against the .NET 10 (LTS) and .NET 11 (STS) documentation. Counter names, `dotnet-trace` profiles and GC defaults have changed across releases (for example the old `cpu-sampling` trace profile was removed); confirm against the docs for the installed tool and runtime versions.

## 1. GC configuration and container sizing

Settings can be applied in the project file (MSBuild property), `runtimeconfig.json` (`configProperties`) or environment variables (`DOTNET_` prefix; numeric values in hexadecimal).

| Purpose | runtimeconfig.json | Environment variable | Project property |
|---|---|---|---|
| Server vs workstation | `System.GC.Server` | `DOTNET_gcServer=1` | `ServerGarbageCollection` |
| Background GC | `System.GC.Concurrent` | `DOTNET_gcConcurrent=0` | `ConcurrentGarbageCollection` |
| DATAS on or off | `System.GC.DynamicAdaptationMode` (1/0) | `DOTNET_GCDynamicAdaptationMode` | `GarbageCollectionAdaptationMode` |
| Heap hard limit, bytes | `System.GC.HeapHardLimit` | `DOTNET_GCHeapHardLimit` (hex) | - |
| Heap hard limit, percent | `System.GC.HeapHardLimitPercent` | `DOTNET_GCHeapHardLimitPercent` (hex) | - |
| Favour small heap | `System.GC.ConserveMemory` (0-9) | `DOTNET_GCConserveMemory` | - |

Worked example: an ASP.NET Core API on .NET 10 in a 1 GiB container on a 32-core node, CPU limit 2.
- Without DATAS, server GC would create heaps based on the visible processor count and grow aggressively; with DATAS (default from .NET 9) the heap count starts at one and adapts, which is usually what a small container needs.
- Default heap hard limit is 75 percent of 1 GiB, about 768 MiB. The remaining 256 MiB must hold the runtime, JIT-compiled code, thread stacks, native libraries (for example TLS and compression) and any unmanaged buffers.
- Measure: compare `dotnet-counters` working set with GC heap size under peak load. If working set minus GC heap is 300 MiB, the 75 percent default can OOM-kill the container before the GC reacts; lower the limit (`System.GC.HeapHardLimitPercent: 60`) or raise the container limit.
- If throughput regresses with DATAS on a large dedicated host, measure with `GarbageCollectionAdaptationMode=0` and keep whichever meets both the latency and memory budget.

Allocation facts that drive GC cost:
- Objects of 85,000 bytes or more go to the large object heap, which is collected only with gen2 and not compacted by default: per-request large arrays cause gen2 GCs and fragmentation. Rent from `ArrayPool<T>.Shared` and return in `finally`.
- Pinned buffers for long-lived I/O belong on the pinned object heap (`GC.AllocateArray<T>(n, pinned: true)`, .NET 5 and later) rather than pinning ordinary gen0 arrays.
- `GC.Collect()` in application code hides problems and costs a full blocking or background collection; remove it unless a measured, documented reason exists.

## 2. Async hazards and fixes

### Sync-over-async starvation, worked example
Symptoms: an ASP.NET Core service at 300 requests per second shows p99 latency rising from 80 ms to 9 s, CPU at 15 percent, and:
```text
dotnet-counters monitor -n Orders.Api --counters System.Runtime
  ThreadPool Thread Count          212   (rising slowly)
  ThreadPool Queue Length          4,800
  ThreadPool Completed Work Item Count / sec   310
```
A dump confirms it:
```text
dotnet-dump collect -p <pid>
dotnet-dump analyze core_<timestamp>
> threadpool                # queue length and worker counts
> clrstack -all             # 200 threads in Task.Wait / ManualResetEventSlim.Wait under TokenCache.GetToken
```
Cause: `TokenCache.GetToken()` calls `httpClient.SendAsync(...).Result`. Each request blocks a pool thread waiting for an I/O completion that itself needs a pool thread to run; the pool injects threads gradually, so queued work waits behind blocked threads. Fix: make `GetTokenAsync` async through every caller (controller action, middleware), add a `SemaphoreSlim(1, 1)` with `WaitAsync` so only one refresh happens at a time, and cache the token until shortly before expiry. Raising `ThreadPool.SetMinThreads` only masks the problem. Verify: queue length near zero and thread count stable at the same load.

### Rules
- Async all the way; if a synchronous API boundary is unavoidable (for example a legacy interface), isolate it and document the blocking with a bounded dedicated thread, not the shared pool.
- `ConfigureAwait(false)` in libraries that may run under a `SynchronizationContext`; application code in ASP.NET Core does not need it. .NET 8 added `ConfigureAwaitOptions` (for example `SuppressThrowing`, `ForceYielding`) on `Task.ConfigureAwait`.
- `async void` exceptions crash the process (they are raised on the captured context); use only for event handlers and wrap the body in `try`/`catch`.
- Unobserved fire-and-forget tasks lose exceptions and outlive request scopes; queue work to a `Channel<T>` consumed by a `BackgroundService`.
- `Task.Run` in ASP.NET Core request code only adds a thread hop; use it for CPU-bound work in client apps, not to make synchronous I/O look async.
- `lock` cannot contain `await`; use `SemaphoreSlim.WaitAsync` with `try`/`finally` release. .NET 9 added `System.Threading.Lock` as a dedicated lock type for synchronous critical sections.

### ValueTask
A `ValueTask` or `ValueTask<T>` may be backed by a pooled `IValueTaskSource`, so consuming it more than once is undefined. Never await it twice, await it concurrently, call `AsTask()` twice, or read `.Result`/`GetAwaiter().GetResult()` before it has completed. If you need any of those, call `AsTask()` once and use the `Task`. Prefer `Task` for public APIs unless profiling shows the allocation matters.

### Cancellation
```csharp
public async Task ProcessAsync(Channel<Job> channel, CancellationToken stoppingToken)
{
    await foreach (var job in channel.Reader.ReadAllAsync(stoppingToken))
    {
        using var perJob = CancellationTokenSource.CreateLinkedTokenSource(stoppingToken);
        perJob.CancelAfter(TimeSpan.FromSeconds(30));
        try
        {
            await handler.HandleAsync(job, perJob.Token);
        }
        catch (OperationCanceledException) when (!stoppingToken.IsCancellationRequested)
        {
            logger.LogWarning("Job {JobId} timed out", job.Id);   // timeout, not shutdown
        }
    }
}
```
- Accept a `CancellationToken` as the last parameter of every async API and pass it to every awaited call.
- Distinguish shutdown from timeout using exception filters as above; let shutdown cancellation propagate.
- Dispose `CancellationTokenSource` instances that use `CancelAfter` or linking, otherwise timers and registrations leak.
- `Task.WaitAsync(timeout, token)` (.NET 6 and later) bounds waiting on a task that does not accept a token, but the underlying operation keeps running.
- Inject `TimeProvider` (.NET 8 and later) instead of `DateTime.UtcNow` and `Task.Delay` so timeouts are testable with a fake clock.

## 3. Disposal rules

- `IDisposable` for synchronous cleanup, `IAsyncDisposable` when cleanup does I/O (flushing streams, closing network connections); consume with `await using`.
- Types implementing both should let `DisposeAsync` do the asynchronous work and avoid blocking in `Dispose`.
- The DI container disposes services it created at the end of their lifetime; do not dispose injected services yourself, and do not resolve scoped services from the root provider (enable `ValidateScopes` and `ValidateOnBuild` in development).
- Finalizers are only for types that directly own unmanaged handles; wrap handles in `SafeHandle` instead of writing finalizers.
- Event subscriptions from long-lived publishers to short-lived subscribers keep subscribers alive; unsubscribe in `Dispose`.

## 4. Native AOT and trimming workflow

1. Add `<PublishAot>true</PublishAot>` to the project (enables AOT analyzers during build, not only at publish). Libraries declare `<IsAotCompatible>true</IsAotCompatible>` to get the same analysis.
2. Build and collect warnings: `IL2026` (`RequiresUnreferencedCode`), `IL2070`-`IL2075` (reflection on types the trimmer cannot see), `IL3050` (`RequiresDynamicCode`).
3. Replace reflection-based components: System.Text.Json source generation (`JsonSerializerContext`), configuration binding source generator, compile-time logging (`[LoggerMessage]`), minimal APIs with `WebApplication.CreateSlimBuilder` (ASP.NET Core, .NET 8 and later).
4. Annotate remaining reflection with `[DynamicallyAccessedMembers(...)]` so the trimmer keeps what is needed; never suppress a warning without a proof in a comment.
5. Publish for the target RID (`dotnet publish -r linux-x64 -c Release`) on the same OS family; a binary built on a newer Linux may not run on an older one.
6. Run the full smoke and integration suite against the published binary, not the JIT build, and compare startup time, working set and throughput.
Native AOT is unsuitable when a required dependency uses `Reflection.Emit`, runtime assembly loading or unsupported frameworks; ReadyToRun is the fallback for startup gains.

## 5. Diagnostic investigations

Install tools as .NET tools (`dotnet tool install --global dotnet-counters`, `dotnet-trace`, `dotnet-dump`, `dotnet-gcdump`) or copy the single-file builds into a debug image. All of them use the runtime's diagnostic IPC channel (EventPipe), so they work on Linux and in containers without a native profiler, provided the tool can reach the target process's socket in its temporary directory.

### Memory growth
1. `dotnet-counters monitor` for 10 minutes at steady load: note GC heap size, gen2 size, LOH size, working set and allocation rate. A rising gen2 floor after full GCs indicates retention; flat GC heap with rising working set indicates native memory.
2. `dotnet-gcdump collect -p <pid> -o before.gcdump`, apply a fixed amount of load, collect `after.gcdump`; open both in Visual Studio or PerfView and diff by type count and size. GC dumps trigger a gen2 collection and contain only type graph data, not field values.
3. For the top growing type, take a full dump (`dotnet-dump collect --type Full`) and in `dotnet-dump analyze` run `dumpheap -stat`, `dumpheap -type <Type>`, then `gcroot <address>` on a few instances to find the retaining root (static dictionary, event handler, timer, `ConcurrentDictionary` cache keyed by request data).
4. Fix the retention, then repeat step 1 to show the gen2 floor is flat.
Full dumps contain all managed and native memory, including secrets and personal data: restrict access and delete after analysis.

### CPU and wait time
```text
dotnet-trace collect -p <pid> --duration 00:00:30 -o api.nettrace
dotnet-trace collect -p <pid> --profile gc-verbose --duration 00:00:30   # allocation sampling
dotnet-trace convert api.nettrace --format speedscope
```
The default profiles (`dotnet-common` plus `dotnet-sampled-thread-time`) sample all thread stacks regardless of CPU state, so blocked threads appear too; separate CPU-bound frames from waiting frames before concluding.

### Exceptions and first-chance noise
High exception counts in `dotnet-counters` cost CPU even when caught. Collect with `--clrevents exception` or the `dotnet-common` profile and group by stack; replace exceptions used for control flow (parsing, lookups) with `TryParse`/`TryGetValue` patterns.

### Quick reference
| Symptom | First tool | Confirming evidence |
|---|---|---|
| Latency up, CPU low | `dotnet-counters` thread-pool queue length | `dotnet-dump` `clrstack -all` showing blocked waits |
| CPU high | `dotnet-trace` | Hot frames in the sampled stacks |
| Memory rising | `dotnet-counters` gen2/LOH/working set | GC dump diff, `gcroot` |
| Process hang | `dotnet-dump` | `syncblk`, `clrstack -all`, `dumpasync` |
| Frequent gen2 GCs | `dotnet-counters` gen2 count and LOH size | `gc-verbose` trace allocation stacks |

## 6. Decision tables

### Publish mode
| Need | Choose | Trade-off |
|---|---|---|
| Simplest deployment, shared runtime image | Framework-dependent | Needs matching runtime; startup pays JIT cost |
| Faster startup, full compatibility | ReadyToRun (`PublishReadyToRun`, RID-specific) | Larger output; still JITs hot methods to tier 1 |
| Fastest startup, smallest memory, no JIT allowed | Native AOT (`PublishAot`) | Trimming and no run-time codegen; reflection-heavy libraries and MVC are not supported; peak throughput can be lower than JIT with Dynamic PGO |
| No runtime on the host | Self-contained (`--self-contained`) | Patching requires rebuilding the app |

### GC mode
| Situation | Setting |
|---|---|
| ASP.NET Core service, many cores, throughput matters | Server GC (default for ASP.NET Core); DATAS on by default from .NET 9 keeps the heap proportional to live data |
| Many small containers per node, footprint matters | Server GC with DATAS, or workstation GC (`<ServerGarbageCollection>false</ServerGarbageCollection>`) |
| Maximum throughput, footprint irrelevant, regression seen with DATAS | Disable DATAS (`System.GC.DynamicAdaptationMode=0`) after measuring |
| Explicit memory cap below the container default | `System.GC.HeapHardLimitPercent` or `HeapHardLimit` |
| Desktop or tool | Workstation GC (the default outside ASP.NET Core) |

### Async return types
| Situation | Return |
|---|---|
| General async API | `Task`/`Task<T>` |
| Hot path that usually completes synchronously, measured allocation cost | `ValueTask`/`ValueTask<T>`; consumers await it exactly once |
| Streaming results | `IAsyncEnumerable<T>` with `[EnumeratorCancellation]` on the token parameter |
| Fire-and-forget background work | A hosted service or `Channel<T>` consumer, not `async void` or an unobserved `Task` |

### Test frameworks
xUnit, NUnit and MSTest are all supported and maintained; pick the one the repository already uses. For ASP.NET Core, `Microsoft.AspNetCore.Mvc.Testing` provides `WebApplicationFactory<TEntryPoint>` for in-memory host tests; override services with `WithWebHostBuilder(b => b.ConfigureTestServices(...))`.
