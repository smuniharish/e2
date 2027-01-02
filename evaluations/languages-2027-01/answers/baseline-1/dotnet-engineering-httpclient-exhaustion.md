# ASP.NET Core 8: HttpClient socket exhaustion and async defects

## Diagnosis

1. **`new HttpClient()` per request in a `using` block.** Disposing the client closes its handler, and every outbound connection is left in `TIME_WAIT` for up to about 240 s (Windows default). Under load, ephemeral ports run out, and you get `SocketException: Only one usage of each socket address... / Address already in use`. Connection reuse and keep-alive are lost too, so each call pays for a fresh TCP + TLS handshake.
2. **`.Result` on async calls (sync-over-async).** Each blocked request holds a thread-pool thread while it waits for I/O, and the I/O continuation also needs a thread-pool thread to finish. The pool grows by only about 1–2 threads per second past its minimum, so requests queue up. Latency climbs, then requests time out. That is thread-pool starvation. ASP.NET Core has no `SynchronizationContext`, so the symptom is starvation rather than a deadlock; a classic deadlock can still occur in any UI or legacy-context caller.
3. **`async void` event handler with `catch (Exception) {}`.** `async void` can't be awaited, so callers can't tell when it finishes or whether it failed. Without the catch, an exception would crash the process. With the empty catch, every failure is silently lost, including the symptoms above.
4. **No `CancellationToken`.** When clients disconnect or time out, the server keeps doing work and holding connections and threads. That adds load exactly when the system is overloaded.

## Fixes

### 1. Use `IHttpClientFactory` with a typed client

```csharp
// Program.cs
builder.Services.AddHttpClient<PricingClient>(c =>
{
    c.BaseAddress = new Uri(builder.Configuration["Pricing:BaseUrl"]!);
    c.Timeout = TimeSpan.FromSeconds(10);
})
.ConfigurePrimaryHttpMessageHandler(() => new SocketsHttpHandler
{
    PooledConnectionLifetime = TimeSpan.FromMinutes(2), // pick up DNS changes
    MaxConnectionsPerServer = 100
})
.AddStandardResilienceHandler(); // Microsoft.Extensions.Http.Resilience: timeout, retry, circuit breaker
```

```csharp
public sealed class PricingClient(HttpClient http, ILogger<PricingClient> log)
{
    public async Task<Price?> GetPriceAsync(string sku, CancellationToken ct)
    {
        using var resp = await http.GetAsync($"prices/{Uri.EscapeDataString(sku)}", ct);
        if (resp.StatusCode == HttpStatusCode.NotFound) return null;
        resp.EnsureSuccessStatusCode();
        return await resp.Content.ReadFromJsonAsync<Price>(ct);
    }
}
```

The factory pools and recycles handlers, so don't dispose the injected `HttpClient` yourself (disposing it is harmless, but unnecessary). Dispose the `HttpResponseMessage` (`using var resp`). The alternative, a single `static readonly HttpClient` with `SocketsHttpHandler { PooledConnectionLifetime = ... }`, works as well. The factory adds DI, logging and resilience hooks.

### 2. Make the call chain async all the way down

```csharp
// before
public IActionResult Get(string sku) => Ok(_svc.GetPriceAsync(sku).Result);

// after
[HttpGet("{sku}")]
public async Task<ActionResult<Price>> Get(string sku, CancellationToken ct)
{
    var price = await _pricing.GetPriceAsync(sku, ct);
    return price is null ? NotFound() : Ok(price);
}
```

Remove every `.Result`, `.Wait()` and `GetAwaiter().GetResult()` on request paths. If a synchronous interface forces it (a legacy filter, a constructor), change the interface to async, or move the async work into an `IHostedService` or a factory method. Don't "fix" starvation by raising `ThreadPool.SetMinThreads`. That only hides the problem and can be a short-term mitigation at most.

### 3. Replace the `async void` handler

If the event signature is fixed (`EventHandler`), keep a thin `async void` shim that **catches and logs**, and delegate to an awaitable, testable method:

