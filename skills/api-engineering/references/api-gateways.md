# API Gateways

Freshness: product facts follow Envoy 1.40 (1.40.2 released 2026-10-27), the Kong Gateway 3.x plugin documentation (features marked up to 3.16), the Amazon API Gateway Developer Guide and the Azure API Management policy reference as fetched in 2026-12. Managed-service quotas change without a version number; last reviewed 2026-12.

Contents: 1. What a gateway is for - 2. Responsibilities and anti-patterns - 3. Authentication and authorisation boundaries - 4. Rate limiting and quotas - 5. Request validation - 6. Routing and versioning - 7. Observability - 8. Failure modes and recovery - 9. Verification - 10. Version notes and sources - 11. Limitations

The guidance is technology-agnostic. Product examples are scoped to the product named and must not be generalised. API design conventions (status codes, problem details, `Retry-After`, idempotency) are in [HTTP API conventions](http-api-conventions.md); version policy is in [Versioning and compatibility](versioning-and-compatibility.md).

## 1. What a gateway is for

An API gateway is a reverse proxy at a trust boundary that applies the same cross-cutting policy to many APIs: TLS termination, coarse authentication, rate limiting, request shape checks, routing, and telemetry. It is justified when several of these apply:
- More than a handful of services or teams expose APIs to the same consumer population.
- External consumers need a stable host, versioned paths, keys or subscriptions, and a developer portal.
- Policy (who can call, how often, with what payload size) must be applied uniformly and audited in one place.

Choosing a shape:

| Option | Fits | Trade-off |
|---|---|---|
| Managed cloud gateway (Amazon API Gateway, Azure API Management, Google Cloud API Gateway/Apigee) | Public or partner APIs on one cloud, small platform team | Hard quotas and timeouts set by the provider; per-request pricing; policy language is proprietary |
| Self-hosted gateway (Kong, Envoy-based gateways, NGINX) | Multi-cloud or on-premises, custom plugins, high volume | You run, patch and scale it; rate-limit state needs a shared store |
| Kubernetes Gateway API implementation | Cluster ingress with role-separated routing (platform owns Gateway, teams own Routes) | Cross-cutting API-product features (keys, portal, monetisation) usually come from extensions |
| Service mesh (sidecar or ambient) | East-west service-to-service mTLS, retries, traffic shifting | Not a substitute for an edge gateway's consumer-facing concerns |
| Backend-for-frontend | One client type needs aggregation or shaping | Owned by the client team; keep it thin and separate from the shared edge |

Keep one edge gateway per trust boundary. Stacking a CDN/WAF, a cloud gateway, an ingress controller and a mesh is common; document which layer owns each policy so the same limit or check is not applied inconsistently three times.

## 2. Responsibilities and anti-patterns

| Belongs in the gateway | Belongs in the service |
|---|---|
| TLS termination, mTLS to clients or upstreams | Business authorisation (can this user see this order) |
| Token presence, signature, expiry, issuer and audience checks | Object- and field-level authorisation (OWASP API1 and API3) |
| Coarse scope checks per route | Domain validation (does this account exist, is this transition legal) |
| Per-consumer and per-route rate limits, payload size limits | Idempotency enforcement and deduplication storage |
| Schema shape validation against the published contract | Response filtering of sensitive fields |
| Routing, header normalisation, request ID injection | Retries with business-aware semantics |
| Access logs, metrics and trace context propagation | Business metrics and audit events |

Anti-patterns:
- Business logic in gateway scripts (Lua, policy expressions, mapping templates). It is untested, unversioned with the service, and couples every deploy to the platform team.
- Orchestrating several backend calls in the gateway to build a response. Use a backend-for-frontend or a service.
- Treating the gateway as the only security control. Services must still authenticate the caller (mTLS or a validated token) so that a bypass path, misrouted request or internal attacker does not get unrestricted access.
- Using API keys as authentication. AWS states explicitly that API Gateway API keys are not for authentication or authorisation; a key valid for one API in a usage plan can access every API in that plan.
- A single shared gateway config edited by every team with no ownership boundaries or tests.
- Retrying non-idempotent requests at the gateway.

