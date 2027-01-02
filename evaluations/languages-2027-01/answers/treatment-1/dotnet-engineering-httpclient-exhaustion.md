# Fixing HttpClient exhaustion and async defects in the ASP.NET Core 8 API

## Diagnosis

The two production symptoms come from separate defects that amplify each other:

| Defect | Mechanism | Symptom |
|---|---|---|
| `using var client = new HttpClient()` per request | Each instance owns its own `SocketsHttpHandler` and connection pool. Disposing it closes the socket, which then sits in `TIME_WAIT` (about 60–240 s depending on OS). At a few hundred requests per second the ephemeral port range runs out. | `SocketException: Only one usage of each socket address…` / "address already in use", and a new TCP+TLS handshake on every call (latency). |
| `.Result` / `.Wait()` on async calls | Each blocked request holds a thread-pool thread while the I/O completion it waits for also needs a pool thread. The pool only adds threads gradually (about 1–2 per second beyond the minimum). | Thread-pool starvation: CPU is low, latency climbs to seconds, and queue length rises. The slower new-connection-per-request calls make each block last longer. |
| `async void` handler with `catch (Exception) {}` | `async void` can't be awaited or observed. Without the catch, an exception crashes the process. With the empty catch, failures vanish completely, with no log, metric or retry. It can also run after the request scope is disposed (`ObjectDisposedException` on a scoped `DbContext`, which is then swallowed). | Silent data loss. It's hard to prove anything happened. |
| No `CancellationToken` | When a client disconnects or times out, downstream calls keep running. Under overload, work for abandoned requests competes with live requests. | Makes the overload worse. Graceful shutdown can't stop in-flight work. |

Confirm with evidence before and after the fix. Run `dotnet-counters monitor -n <App> --counters System.Runtime,System.Net.Http` and watch `ThreadPool Queue Length`, `ThreadPool Thread Count`, `current-requests` and `http-connections-opened/closed`. Use `netstat -an | find "TIME_WAIT" /c` (or `ss -s` on Linux) to see socket counts. A `dotnet-dump analyze` → `clrstack -all` will show many threads in `Task.Wait`/`ManualResetEventSlim.Wait`.

## Fix 1: `IHttpClientFactory` with a typed client

```csharp
builder.Services.AddHttpClient<PricingClient>(c =>
{
    c.BaseAddress = new Uri(builder.Configuration["Pricing:BaseUrl"]!);
    c.Timeout = TimeSpan.FromSeconds(10);          // backstop; per-call tokens are primary
})
.ConfigurePrimaryHttpMessageHandler(() => new SocketsHttpHandler
{
    PooledConnectionLifetime = TimeSpan.FromMinutes(2), // picks up DNS changes
    MaxConnectionsPerServer = 100
})
.AddStandardResilienceHandler();                    // Microsoft.Extensions.Http.Resilience: retry, breaker, timeouts
```

```csharp
public sealed class PricingClient(HttpClient http)
{
    public async Task<Price> GetAsync(string sku, CancellationToken ct)
    {
        using var resp = await http.GetAsync($"prices/{Uri.EscapeDataString(sku)}", ct);
        resp.EnsureSuccessStatusCode();
        return await resp.Content.ReadFromJsonAsync<Price>(ct)
               ?? throw new InvalidOperationException($"Empty price for {sku}");
    }
}
```

The factory pools and rotates the handlers, so connections are reused and DNS stays fresh. The `HttpClient` instances it hands out are cheap and are not disposed by callers. The alternative is a single static `HttpClient` with `PooledConnectionLifetime` set, which is fine too, but the factory integrates with DI, logging and resilience. Check the retry policy for non-idempotent calls (POST) before enabling retries on them.

## Fix 2: async all the way, with the request token

```csharp
app.MapGet("/quotes/{sku}", async (string sku, PricingClient pricing, CancellationToken ct) =>
{
    var price = await pricing.GetAsync(sku, ct);   // was pricing.GetAsync(sku).Result
    return Results.Ok(price);
});
```