```csharp
private async void OnOrderPlaced(object? sender, OrderPlacedEventArgs e)
{
    try
    {
        await HandleOrderPlacedAsync(e, _lifetime.ApplicationStopping);
    }
    catch (OperationCanceledException) when (_lifetime.ApplicationStopping.IsCancellationRequested)
    {
        // shutting down; expected
    }
    catch (Exception ex)
    {
        _log.LogError(ex, "Failed handling OrderPlaced {OrderId}", e.OrderId);
        // optionally: metrics counter, dead-letter, retry queue
    }
}

internal async Task HandleOrderPlacedAsync(OrderPlacedEventArgs e, CancellationToken ct) { ... }
```

The better design: don't run background work from events at all. Push the item to a `Channel<T>` and process it in a `BackgroundService`. Then work is awaited, bounded, logged, drained on shutdown and cancellable:

```csharp
public sealed class OrderWorker(Channel<OrderPlaced> ch, IServiceScopeFactory scopes, ILogger<OrderWorker> log)
    : BackgroundService
{
    protected override async Task ExecuteAsync(CancellationToken stoppingToken)
    {
        await foreach (var msg in ch.Reader.ReadAllAsync(stoppingToken))
        {
            try
            {
                await using var scope = scopes.CreateAsyncScope();
                await scope.ServiceProvider.GetRequiredService<OrderHandler>().HandleAsync(msg, stoppingToken);
            }
            catch (Exception ex) when (ex is not OperationCanceledException)
            {
                log.LogError(ex, "Order {Id} failed", msg.Id);
            }
        }
    }
}
```

Use `Channel.CreateBounded<T>(capacity)` for backpressure. Also note that resolving scoped services (such as a `DbContext`) inside a fire-and-forget handler that outlives the request causes `ObjectDisposedException`. The scope factory avoids that.

### 4. Pass `CancellationToken` everywhere

Accept `CancellationToken ct` in controller actions or minimal API handlers; it binds to `HttpContext.RequestAborted`. Pass it through services, `HttpClient`, EF Core (`ToListAsync(ct)`) and `Task.Delay`. Enable the CA2016 analyzer ("Forward the CancellationToken parameter") as a warning-as-error.

## Verification

- **Analyzers:** turn on `Microsoft.VisualStudio.Threading.Analyzers` (VSTHRD002 for sync waits, VSTHRD100 for async void, VSTHRD103) and CA2016 / CA2000 with `TreatWarningsAsErrors` for these IDs. The build proves none of the patterns remain.
- **Unit tests:**
  - `PricingClient` with a fake `HttpMessageHandler`: on success, on 404 → `null`, and on 500 → throws. A cancelled token → `TaskCanceledException`.
  - The event handler: `HandleOrderPlacedAsync` throws, then assert that the logger received an `Error` entry (a fake logger) and the process didn't crash.
- **Integration test** with `WebApplicationFactory<Program>`: fire 500 concurrent requests against a stubbed downstream (WireMock.Net) that adds 200 ms of latency. Assert all succeed and that `ThreadPool.PendingWorkItemCount` / `ThreadCount` stay bounded.
- **Load test** (k6/NBomber/bombardier), before and after:
  - `netstat -ano | find "TIME_WAIT" /c` (Windows) or `ss -s` (Linux): TIME_WAIT should stay flat.
  - `dotnet-counters monitor -n <app> System.Runtime System.Net.Http`: `threadpool-queue-length` near 0, `threadpool-thread-count` stable, `current-requests`/`http11-connections` bounded, no rise in `requests-failed`.
  - No `SocketException` in the logs, and p99 latency stable at the target RPS.
- **Cancellation test:** start a request against a slow stub, abort the client, and assert the downstream call was cancelled (the stub sees the connection closed, or a log entry or counter shows it).

## Trade-offs and uncertainty

- `PooledConnectionLifetime` trades a small reconnect cost for picking up DNS changes. Around 2–5 minutes is typical.
- Retries from the standard resilience handler can amplify load on a struggling dependency. Tune them, or turn them off for non-idempotent POSTs.
- A `Channel`-based worker loses queued work if the process crashes. For must-not-lose events, use a durable queue (Service Bus, an outbox table).
- The async conversion ripples through call sites, so the change is large but mechanical. Do it one layer at a time, with the analyzers guiding you.
- I assumed the downstream is a single host and the events are in-process .NET events. The numbers (`MaxConnectionsPerServer`, timeouts) need tuning from measurements.
