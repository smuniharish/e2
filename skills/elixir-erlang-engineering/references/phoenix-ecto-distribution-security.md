# Phoenix, Ecto, distribution and security

Use this reference for Phoenix and LiveView pitfalls, Ecto queries and transactions, releases and shutdown, clustering and distribution, hot code loading, telemetry and BEAM-specific security. Security guidance follows the Erlang Ecosystem Foundation (EEF) Security Working Group's secure coding and deployment hardening guidelines and the OTP documentation.

## Phoenix

- Each HTTP request and each channel or LiveView runs in its own process; a crash affects only that request or connection.
- Keep controllers and LiveViews thin; put domain logic in contexts (plain modules) that can be tested without HTTP.
- Validate input with Ecto changesets at the boundary; never pass raw params into queries, atoms or `apply/3`.
- Configure body size limits in `Plug.Parsers` (`length:`) and timeouts at the endpoint and proxy.
- LiveView holds state per connected client on the server. Large assigns multiply by the number of connections; use streams (`stream/3`) for large collections, `temporary_assigns`, and keep only identifiers where possible.
- LiveView `handle_event` params come from the browser and are untrusted, including hidden fields and `phx-value-*`; re-authorise every action server-side.
- Use the generated CSRF protection, secure session cookies, and `put_secure_browser_headers`; keep `check_origin` enabled for sockets.

## Ecto

```elixir
def transfer(from_id, to_id, amount) do
  Ecto.Multi.new()
  |> Ecto.Multi.run(:accounts, fn repo, _ -> lock_accounts(repo, [from_id, to_id]) end)
  |> Ecto.Multi.run(:debit, fn repo, %{accounts: a} -> debit(repo, a[from_id], amount) end)
  |> Ecto.Multi.run(:credit, fn repo, %{accounts: a} -> credit(repo, a[to_id], amount) end)
  |> Repo.transaction(timeout: 5_000)
end

# Lock rows in a fixed (id) order so two opposite transfers cannot deadlock.
defp lock_accounts(repo, ids) do
  ids = Enum.uniq(ids)
  query = from a in Account, where: a.id in ^ids, order_by: a.id, lock: "FOR UPDATE"
  accounts = Map.new(repo.all(query), &{&1.id, &1})

  if map_size(accounts) == length(ids), do: {:ok, accounts}, else: {:error, :not_found}
end
```
- Queries built with the query DSL and `^` pinning are parameterised. `fragment/1` with interpolated strings and `Ecto.Adapters.SQL.query/3` with string concatenation are SQL injection risks.
- Avoid N+1 queries: `preload` with joins or separate queries; check logs or telemetry for repeated statements.
- Keep transactions short; never call external HTTP services inside a transaction, because it holds a pooled connection and database locks.
- Pool size (`pool_size`) multiplied by node count must fit the database connection limit; queue time in Ecto telemetry (`queue_time`) reveals pool exhaustion.
- Migrations: separate schema changes from data backfills; make long-running index builds concurrent where the database supports it (`@disable_ddl_transaction`, `concurrently: true` in PostgreSQL). See `postgresql-engineering`.
- Use `Repo.insert_all` and `on_conflict` for idempotent bulk writes.

## Releases and shutdown

- `mix release` builds a self-contained release with ERTS; configure runtime values in `config/runtime.exs` from environment variables or a secret store, not in compile-time config.
- The release handles SIGTERM by stopping applications in reverse start order; give processes that need to drain (HTTP endpoints, Broadway pipelines) a shutdown budget that fits inside the orchestrator's termination grace period.
- Health checks: liveness should not depend on external systems; readiness can reflect database connectivity and warm caches.
- Set `RELEASE_COOKIE` (or the cookie file) from a secret, never commit it; generate distinct cookies per environment.

## Distribution and clustering