## 3. Authentication and authorisation boundaries

Recommended split:
1. Gateway: validate the credential cryptographically and reject early (missing, malformed, expired, wrong issuer or audience, wrong scheme). Pass a verified identity downstream either as the original token or as a gateway-signed internal token; strip any client-supplied identity headers first so they cannot be spoofed.
2. Service: re-validate the token or trust only an authenticated internal channel (mTLS from the gateway), then perform resource-level authorisation.
3. Policy engine (optional): externalised authorisation through Envoy `ext_authz`, Kong plugins or an APIM policy that calls a decision service. Use it for coarse decisions; it still cannot see domain data the service owns.

Product notes:
- Azure API Management `validate-jwt` defaults `require-expiration-time` and `require-signed-tokens` to true and `clock-skew` to 0 seconds. It caches OpenID configuration and JWKS for about an hour and refreshes at most every 5 minutes when an unknown `kid` appears, so plan key rotation so that new keys are published before they are used. Use `validate-azure-ad-token` for Microsoft Entra tokens.
- Envoy `ext_authz` calls a gRPC or HTTP service and returns 403 on denial. The documentation warns that a later filter which clears the route cache can re-route a request to a route with different authorisation requirements after `ext_authz` ran; do not place route-mutating filters after it without review. The sample gRPC configuration notes a 200 ms default timeout; decide fail-open or fail-closed explicitly with `failure_mode_allow`.
- Amazon API Gateway REST APIs support IAM, Lambda authorizers and Cognito user pools; JWT authorizers on HTTP APIs allow up to 10 issuers per authorizer.

Map to `owasp-api-security` (API2 broken authentication, API5 broken function-level authorisation) and to the [API security skill](../../api-security/SKILL.md) and [identity and access management skill](../../identity-access-management/SKILL.md) for token design.

## 4. Rate limiting and quotas

Distinguish:
- Rate limit: short-window protection of capacity (requests per second or minute). Response 429 with `Retry-After`.
- Quota: long-window commercial or fairness allowance (per day or month). Response 429 or 403 depending on contract; document which.
- Concurrency limit or circuit breaker: protects a specific backend from slow-request pile-up, which rate limits do not catch.

Design steps:
1. Choose the key: authenticated consumer or credential first, IP only for unauthenticated routes (shared NATs and IPv6 rotation make IP keys unfair and easy to evade).
2. Choose scope: per route for expensive operations, per consumer overall, and a global backstop.
3. Choose accuracy: local counters per gateway node are fast but approximate and drift with node count; shared counters (Redis, a rate-limit service) are accurate but add a dependency and latency.
4. Decide failure behaviour of the shared store: fail-open protects availability, fail-closed protects the backend and the bill. Write the decision down.
5. Return machine-readable signals: 429, `Retry-After`, and optionally remaining-quota headers.

Product behaviour to know:

| Product | Mechanism | Accuracy and failure notes |
|---|---|---|
| Envoy | Local token bucket filter (per Envoy process by default, or per downstream connection) and a global gRPC rate limit service (reference implementation in Go with Redis) | Local limits can absorb bursts before the global service. `enable_retry_after_header` is off by default. Local cluster sharing divides tokens by membership |
| Kong Rate Limiting plugin | `policy` = `local` (default), `cluster` (datastore; not supported in hybrid mode or Konnect) or `redis`; `limit_by` defaults to consumer | `local` diverges as nodes scale unless a consistent-hashing balancer fronts Kong; accuracy for `cluster`/`redis` needs `sync_rate` 0. `fault_tolerant` defaults to true, which proxies requests without limiting when the datastore is unreachable |
| Amazon API Gateway | Token bucket at account per Region (default 10,000 RPS with burst 5,000 in most Regions; lower in some newer Regions), stage/method throttles and usage plans with API keys | Throttles and quotas are best-effort targets; AWS advises not relying on usage plans for cost control or access blocking (use AWS WAF and Budgets) |
| Azure API Management `rate-limit-by-key` | Per key counter, `renewal-period` up to 300 s; classic tiers use a sliding window, v2 tiers a token bucket | Never completely accurate; counters are per gateway (regional, workspace, self-hosted) and not aggregated across the instance |

