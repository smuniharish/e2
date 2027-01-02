# ASP.NET Core API: socket exhaustion and thread-pool starvation

## Diagnosis

Four defects produce the two symptoms.

1. **`using var client = new HttpClient()` per request leads to `SocketException` (address already in use).** Each instance owns its own `SocketsHttpHandler` and connection pool. Disposing it closes the connection, and the client side of each TCP connection then sits in `TIME_WAIT` for up to a few minutes. Under load, the ephemeral port range runs out. `using` does not help. It is the cause, because it guarantees a new pool and a new connection for every call.
2. **`.Result` on async calls leads to thread-pool starvation.** Each request blocks a pool thread while its I/O completes, and the continuation that would complete that I/O also needs a pool thread. The pool injects threads slowly (roughly one or two per second beyond the minimum), so the queue grows, latency climbs into seconds, and CPU stays low. Timeouts then trigger retries, which open *more* connections, so the two symptoms feed each other.
3. **`async void` handler with `catch (Exception) {}`.** Failures disappear silently, including `OperationCanceledException` and real bugs. Nothing can await the work, so it can outlive the request scope and use disposed scoped services such as `DbContext`. If the empty catch is ever removed, an exception escaping `async void` crashes the process.
4. **No `CancellationToken`.** When the client disconnects or the server shuts down, the work carries on anyway, holding threads, connections and downstream capacity for responses nobody will read.

### Confirm before and after

```text
dotnet-counters monitor -n Api --counters System.Runtime,System.Net.Http
  ThreadPool Queue Length       -> thousands (starvation)
  ThreadPool Thread Count       -> slowly rising
  http-client current-requests / connections -> churning
netstat -an | find /c "TIME_WAIT"          (or: ss -s on Linux)
dotnet-dump collect -p <pid>; dotnet-dump analyze <dump> -> clrstack -all
  -> many threads in Task.Wait / ManualResetEventSlim.Wait under the .Result call sites
```

## Fix 1: managed `HttpClient` through `IHttpClientFactory`

```csharp
// Program.cs
builder.Services.AddHttpClient<IPricingClient, PricingClient>(c =>
{
    c.BaseAddress = new Uri(builder.Configuration["Pricing:BaseUrl"]!);
    c.Timeout = TimeSpan.FromSeconds(10);                 // backstop; tokens are primary
})
.ConfigurePrimaryHttpMessageHandler(() => new SocketsHttpHandler
{
    PooledConnectionLifetime = TimeSpan.FromMinutes(2),  // picks up DNS changes
    MaxConnectionsPerServer = 100,
})
.AddStandardResilienceHandler();   // Microsoft.Extensions.Http.Resilience: retry w/ backoff, timeout, circuit breaker
```

```csharp
public sealed class PricingClient(HttpClient http) : IPricingClient
{
    public async Task<Price> GetPriceAsync(string sku, CancellationToken ct)
    {
        using var resp = await http.GetAsync($"prices/{Uri.EscapeDataString(sku)}", ct);
        resp.EnsureSuccessStatusCode();
        return await resp.Content.ReadFromJsonAsync<Price>(ct)
               ?? throw new InvalidOperationException($"empty price for {sku}");
    }
}
```

The factory pools and rotates handlers, so connections are reused across requests and DNS changes are still respected. Do **not** dispose the injected `HttpClient`. Do dispose the `HttpResponseMessage`. A single `static readonly HttpClient` with `PooledConnectionLifetime` set is also correct. The factory is preferable here because it adds DI, configuration and resilience in one place.

## Fix 2: async all the way, with cancellation

```csharp
// before
[HttpGet("{sku}")]
public IActionResult Get(string sku)
{
    var price = _pricing.GetPriceAsync(sku).Result;   // blocks a pool thread
    return Ok(price);
}

// after
[HttpGet("{sku}")]
public async Task<ActionResult<Price>> Get(string sku, CancellationToken ct)
{
    var price = await _pricing.GetPriceAsync(sku, ct);   // ct = HttpContext.RequestAborted
    return Ok(price);
}
```

