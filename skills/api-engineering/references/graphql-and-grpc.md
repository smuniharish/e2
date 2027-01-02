# GraphQL and gRPC

Load this reference when designing, evolving, securing or testing a GraphQL API, a gRPC service or the Protocol Buffers schemas behind it. It complements [HTTP API conventions](http-api-conventions.md) and [Versioning and compatibility](versioning-and-compatibility.md). Check the specification and runtime versions you actually use: GraphQL publishes dated specification editions, and gRPC behaviour (deadline propagation, retry support, load-balancing policies) differs between language implementations.

## 1. Choosing between them

| Need | Better fit |
| --- | --- |
| Many client shapes reading overlapping graphs of data; clients choose fields | GraphQL |
| Service-to-service calls with strict contracts, streaming and low overhead | gRPC |
| Public, cache-friendly resources for unknown clients | HTTP resource API |

One system can use several: gRPC between services, GraphQL or HTTP at the edge. Do not expose internal gRPC messages unchanged as a public contract.

## 2. GraphQL schema design and evolution

- Model the schema on client use cases and domain language, not on database tables.
- Fields are nullable by default. Make an output field non-null only when it cannot fail independently: an error in a non-null field nulls its parent, and the null propagates upwards until a nullable field absorbs it, which can blank a large part of the response.
- Take mutation arguments as a single input type and return a payload type, so both can grow without breaking clients. Use `@oneOf` input objects where exactly one of several inputs must be supplied, if your server supports them.
- Evolve without URL or schema versions: add types and fields, mark replacements with `@deprecated(reason: ...)` (valid on fields, arguments, input fields and enum values), measure use of deprecated elements per client, and remove only when use reaches zero or the announced sunset passes.

**Breaking changes** (block in CI unless deliberately approved):

| Change | Why it breaks |
| --- | --- |
| Remove or rename a type, field, argument, enum value or directive | Existing documents fail validation |
| Change a field's type, or make a non-null output field nullable | Clients receive values or nulls they do not handle |
| Add a required argument or required input field without a default, or make an optional one required | Existing requests become invalid |
| Remove a type from a union or an interface implementation | Fragments on it stop matching |

