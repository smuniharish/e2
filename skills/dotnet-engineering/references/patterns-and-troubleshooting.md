# .NET Engineering: implementation patterns, troubleshooting

Detail moved out of [SKILL.md](../SKILL.md) so the skill stays small enough to load in full. Read it when the task needs it.

## Implementation patterns

`Directory.Build.props` at the repository root:
```xml
<Project>
  <PropertyGroup>
    <Nullable>enable</Nullable>
    <ImplicitUsings>enable</ImplicitUsings>
    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
    <AnalysisLevel>latest-recommended</AnalysisLevel>
    <EnforceCodeStyleInBuild>true</EnforceCodeStyleInBuild>
    <RestorePackagesWithLockFile>true</RestorePackagesWithLockFile>
    <NuGetAuditLevel>low</NuGetAuditLevel>
  </PropertyGroup>
  <PropertyGroup Condition="'$(CI)' == 'true'">
    <ContinuousIntegrationBuild>true</ContinuousIntegrationBuild>
    <RestoreLockedMode>true</RestoreLockedMode>
  </PropertyGroup>
</Project>
```

Async with cancellation, timeouts and correct disposal:
```csharp
public sealed class PriceClient(HttpClient http)            // typed client from IHttpClientFactory
{
    public async Task<Price?> GetAsync(string sku, CancellationToken ct)
    {
        using var timeout = CancellationTokenSource.CreateLinkedTokenSource(ct);
        timeout.CancelAfter(TimeSpan.FromSeconds(2));
        using var response = await http.GetAsync($"prices/{Uri.EscapeDataString(sku)}", timeout.Token)
                                       .ConfigureAwait(false);
        if (response.StatusCode == HttpStatusCode.NotFound) return null;
        response.EnsureSuccessStatusCode();
        return await response.Content.ReadFromJsonAsync(PriceJsonContext.Default.Price, timeout.Token)
                                     .ConfigureAwait(false);
    }
}

[JsonSerializable(typeof(Price))]
internal partial class PriceJsonContext : JsonSerializerContext { }   // source-generated, trim- and AOT-safe
```

Allocation-free parsing with `Span<T>` (synchronous helper, so no `await` crosses the span):
```csharp
static int SumCsv(ReadOnlySpan<char> line)
{
    int total = 0;
    foreach (Range r in line.Split(','))          // MemoryExtensions.Split over spans, .NET 9 and later
        total += int.Parse(line[r], CultureInfo.InvariantCulture);
    return total;
}
```

Integration test host:
```csharp
public class OrdersApiTests(WebApplicationFactory<Program> factory)
    : IClassFixture<WebApplicationFactory<Program>>
{
    [Fact]
    public async Task Get_unknown_order_returns_404()
    {
        var client = factory.WithWebHostBuilder(b => b.ConfigureTestServices(s =>
            s.AddSingleton<IOrderStore, InMemoryOrderStore>())).CreateClient();
        var response = await client.GetAsync("/orders/does-not-exist");
        Assert.Equal(HttpStatusCode.NotFound, response.StatusCode);
    }
}
```
Detailed GC configuration, async hazards and diagnostic procedures are in the reference file.

## Troubleshooting

- First look: `dotnet-counters monitor -n <process> --counters System.Runtime,Microsoft.AspNetCore.Hosting` for CPU, GC heap, gen2 size, allocation rate, thread-pool thread count and queue length, exception count and request rate.
- CPU or wait time: `dotnet-trace collect -p <pid> --duration 00:00:30` (default profiles collect runtime events and sampled thread stacks); open the `.nettrace` in PerfView or Visual Studio, or convert with `--format speedscope`.
- Memory: `dotnet-gcdump collect -p <pid>` twice under load and compare type counts; `dotnet-dump collect -p <pid>` then `dotnet-dump analyze` with `dumpheap -stat`, `gcroot <address>`.
- Hangs and starvation: in `dotnet-dump analyze`, `threadpool`, `clrthreads`, `clrstack -all`, `syncblk` and `dumpasync` show blocked threads, held monitors and pending async state machines.
- Crash dumps: `DOTNET_DbgEnableMiniDump=1` with `DOTNET_DbgMiniDumpType` and `DOTNET_DbgMiniDumpName` writes a dump on unhandled crashes.
- In containers, the diagnostic tools need the process's diagnostic IPC socket in `/tmp`; share it with a sidecar or run the tools in the same container. Do not leave `DOTNET_EnableDiagnostics=0` set if you expect to diagnose.

## Failure mode catalogue

Each entry reads symptom -> cause -> fix.

- Latency climbs under load while CPU is low -> sync-over-async (`.Result`, `.Wait()`) blocking thread-pool threads -> make the call chain async; confirm with thread-pool queue length and blocked stacks in a dump.
- UI or legacy ASP.NET deadlock -> blocking on a task whose continuation needs the captured `SynchronizationContext` -> async all the way; `ConfigureAwait(false)` in libraries.
- Socket exhaustion or stale DNS -> `new HttpClient()` per request, or a static client never refreshing connections -> `IHttpClientFactory` or `SocketsHttpHandler.PooledConnectionLifetime`.
- `ObjectDisposedException` in background work -> scoped service (for example a `DbContext`) captured beyond its scope -> create a scope with `IServiceScopeFactory` inside the work item.
- Gen2 and LOH grow steadily -> large buffers allocated per request or caches without bounds -> `ArrayPool<T>`, streaming, bounded `MemoryCache` with size limits.
- Container OOM-killed although managed heap looks small -> native memory, many threads or a heap hard limit above the real budget -> compare working set with GC heap size, set `HeapHardLimitPercent`, inspect native allocations.
- Native AOT app fails at run time with missing members -> reflection on types the trimmer removed -> source generators, `[DynamicallyAccessedMembers]`, fix every trim warning rather than suppressing.
- `PlatformNotSupportedException` from `BinaryFormatter` after upgrading to .NET 9 or later -> implementation removed -> migrate the payload format.
- Undefined behaviour with `ValueTask` -> awaited twice, awaited concurrently or `.Result` read before completion -> await once or call `AsTask()`.