| Question | Guidance |
|---|---|
| Do nodes need distribution? | Only for shared process registries, PubSub across nodes, or distributed Erlang features. Many web apps scale statelessly behind a load balancer with a database or Redis instead. |
| Discovery | `libcluster` strategies (DNS, Kubernetes, gossip) or static config; know what membership changes trigger. |
| Transport security | Erlang distribution is unencrypted and unauthenticated beyond the cookie by default; use TLS distribution (`-proto_dist inet_tls`) between hosts and private networks only. |
| EPMD | Listens on port 4369; never expose it or distribution ports to the internet; pin distribution to a port range and firewall it. |
| Cluster size | Default distribution is a full mesh; each node connects to every other, which limits practical cluster size. Consider `-connect_all false` or hidden nodes for large or tooling connections. |

Pitfalls:
- Any node with the cookie can run arbitrary code on every other node (`:rpc.call`, spawn). The cookie is a full-privilege credential.
- Netsplits: `:global` registrations and singletons may resolve conflicts by killing one side's process; Phoenix PubSub and Presence tolerate partitions with eventual convergence; Horde and similar libraries trade consistency for availability. Decide behaviour under partition explicitly (see `distributed-systems`).
- Large messages between nodes block the distribution channel and delay heartbeats (`net_ticktime`), causing false disconnects; send references or stream data instead.
- `:rpc.call` without timeouts blocks callers when a node is slow; use `:erpc` with explicit timeouts.
- Mnesia across nodes needs a documented partition recovery procedure; many teams use an external database instead.

## Hot code loading

- The BEAM can hold two versions of a module (current and old); loading a third purges the oldest and kills processes still running it.
- Release upgrades with appups and relups require `code_change/3` implementations, tested upgrade and downgrade paths, and careful state migration. Most teams use rolling restarts instead; choose hot upgrades only for a documented need such as long-lived connections that cannot be dropped, and test them in staging with production-like state.
- In development, recompiling in IEx (`recompile/0`) is hot loading too; state in running processes keeps its old shape.

## Observability with telemetry

```elixir
:telemetry.span([:inventory, :reserve], %{sku: sku}, fn ->
  result = do_reserve(sku, qty)
  {result, %{sku: sku, outcome: elem(result, 0)}}
end)
```
- Libraries (Phoenix, Ecto, Finch, Oban, Broadway) emit `:telemetry` events; attach handlers once at startup and keep them fast, because handlers run in the emitting process.
- Convert events to metrics with `Telemetry.Metrics` and a reporter (Prometheus, StatsD, OpenTelemetry); add VM metrics (`telemetry_poller`) for memory, run queues and process counts.
- OpenTelemetry for Erlang and Elixir provides tracing across processes when context is propagated explicitly into tasks.
- Logger metadata (`Logger.metadata(request_id: id)`) is per process; propagate it to spawned tasks. Redact personal data and secrets.

## Security checklist (BEAM-specific)

| Risk | Rule |
|---|---|
| Atom exhaustion | Never call `String.to_atom/1`, `List.to_atom/1`, `:erlang.binary_to_atom/2` or `Module.concat/1` on input; map through a whitelist. `String.to_existing_atom/1` avoids creation but still exposes internal atoms and raises on unknown input. |
| Unsafe deserialisation | `:erlang.binary_to_term/1` on untrusted data can create atoms and functions. `[:safe]` prevents new atoms and external function references but still decodes anonymous functions, which Elixir can invoke through `Enumerable`. Use `Plug.Crypto.non_executable_binary_to_term/2` or a non-executable format such as JSON. |
| Code evaluation | Never `Code.eval_string/3`, `:erl_eval` or `apply/3` with user-controlled module or function names. |
| Resource exhaustion | Bound request bodies, mailboxes, concurrency and file uploads; set `max_heap_size` for processes parsing untrusted data where suitable. |
| Distribution | Cookie as secret, TLS distribution, private networks, no exposed EPMD. |
| SSH and remote shells | OTP 29 no longer enables ssh shell, exec and SFTP by default; enable only what is needed and require key authentication. |
| Dependencies | `mix hex.audit`, `mix deps.audit`, reviewed `mix.lock` changes; see `dependency-engineering`. |
| Phoenix app security | `mix sobelow` in CI, triage findings, and apply `web-application-security`. |
