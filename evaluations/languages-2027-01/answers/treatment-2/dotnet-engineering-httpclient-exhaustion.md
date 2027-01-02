# ASP.NET Core API: socket exhaustion and thread-pool starvation

## Diagnosis

The two production symptoms come from four defects that feed each other:

| Defect | Mechanism | Symptom |
|---|---|---|
| `using var client = new HttpClient()` per request | Each instance owns its own handler and connection pool. Disposing it closes the sockets, which then sit in `TIME_WAIT` (about 2–4 min), and connections are never reused | `SocketException: Only one usage of each socket address…` / address in use. Also extra TLS handshakes and latency |
| `.Result` on async calls | Each request blocks a thread-pool thread until the I/O finishes, and completing that I/O itself needs a pool thread. The pool adds threads only gradually (roughly 1–2 per second beyond the minimum) | Latency climbs to seconds while CPU stays low; `ThreadPool Queue Length` grows |
| `async void` handler with `catch (Exception) {}` | Callers can't await or observe it. An exception that escapes `async void` crashes the process, so someone "fixed" that by swallowing everything. Failures are now invisible, and the work may outlive the request scope (disposed `DbContext`, `ObjectDisposedException`) | Silent data loss and lost errors |
| No `CancellationToken` | Aborted or timed-out client requests keep running their downstream calls, which holds threads and sockets for work nobody will read | Load amplification during incidents |

Also note: **.NET 8 reached end of support on 2026-11-10.** Fix these defects first, then upgrade to .NET 10 (LTS) promptly. Everything below works on both versions.

## Fix 1: `IHttpClientFactory` with a typed client

```csharp
// Program.cs
builder.Services.AddHttpClient<PricingClient>(c =>
{
    c.BaseAddress = new Uri(builder.Configuration["Pricing:BaseUrl"]!);
    c.Timeout = TimeSpan.FromSeconds(10);               // backstop; per-call tokens are primary
})
.ConfigurePrimaryHttpMessageHandler(() => new SocketsHttpHandler
{
    PooledConnectionLifetime = TimeSpan.FromMinutes(2), // picks up DNS changes
    MaxConnectionsPerServer = 100                       // bound downstream concurrency
})
.SetHandlerLifetime(Timeout.InfiniteTimeSpan);          // SocketsHttpHandler handles recycling itself
// Optionally: .AddStandardResilienceHandler() (Microsoft.Extensions.Http.Resilience) for retries/circuit breaker
```

```csharp
public sealed class PricingClient(HttpClient http, ILogger<PricingClient> logger)
{
    public async Task<Price?> GetPriceAsync(string sku, CancellationToken ct)
    {
        using var resp = await http.GetAsync($"prices/{Uri.EscapeDataString(sku)}",
                                             HttpCompletionOption.ResponseHeadersRead, ct);
        if (resp.StatusCode == HttpStatusCode.NotFound) return null;
        resp.EnsureSuccessStatusCode();
        return await resp.Content.ReadFromJsonAsync<Price>(ct);
    }
}
```

Don't dispose the injected `HttpClient`, because the factory owns the handler. Dispose the `HttpResponseMessage` (`using var resp`). A single static `HttpClient` with `SocketsHttpHandler { PooledConnectionLifetime = … }` is an equally valid alternative when DI isn't convenient.

## Fix 2: async all the way, with cancellation

```csharp
[HttpGet("{sku}")]
public async Task<ActionResult<Price>> Get(string sku, CancellationToken ct)   // bound to HttpContext.RequestAborted
{
    var price = await _pricing.GetPriceAsync(sku, ct);
    return price is null ? NotFound() : Ok(price);
}
```

- Replace every `.Result`, `.Wait()` and `GetAwaiter().GetResult()` with `await`, and make the callers async too. That usually means changing interfaces such as `IPriceService.GetPrice` to `GetPriceAsync(..., CancellationToken)`. If a synchronous interface truly can't change (for example a third-party callback), isolate it and document it. Don't raise `ThreadPool.SetMinThreads` as the fix, because that only hides the problem.
- Accept `CancellationToken ct` as the last parameter of every async method and pass it to every awaited call (HTTP, EF Core `ToListAsync(ct)`, `Task.Delay(…, ct)`).
- For per-operation timeouts, link the tokens and dispose the source:
  ```csharp
  using var cts = CancellationTokenSource.CreateLinkedTokenSource(ct);
  cts.CancelAfter(TimeSpan.FromSeconds(3));
  var price = await _pricing.GetPriceAsync(sku, cts.Token);
  ```
- Treat `OperationCanceledException` caused by client aborts as normal. Don't log it as an error.

## Fix 3: replace `async void` + swallowed exceptions

`async void` is acceptable only for true UI event handlers. In a server app, move the work onto a `Channel<T>` consumed by a `BackgroundService`. The work then has an owner, a DI scope, a cancellation token and error logging.