Usually safe but review: adding an enum value or a union member to an output type (clients with exhaustive handling can fail), and making an output field non-null (safe for clients, but it tightens the server's obligation).

## 3. Pagination

- Paginate every list field that can grow. Prefer cursor-based connections: `edges { cursor node }` plus `pageInfo { hasNextPage endCursor }` (and the backward equivalents when needed), with `first`/`after` arguments.
- Keep cursors opaque (for example encoded keyset values); clients must not construct them. Keyset cursors avoid the skipped and duplicated rows and the deep-offset cost of offset pagination.
- Cap `first` on the server, reject larger requests with a clear error, and add `totalCount` only when it is cheap or explicitly needed.

## 4. Resolver performance: N+1 and batching

- A list of N parents each resolving a child field independently produces N extra backend calls. Batch them: collect keys requested during one execution tick and issue one bulk fetch (the DataLoader pattern), returning results in key order with a per-key error or null for misses.
- Scope batching caches to a single request; a cache shared across requests can leak data between users and serve stale values.
- Trace resolver timings per field so new N+1 patterns show up in monitoring, not only in reviews.
- For HTTP caching, allow queries over GET with persisted or trusted document identifiers so CDNs can cache by URL; keep mutations on POST.

## 5. Query cost, depth and abuse limits

GraphQL lets one request ask for an arbitrarily large tree, so request counts alone do not bound load.

- Enforce a maximum depth, with a tighter limit where lists nest inside lists.
- Limit breadth: total fields, aliases per field, root fields and operations per batched request.
- Compute a cost before execution from static weights per field, multiplied by requested page sizes for lists, and reject documents above the limit. Charge actual cost against a per-client budget so rate limits reflect work, not request count.
- Apply timeouts on execution and on each resolver's backend calls.
- Treat disabling introspection in production as reducing discoverability only; it is not an access control. Also turn off field-name suggestions in error messages if schema confidentiality matters.

## 6. Trusted (persisted) documents

For first-party clients, register the exact operations at build time and let clients send only an identifier (typically a hash). The server executes only registered documents, which removes arbitrary-query abuse and enables GET caching. Third-party or public APIs cannot use a strict allowlist and need the cost limits above. "Automatic" persisted queries that register any document on first sight are a bandwidth optimisation, not a security control.

## 7. GraphQL errors

- The response has `data` and `errors`; each error has a required `message`, optional `locations`, and a `path` when it relates to a field. Put machine-readable detail (a stable code, retryability) in `extensions`, not in new top-level keys.
- Partial success is normal: a response can contain data and errors together. Clients must check both.
- Model expected domain outcomes (validation failure, not found, conflict) as typed results in the schema, for example a union of success and error types or a payload with a `userErrors` list, and reserve `errors` for unexpected failures.
- Mask internal exceptions in production: return a generic message with a correlation id and log the detail server-side.

## 8. GraphQL authorisation

- Authenticate before execution and pass the authenticated principal in the request context.
- Enforce authorisation in the domain or business layer that resolvers call, so GraphQL, REST and batch jobs share one policy. Check it per object and field, because any field is reachable through many paths in the graph.
- Check authorisation on every node returned by list, connection and node-lookup fields, not only on the entry point, and apply tenant filters inside the batch loaders.
- Test with a low-privilege principal that requests restricted fields through several paths, including aliases and fragments.

## 9. Protocol Buffers schema rules

- Never change or reuse a field number. When deleting a field, add both its number and its name to `reserved` so neither is reused (names matter for JSON and text formats).
- Do not change a field's type, move an existing field into a `oneof`, add `required` fields, change default values or turn a `repeated` field into a scalar.
- The first enum value must be zero and should be an `_UNSPECIFIED` value; reserve removed enum numbers and names.
- Field numbers 19000 to 19999 are reserved for the implementation. Give numbers 1 to 15 (one-byte tags) to frequently set fields.
- In proto3, plain scalar fields have implicit presence: zero and unset are indistinguishable. Mark a scalar `optional` when the difference matters (partial updates, "set to zero"). Editions default to explicit presence.
- Adding a field or enum value is wire-compatible but can still break application code (exhaustive switches, validation that rejects unknown values). Treat it as a reviewed change.
- Prefer a new enum or message over a `bool` that may later need a third state, and keep separate messages for RPC contracts and for storage so each can evolve on its own schedule.
- Clients and servers are never upgraded at the same instant; every change must work with old clients on a new server and new clients on an old server.

## 10. gRPC errors

- Return the status code that matches what the caller should do: `INVALID_ARGUMENT` (do not retry, fix the request), `NOT_FOUND`, `ALREADY_EXISTS`, `PERMISSION_DENIED` versus `UNAUTHENTICATED`, `FAILED_PRECONDITION` (do not retry until system state changes), `ABORTED` (retry the whole higher-level transaction), `UNAVAILABLE` (transient; retry with backoff), `RESOURCE_EXHAUSTED`, `DEADLINE_EXCEEDED`. Reserve `INTERNAL` for broken invariants and `UNKNOWN` for genuinely unmapped errors.
- For structured detail, use the richer error model (`google.rpc.Status` with typed details such as field violations, retry info or error info) carried in trailing metadata, and keep the status message free of secrets.
- Map gRPC status codes to HTTP statuses deliberately at any gateway, and test the mapping.

## 11. Deadlines, retries and hedging

- gRPC sets no deadline by default. **Should:** Set an explicit deadline on every client call, derived from the caller's own remaining budget, and propagate it to downstream calls. Propagation is automatic in some implementations (for example Java and Go) and must be enabled in others (for example C++); check yours.
- Servers should check for cancellation or an expired deadline and stop work early.
- Configure retries in the service config `retryPolicy` (maximum attempts, initial and maximum backoff, multiplier, retryable status codes) rather than in ad hoc loops; gRPC applies jitter and stops retrying once response headers have been received. Add retry throttling so retries stop when the failure ratio is high.
- Retry only idempotent methods or those protected by idempotency keys; `UNAVAILABLE` does not guarantee the server did nothing. Use hedging only for idempotent, latency-critical reads and account for the extra load.

Retry and hedging details (from the gRPC retry and request-hedging guides; confirm support in your language implementation):

- **Transparent retries happen even without a policy.** If an RPC never left the client it may be retried without limit; if it reached the server transport but not the application handler it is retried once. Your policy governs only retries after the application saw the call.
- **Commit point.** Once response headers (or any response message) arrive, the call is committed and will not be retried or hedged; streaming calls commit early, so retries mostly help unary calls and the start of streams.
- **`retryPolicy`** fields are `maxAttempts` (including the original call), `initialBackoff`, `maxBackoff`, `backoffMultiplier` and `retryableStatusCodes`; each delay is randomised by about plus or minus 20 percent. List only codes that mean "nothing happened or safe to repeat", usually `UNAVAILABLE`, and never `INVALID_ARGUMENT` or `PERMISSION_DENIED`.
- **`hedgingPolicy`** sends up to `maxAttempts` copies (implementations cap it, commonly at 5) spaced by `hedgingDelay`; with no delay every copy goes at once. A status in `nonFatalStatusCodes` triggers the next hedge immediately; any other status, or the first success, cancels the rest. A method has either a retry or a hedging policy, not both, and the caller's deadline covers the whole chain.
- **`retryThrottling`** keeps a token bucket per server: each failure removes one token, each success adds `tokenRatio`, and retries or hedges stop while tokens are at or below half of `maxTokens`. This turns a retry storm during an outage into a bounded extra load.
- **Server pushback.** A server can send `grpc-retry-pushback-ms` in trailers to delay the next attempt; a negative or malformed value tells the client not to retry. Use it when a dependency is overloaded.
- Watch per-attempt and per-call metrics separately (OpenTelemetry instrumentation exposes `grpc.client.attempt.*` and `grpc.client.call.duration`), so retries that hide a failing backend remain visible.

Example service config fragment (values are illustrative, not recommendations):

```json
{
  "methodConfig": [{
    "name": [{ "service": "inventory.v1.StockService", "method": "GetStock" }],
    "timeout": "0.8s",
    "retryPolicy": {
      "maxAttempts": 3, "initialBackoff": "0.05s", "maxBackoff": "0.4s",
      "backoffMultiplier": 2, "retryableStatusCodes": ["UNAVAILABLE"]
    }
  }],
  "retryThrottling": { "maxTokens": 10, "tokenRatio": 0.1 }
}
```

Streaming: set a deadline on long-lived streams too (or an application-level idle timeout and keepalive settings agreed with proxies), send flow-controlled messages rather than unbounded buffers, and design resumption (a resume token or last-seen sequence number) because a committed stream is not retried automatically.

## 12. Health, reflection and load balancing

- Implement the standard health service (`grpc.health.v1`, `Check` and `Watch`) with per-service status, an empty service name meaning the whole server, and a switch to `NOT_SERVING` at the start of graceful shutdown. Enable client-side health checking in the service config where the load-balancing policy supports it.
- Server reflection lets tools such as grpcurl discover services and message types. It is off unless the server adds it; decide per environment, and where it is enabled on a reachable endpoint, require the same authentication as the service because it discloses the full API surface.
- The default client policy, `pick_first`, sends all calls to one backend per channel. Use `round_robin` or a custom or xDS-provided policy for services behind several backends, and remember that long-lived HTTP/2 connections defeat connection-level load balancers.

## 13. Testing and compatibility checks

- Run a schema breaking-change check in CI against the last released schema: a GraphQL schema diff for GraphQL, and a Protobuf breaking-change detector such as `buf breaking` against the main branch or the published module. Choose the strictness to match what consumers depend on: generated-code compatibility (file or package level) is stricter than wire or JSON compatibility.
  - `buf breaking` rule categories, strictest first: `FILE` (the default; protects generated code per file, which C++ and Python need), `PACKAGE` (generated code per package, suitable for Go), `WIRE_JSON` (wire and JSON encoding; the minimum to use when clients call through Connect, gRPC-Gateway or any JSON mapping) and `WIRE` (binary wire only). Pick the strictest category your slowest-moving consumer relies on and record exceptions with a reason.
  - Lint the schema as well (`buf lint`) so naming, package versioning (`inventory.v1`) and enum zero values are consistent before they become hard to change.
- Keep a registry of operations used by known clients (trusted documents make this exact) and validate every schema change against them.
- Contract tests: each gRPC method with valid input, each invalid-input class, deadline expiry, cancellation and every status code the method documents; each GraphQL operation with authorised and unauthorised principals, partial errors and pagination boundaries.
- Load tests with realistic query shapes, including deep and wide documents just under the limits and documents just over them to prove rejection.
- Round-trip tests between old and new generated code for every Protobuf change, in both directions.

## 14. GraphQL federation and schema composition

Splitting one graph across teams (subgraphs combined by a router or gateway) helps when many teams own parts of the graph; it adds a distributed system at the edge.

| Approach | Use when | Costs |
| --- | --- | --- |
| Single schema, modular code | One team or a few closely coordinated teams | Shared deploys; ownership boundaries enforced only by code review |
| Schema stitching or a thin gateway | A few existing GraphQL services need one endpoint | Hand-written type merging; conflicts found late |
| Federated subgraphs with a composition step | Many teams own entities that reference each other | Router to operate and secure, composition checks in CI, cross-subgraph query plans that add latency and failure modes |

- Run composition and breaking-change checks for every subgraph change against the currently deployed supergraph, and block deploys that fail them.
- Entity resolution across subgraphs is an N+1 risk at the router level: batch entity lookups and trace query plans per operation.
- Enforce authorisation in each subgraph, not only in the router; subgraphs must not be reachable directly by clients, or they bypass router limits.
- Apply depth, cost and trusted-document controls at the router, and per-subgraph timeouts so one slow subgraph degrades only its fields (nullable fields absorb the failure).
- Federation directives and composition rules are vendor-specific today; the GraphQL Foundation's composite-schemas working group is drafting a vendor-neutral specification that was not final when this reference was reviewed (2027-01). Record which implementation's rules you depend on.

## 15. GraphQL subscriptions and incremental delivery

- Subscriptions are long-lived: authenticate at connection start and re-check authorisation for each event, because permissions can change during a connection.
- Bound the number of subscriptions per connection and per client, and the event fan-out per topic; filter events server-side before serialising.
- `@defer` and `@stream` incremental delivery are still being specified; if your server supports them, test clients against partial payload sequences and keep cost limits applying to deferred fragments.