Practical rule: set gateway limits below what the backend can sustain at the agreed latency, verify with load tests, and give the backend its own protection (concurrency limits, load shedding) because gateway limits are approximate by design. See [Coordination and failure handling](../../distributed-systems/references/coordination-and-failure.md) for retry budgets and backpressure.

## 5. Request validation

Validate at the gateway to reject malformed traffic cheaply; validate again in the service for correctness.
- Enforce maximum body size, header size and URL length. Amazon API Gateway REST APIs have a fixed 10 MB payload limit and 20,480 bytes for combined headers (8,000 bytes for private APIs). Azure APIM `validate-content` checks `max-size` against `Content-Length` (up to 4 MB) and validates against schemas of up to 4 MB.
- Validate content type and reject unknown types rather than passing them through.
- Validate against the published OpenAPI or JSON Schema: required properties, types, formats and `additionalProperties`. Disallowing unknown properties at the edge blocks mass-assignment probing (OWASP API3) but also breaks tolerant-reader evolution; agree the policy with [Versioning and compatibility](versioning-and-compatibility.md).
- Run validation in detect (log only) mode first in production, review false positives, then switch to prevent.
- Never echo raw validation errors that reveal internal schema or stack details; return problem details with a stable error code.

## 6. Routing and versioning

- Route on host and path prefix; avoid complex regex routes that make precedence hard to reason about. Test route tables as code.
- Version in the path or a header per the API's versioning policy; the gateway maps versions to backend deployments, it does not translate payloads between versions except as a short, time-boxed migration shim.
- Use weighted routing for canary releases and header-based routing for internal testing; tie both to automated rollback on error-rate or latency SLO breach.
- Strip or rewrite hop-by-hop and internal headers; set `X-Forwarded-*` or `Forwarded` consistently and make services trust them only from the gateway.
- Timeouts: set a per-route upstream timeout shorter than the client's and longer than the backend's p99. Amazon API Gateway integration timeouts range from 50 ms to 29 s by default (Regional and private APIs can request more at the cost of throttle quota); work that may exceed that should become an asynchronous long-running operation.
- Retries: only for idempotent methods or requests with an idempotency key, with a budget, and never stacked across several layers.

## 7. Observability

Minimum telemetry per request: timestamp, route, consumer identity (not the secret), method, status, upstream status, latency split (gateway vs upstream), bytes, rate-limit decision and request/trace ID.
- Propagate W3C trace context; generate a request ID if absent and return it to the client.
- Separate gateway-generated errors (401, 403, 413, 429, 502, 503, 504) from upstream errors in dashboards; Envoy sets `x-envoy-ratelimited` on local rate-limit 429s, which helps attribution.
- Alert on 5xx ratio and latency per route, 429 ratio per consumer (a sudden rise is either abuse or a client bug), authentication failure spikes, and certificate expiry.
- Redact `Authorization`, cookies and API keys from logs; AWS notes keys are usually sent in headers that can be logged.

Route to the [observability engineering skill](../../observability-engineering/SKILL.md) for SLOs and pipelines.

## 8. Failure modes and recovery