```csharp
public sealed class OrderEventQueue
{
    private readonly Channel<OrderPlaced> _ch =
        Channel.CreateBounded<OrderPlaced>(new BoundedChannelOptions(1_000)
            { FullMode = BoundedChannelFullMode.Wait });
    public ValueTask EnqueueAsync(OrderPlaced e, CancellationToken ct) => _ch.Writer.WriteAsync(e, ct);
    public IAsyncEnumerable<OrderPlaced> ReadAllAsync(CancellationToken ct) => _ch.Reader.ReadAllAsync(ct);
}

public sealed class OrderEventWorker(OrderEventQueue queue, IServiceScopeFactory scopes,
                                     ILogger<OrderEventWorker> log) : BackgroundService
{
    protected override async Task ExecuteAsync(CancellationToken stoppingToken)
    {
        await foreach (var evt in queue.ReadAllAsync(stoppingToken))
        {
            try
            {
                await using var scope = scopes.CreateAsyncScope();
                var handler = scope.ServiceProvider.GetRequiredService<IOrderPlacedHandler>();
                await handler.HandleAsync(evt, stoppingToken);
            }
            catch (OperationCanceledException) when (stoppingToken.IsCancellationRequested)
            {
                break;                                        // shutdown
            }
            catch (Exception ex)
            {
                log.LogError(ex, "Handling OrderPlaced {OrderId} failed", evt.OrderId);
                // dead-letter / retry policy here, never silent
            }
        }
    }
}
```

Register the queue as a singleton and the worker with `AddHostedService<OrderEventWorker>()`. The old event source now calls `await queue.EnqueueAsync(evt, ct)`. If an event-style API (`event EventHandler`) must remain, the handler should be `async void` only as a thin wrapper that `try`/`catch`es, **logs** and enqueues. A catch-all is acceptable only at this top-level boundary, and it must log. Catch specific exceptions elsewhere.

## Verification

1. **Static gates**: enable the analyzers in `Directory.Build.props` (`<AnalysisLevel>latest-recommended</AnalysisLevel>`, `<TreatWarningsAsErrors>true</TreatWarningsAsErrors>`, `<Nullable>enable</Nullable>`) and add Microsoft.VisualStudio.Threading.Analyzers. VSTHRD002 (sync wait), VSTHRD100 (`async void`) and VSTHRD110 (unobserved task), plus CA2016 (forward `CancellationToken`) and CA2000, make regressions fail the build. Also add a grep-based CI check for `new HttpClient(`.
2. **Integration tests** with `WebApplicationFactory<Program>` and a stub downstream (WireMock.Net, or a fake `HttpMessageHandler` injected via `ConfigureTestServices` / `ConfigurePrimaryHttpMessageHandler`):
   - **Cancellation test**: the downstream delays for 30 s. Call the endpoint with a client token cancelled after 100 ms, then assert that the stub handler observed `ct.IsCancellationRequested` within about 1 s.
   - **Background error test**: the handler throws. Assert that an error was logged (`FakeLogger` from Microsoft.Extensions.Diagnostics.Testing), that the worker continues to process the next event, and that the process isn't torn down.
   - **Concurrency test**: 500 parallel requests with a downstream delay of 200 ms. They should complete in roughly `500 / MaxConnectionsPerServer × 200 ms` with no `SocketException`. The old code should fail or time out under the same test.
3. **Load test** (k6, NBomber or bombardier) at production-like RPS, before and after, with `dotnet-counters monitor -n Api --counters System.Runtime,System.Net.Http`:
   - `ThreadPool Queue Length` near 0 and `ThreadPool Thread Count` flat (before: rising).
   - `System.Net.Http` `current-connections` stable and bounded; OS socket count (`ss -s` / `netstat -an | find "TIME_WAIT"`) no longer climbing.
   - p99 latency within the SLO at the target load, with CPU rising in proportion to throughput rather than staying idle.
4. If starvation persists, take a `dotnet-dump` and run `clrstack -all` to look for remaining blocked `Task.Wait` / `ManualResetEventSlim.Wait` frames.

## Trade-offs and uncertainty

- Going async through the whole call chain touches many signatures, so the change is large but mechanical. Use the analyzers to find every site, and migrate layer by layer, leaves first.
- `MaxConnectionsPerServer` and the channel capacity are backpressure knobs. Too low adds queueing latency and too high overloads the downstream. Set them from the downstream's capacity and load-test results.
- Moving work to a background queue changes semantics: the HTTP response no longer waits for the handler, and in-memory queued events are lost on a crash. If the events must not be lost, use a durable outbox or message broker instead of an in-memory `Channel`.
- The exact `SocketException` text differs by OS. The diagnosis assumes the per-request `HttpClient` is the main source of sockets. Confirm this with connection counters before and after.
