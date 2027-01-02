# ASP.NET Core 8: HttpClient socket exhaustion and async defects

## Diagnosis

1. **`new HttpClient()` per request in `using`.** Disposing the client closes its connection, and the socket sits in TIME_WAIT (about 240 s on Windows). At high request rates the ephemeral ports run out, which gives `SocketException: Only one usage of each socket address… is normally permitted`. You also pay a new TCP/TLS handshake on every call.
2. **`.Result` / `.Wait()` on async calls (sync-over-async).** Each blocked request holds a thread-pool thread while the I/O is pending. The thread pool injects new threads slowly (roughly one or two per second once past the minimum), so under load requests queue up. That is thread-pool starvation: latency spikes, and health checks and Kestrel time out. ASP.NET Core has no sync context, so this doesn't deadlock the way classic ASP.NET did, but it does starve.
3. **`async void` event handler with `catch (Exception) {}`.** `async void` can't be awaited or observed. An exception that escapes the catch crashes the process, and the empty catch hides every failure, so outages go silent.
4. **No `CancellationToken`.** When clients disconnect or time out, the server keeps doing the downstream work, which makes overload worse.

## Fix

### 1. `IHttpClientFactory` with a typed client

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
.AddStandardResilienceHandler(); // Microsoft.Extensions.Http.Resilience: retry, circuit breaker, timeouts
```

The factory pools and recycles handlers, so connections are reused and DNS stays fresh. A single `static readonly HttpClient` with a `SocketsHttpHandler` and `PooledConnectionLifetime` also works; the factory adds DI, configuration and resilience.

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

Dispose the **response**; leave the client alone.

### 2. Async all the way, with cancellation

```csharp
app.MapGet("/quotes/{sku}", async (string sku, PricingClient pricing, CancellationToken ct) =>
{
    var price = await pricing.GetPriceAsync(sku, ct);
    return price is null ? Results.NotFound() : Results.Ok(price);
});
```

Minimal APIs bind `CancellationToken` to `HttpContext.RequestAborted`; MVC actions accept it as a parameter too. Remove every `.Result`, `.Wait()` and `GetAwaiter().GetResult()` on request paths. Pass `ct` through the services, EF Core (`ToListAsync(ct)`) and `HttpClient` calls. If a sync interface forces blocking, change the interface to be async. Don't wrap blocking calls in `Task.Run`, which only moves the blocking to another thread.

### 3. Replace the `async void` handler

If it's a UI-style event you can't change, keep `async void` but make it total: catch, log and never rethrow.

```csharp
private async void OnOrderPlaced(object? sender, OrderPlacedEventArgs e)
{
    try
    {
        await _processor.HandleAsync(e.Order, _lifetime.ApplicationStopping);
    }
    catch (OperationCanceledException) when (_lifetime.ApplicationStopping.IsCancellationRequested) { }
    catch (Exception ex)
    {
        _log.LogError(ex, "Failed to process order {OrderId}", e.Order.Id);
        _metrics.OrderProcessingFailed.Add(1);
    }
}
```

**Better:** don't do fire-and-forget work from events in a web app at all. Push the work onto a bounded `Channel<T>` and process it in a `BackgroundService`. That gives backpressure, awaited work, graceful shutdown and visible failures:

```csharp
builder.Services.AddSingleton(Channel.CreateBounded<Order>(new BoundedChannelOptions(1000)
    { FullMode = BoundedChannelFullMode.Wait }));
builder.Services.AddHostedService<OrderWorker>();

public sealed class OrderWorker(Channel<Order> ch, IServiceScopeFactory scopes, ILogger<OrderWorker> log)
    : BackgroundService
{
    protected override async Task ExecuteAsync(CancellationToken stop)
    {
        await foreach (var order in ch.Reader.ReadAllAsync(stop))
        {
            try
            {
                await using var scope = scopes.CreateAsyncScope();
                await scope.ServiceProvider.GetRequiredService<OrderProcessor>().HandleAsync(order, stop);
            }
            catch (Exception ex) when (ex is not OperationCanceledException)
            {
                log.LogError(ex, "Order {OrderId} failed", order.Id);
            }
        }
    }
}
```

The event handler then becomes a synchronous `ch.Writer.TryWrite(e.Order)`, or `await WriteAsync(..., ct)` from an async context. For durability across restarts, use a real queue (Service Bus, SQS and so on) instead of an in-memory channel.

## Verification

- **Analyzers**, with the relevant rules set to error in `.editorconfig`:
  - Microsoft.VisualStudio.Threading.Analyzers: VSTHRD002 (sync wait), VSTHRD100 (async void), VSTHRD200.
  - CA2016 (forward the CancellationToken) and CA2000.
  - Meziantou.Analyzer (MA0040, MA0045).
  - A banned-API analyzer (`BannedSymbols.txt`) listing `HttpClient` constructors outside composition roots, plus `Task.Result` and `Task.Wait`.
- **Unit tests**:
  - Resolve `PricingClient` twice from the service provider and assert the handler is pooled (or use a fake `HttpMessageHandler` and assert behaviour).
  - Pass an already-cancelled token and assert `OperationCanceledException` with no outbound call.
  - Make the handler throw and assert an error is logged (with a `FakeLogger` from Microsoft.Extensions.Diagnostics.Testing) and the process stays up.
- **Integration test** with `WebApplicationFactory`: cancel the client request mid-flight and assert the downstream fake observed the cancellation.
- **Load test** (k6, NBomber or bombardier) before and after at the same RPS. Watch:
  - `netstat -ano | find /c "TIME_WAIT"` (or `ss -s`): stays flat after the fix.
  - `dotnet-counters monitor System.Runtime`: `threadpool-queue-length` near 0, `threadpool-thread-count` stable.
  - `System.Net.Http` counters: `current-requests` and connection counts bounded.
  - p99 latency and error rate; zero `SocketException`s.
- `dotnet-stack` or `dotnet-dump analyze` (`clrstack -all`) during load before the fix shows many threads blocked in `Task.Wait`. After the fix they should be gone.

## Trade-offs and uncertainty

- `PooledConnectionLifetime` trades a little connection churn for DNS correctness. Two to five minutes is typical.
- Resilience retries must only apply to idempotent calls, or you risk duplicate side effects. Configure `ShouldHandle` accordingly.
- Raising `ThreadPool.SetMinThreads` hides starvation; it doesn't fix it. Use it only as a temporary mitigation.
- Moving work to a `BackgroundService` changes the semantics: processing becomes asynchronous relative to the request, and an in-memory channel loses queued work on crash. Confirm that's acceptable.
- I've assumed the event source is in-process. If the handler is a framework callback that already has an async alternative, use that instead.