In controllers, add `CancellationToken cancellationToken` as an action parameter; it binds to `HttpContext.RequestAborted`. Pass the token to *every* awaited call: HTTP, EF Core (`ToListAsync(ct)`, `SaveChangesAsync(ct)`) and `Task.Delay`. Remove every `.Result`, `.Wait()` and `GetAwaiter().GetResult()` on incomplete tasks, converting each caller chain to `async Task`. Don't raise `ThreadPool.SetMinThreads` as the fix. It only hides the problem. If some synchronous interface truly can't change, isolate it and document the blocking as a known limitation.

## Fix 3: replace the `async void` handler with an observed background pipeline

If the event originates in request code (for example "order placed, send notification"), hand the work to a bounded channel consumed by a hosted service. It then runs outside the request scope, with its own DI scope, logging and shutdown handling:

```csharp
builder.Services.AddSingleton(Channel.CreateBounded<OrderPlaced>(
    new BoundedChannelOptions(1_000) { FullMode = BoundedChannelFullMode.Wait }));
builder.Services.AddHostedService<OrderPlacedWorker>();

public sealed class OrderPlacedWorker(
    Channel<OrderPlaced> channel, IServiceScopeFactory scopes, ILogger<OrderPlacedWorker> log)
    : BackgroundService
{
    protected override async Task ExecuteAsync(CancellationToken stoppingToken)
    {
        await foreach (var evt in channel.Reader.ReadAllAsync(stoppingToken))
        {
            try
            {
                await using var scope = scopes.CreateAsyncScope();
                var handler = scope.ServiceProvider.GetRequiredService<IOrderPlacedHandler>();
                await handler.HandleAsync(evt, stoppingToken);
            }
            catch (OperationCanceledException) when (stoppingToken.IsCancellationRequested)
            {
                break;                                  // shutdown, not a failure
            }
            catch (Exception ex)
            {
                log.LogError(ex, "Handling OrderPlaced {OrderId} failed", evt.OrderId);
                // dead-letter / retry policy goes here; never silently drop
            }
        }
    }
}
```

The producer calls `await channel.Writer.WriteAsync(evt, ct)`. If the handler has to stay an event handler (a framework callback with a `void` signature), keep `async void` only as a thin shim: `try { await HandleAsync(e, _stopping.Token); } catch (Exception ex) { _log.LogError(ex, ...); }`. Log and count the failures, and never leave the catch empty. If the work must survive restarts, a channel isn't durable, so use an outbox or queue.

## Verification

- **Static:** enable `<Nullable>enable</Nullable>`, `<TreatWarningsAsErrors>true</TreatWarningsAsErrors>` and the analyzers. Add rules that catch regressions: CA2016 (forward the CancellationToken), CA2000 (dispose objects), and VSTHRD002 (sync-over-async), VSTHRD100 (`async void`) and VSTHRD110 from Microsoft.VisualStudio.Threading.Analyzers. Add a build-time ban on `new HttpClient(` outside composition code (the BannedApiAnalyzers `BannedSymbols.txt`).
- **Integration tests** with `WebApplicationFactory<Program>`:
  - Replace the pricing client's primary handler with a stub that delays 5 s. Cancel the request after 100 ms and assert that the stub observed `ct.IsCancellationRequested`.
  - Stub the handler to throw, publish an event, and assert the error was logged (with a fake logger) and the worker keeps processing the next event.
  - Fire 500 parallel requests at a stub handler that counts connections created. With the factory, the count stays at or below `MaxConnectionsPerServer` instead of 500.
- **Load test** (k6 or bombardier) against a staging instance with a real, slow downstream, before and after the fix, at the same RPS. Pass criteria: thread-pool queue length stays near zero, thread count stays flat, no `SocketException`, `TIME_WAIT` count stays bounded, and p99 is within the SLO. Record these numbers. Don't claim the fix works without them.

## Trade-offs and uncertainty

- The resilience handler adds retries, which multiply downstream load. Tune the attempt count and timeouts to the downstream's capacity, and disable retries for non-idempotent operations.
- A bounded channel applies backpressure to request threads when it fills (`FullMode.Wait`). Dropping work or returning 503 instead is a product decision.
- .NET 8 reached end of support in November 2026, so as of now it no longer gets security patches. Plan the move to .NET 10 LTS alongside this work. The fixes above apply unchanged.
- I haven't seen the actual event source. If it's a library callback that can't be rewritten, the logged shim is the minimum fix.