| Failure | Effect | Prevention and recovery |
|---|---|---|
| Gateway config push with a bad route or policy | Global outage across all APIs | Config as code, schema validation and integration tests in CI, staged rollout per environment and region, one-step rollback |
| Rate-limit store down | Fail-open: no protection; fail-closed: total outage | Decide explicitly; local limits as a backstop; alert on store errors |
| Identity provider JWKS unavailable or rotated early | All authenticated requests fail | Cache keys, publish new keys before signing with them, monitor validation failures by reason |
| Upstream slow | Gateway connection and worker exhaustion, cascading timeouts | Per-route timeouts, concurrency limits or circuit breakers, load shedding with 503 and `Retry-After` |
| Payload or header limits hit | 413/431 or provider-specific errors | Document limits in the contract; move large uploads to pre-signed object storage URLs |
| Authorisation bypass through route mutation or alternate path | Unauthenticated access | Services authenticate callers themselves; deny direct access to upstreams by network policy; test with route-mutation cases |
| Gateway becomes a deployment bottleneck | Slow delivery, risky shared changes | Per-team route ownership, delegated configuration (Gateway API Routes, APIM workspaces), platform-owned global policy |
| Single-region gateway | Regional outage takes all APIs down | Multi-region deployment with health-checked DNS or anycast, independent rate-limit state per region acknowledged in limits |

## 9. Verification

Before go-live and after each gateway change:
1. Contract tests: every documented route returns the expected status for valid, invalid-schema, oversized and wrong-content-type requests.
2. Auth matrix: no token, expired, wrong audience, wrong issuer, unsigned, valid token with insufficient scope, and valid token for another tenant's object (expect the service, not the gateway, to deny the last one).
3. Header spoofing: client-supplied identity or `X-Forwarded-*` headers are stripped or overwritten.
4. Rate limits: load test shows 429s near the configured limit across all gateway nodes, with `Retry-After`; repeat with the shared store unavailable to confirm the chosen fail-open or fail-closed behaviour.
5. Timeouts: an artificially slow upstream yields the configured gateway timeout status, not a hung client.
6. Direct-access test: upstreams are unreachable except through the gateway or an authenticated internal path.
7. Observability: one request is traceable end to end; logs contain no secrets.
8. Rollback drill: revert the last configuration change within the recovery objective.

## 10. Version notes and sources

- Envoy (stable 1.37-1.40 supported as of 2026-10; 1.41 in development): https://www.envoyproxy.io/docs/envoy/latest/version_history/version_history, https://www.envoyproxy.io/docs/envoy/latest/intro/arch_overview/other_features/global_rate_limiting, https://www.envoyproxy.io/docs/envoy/latest/configuration/http/http_filters/local_rate_limit_filter, https://www.envoyproxy.io/docs/envoy/latest/configuration/http/http_filters/ext_authz_filter.
- Kong Gateway Rate Limiting plugin: https://developer.konghq.com/plugins/rate-limiting/, https://developer.konghq.com/plugins/rate-limiting/reference/.
- Amazon API Gateway: https://docs.aws.amazon.com/apigateway/latest/developerguide/limits.html, https://docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-execution-service-limits-table.html, https://docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-request-throttling.html, https://docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-api-usage-plans.html.
- Azure API Management: https://learn.microsoft.com/en-us/azure/api-management/rate-limit-by-key-policy, https://learn.microsoft.com/en-us/azure/api-management/validate-content-policy, https://learn.microsoft.com/en-us/azure/api-management/validate-jwt-policy.
- Registered sources: `owasp-api-security` (OWASP API Security Top 10 2023), `owasp-cheat-sheets`, `ietf-rfcs` (HTTP semantics and status codes), `microsoft-api`, `google-aip`, `kubernetes-docs` (Gateway API).

## 11. Limitations

- Quotas and defaults for managed gateways change without notice; the figures here are for planning and must be re-checked against the linked pages.
- Kong Enterprise plugins (Rate Limiting Advanced and others), Apigee, Google Cloud API Gateway, NGINX, Traefik and specific Gateway API implementations are mentioned but not detailed.
- GraphQL, gRPC and WebSocket gateways need additional controls (query cost limits, streaming timeouts, message-rate limits) not covered here.
- Gateway security controls do not replace a WAF, DDoS protection or application-level authorisation; see the security skills for those layers.