Apply this through the whole call chain: services, repositories (`ToListAsync(ct)`, `SaveChangesAsync(ct)`), and middleware (`InvokeAsync(HttpContext ctx)` using `ctx.RequestAborted`). Search the codebase for `.Result`, `.Wait()` and `GetAwaiter().GetResult()` and remove each one. Enable analyzers to stop them coming back. `Microsoft.VisualStudio.Threading.Analyzers` flags sync-over-async (VSTHRD002) and `async void` (VSTHRD100). CA2016 flags tokens that are not forwarded. Treat these warnings as errors in `Directory.Build.props`.

If a token fetch or cache refresh was the reason for blocking, make it `GetTokenAsync(ct)` guarded by a `SemaphoreSlim(1,1)` with `WaitAsync(ct)` and a cached expiry. Do not use `lock` around an `await`.

Do **not** "fix" this by raising `ThreadPool.SetMinThreads`. That only hides the starvation until the next load increase.

## Fix 3: replace the `async void` handler

If the handler does background work, move that work to a queue owned by a hosted service, so exceptions are observed and the lifetime is explicit:

```csharp
public sealed class WorkQueue
{
    private readonly Channel<WorkItem> _ch = Channel.CreateBounded<WorkItem>(
        new BoundedChannelOptions(1_000) { FullMode = BoundedChannelFullMode.Wait });
    public ValueTask EnqueueAsync(WorkItem item, CancellationToken ct) => _ch.Writer.WriteAsync(item, ct);
    public IAsyncEnumerable<WorkItem> ReadAllAsync(CancellationToken ct) => _ch.Reader.ReadAllAsync(ct);
}

public sealed class WorkProcessor(WorkQueue queue, IServiceScopeFactory scopes,
                                  ILogger<WorkProcessor> log) : BackgroundService
{
    protected override async Task ExecuteAsync(CancellationToken stoppingToken)
    {
        await foreach (var item in queue.ReadAllAsync(stoppingToken))
        {
            try
            {
                await using var scope = scopes.CreateAsyncScope();   // fresh scoped services
                var handler = scope.ServiceProvider.GetRequiredService<IWorkHandler>();
                await handler.HandleAsync(item, stoppingToken);
            }
            catch (OperationCanceledException) when (stoppingToken.IsCancellationRequested)
            {
                break;                                               // shutdown
            }
            catch (Exception ex)
            {
                log.LogError(ex, "Work item {Id} failed", item.Id);  // observed, not swallowed
            }
        }
    }
}
```

The event handler then only enqueues. If the event API forces `async void` (for example a UI or SDK callback), keep the method tiny: wrap the entire body in `try/catch`, **log** the exception, and let the handler hand work to the queue. Catch-all is acceptable only at this outermost boundary, and only with logging. An empty catch never is.

## Verification

- **Integration test** (`WebApplicationFactory<Program>` plus a stub upstream, for example WireMock.Net). Fire 2,000 concurrent requests. Assert they all succeed and the upstream saw no more than `MaxConnectionsPerServer` connections. The old code fails with socket errors or timeouts.
- **Starvation regression**: run the same load with `ThreadPool.SetMinThreads` left at its default, and assert p99 stays under the SLO. Then, with `dotnet-counters`, confirm the thread-pool queue length stays near zero and the thread count is stable. Compare against the "before" capture.
- **Cancellation test**: the stub upstream delays 30 s. Cancel the request's token after 100 ms. Assert the upstream call is aborted (the stub sees the connection closed) and the endpoint returns promptly.
- **Background failure test**: enqueue an item whose handler throws. Assert the error is logged (with a `FakeLogger`) and the next item is still processed.
- **Load soak** in staging: `TIME_WAIT` count flat, no `SocketException`, and `ThreadPool Queue Length` about 0 at target RPS.
- **Build gate**: `dotnet build -warnaserror` with the threading and CA analyzers enabled, then `dotnet test`.

## Trade-offs and notes

- `AddStandardResilienceHandler` retries **idempotent** requests. Confirm that POSTs to the upstream are safe to retry, or restrict retries to GET requests.
- A bounded channel applies backpressure by blocking `EnqueueAsync` when it is full. Choose `Wait` or `DropOldest` deliberately, and expose queue depth as a metric.
- `MaxConnectionsPerServer` and the timeouts are starting values. Tune them against upstream limits using measurements.
- **Platform support:** .NET 8 reached end of support in November 2026. These fixes apply unchanged on .NET 10 LTS. Plan that upgrade separately, so security patches keep flowing.
