# API authorization and abuse controls

## 1. Object-level authorization patterns
### Pattern A: scope predicate in every query
Repository methods take the caller's scope as a required argument, so a missing check is a compile or review error rather than a silent bug.
```python
class InvoiceRepo:
    def get(self, scope: TenantScope, invoice_id: UUID) -> Invoice | None:
        return self.db.execute(
            select(Invoice).where(Invoice.id == invoice_id, Invoice.tenant_id == scope.tenant_id)
        ).scalar_one_or_none()
```
### Pattern B: central policy decision
```python
def authorize(subject: Principal, action: str, resource: Resource) -> None:
    if not policy.allows(subject, action, resource):
        raise NotFound() if action.startswith("read") else Forbidden()
```
Load the resource, call `authorize`, then act. Use for complex rules (sharing, delegation, hierarchical ownership).

### Pattern C: database row-level security (defence in depth)
PostgreSQL example; the application sets the tenant per transaction:
```sql
ALTER TABLE invoices ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON invoices
  USING (tenant_id = current_setting('app.tenant_id')::uuid);
-- in each transaction: SELECT set_config('app.tenant_id', $1, true);
```
The application role must not be a superuser, own the table or have `BYPASSRLS`, or the policy is skipped (table owners bypass RLS unless `FORCE ROW LEVEL SECURITY` is set). With no `WITH CHECK` clause the `USING` expression also governs inserted and updated rows, and `current_setting` without its `missing_ok` argument raises an error when the tenant was never set in the session, which fails closed.

### Nested resources
For `/projects/{projectId}/files/{fileId}`: load the file with both `fileId` and `projectId` predicates and verify the caller can access the project. Never check the parent and then load the child by id alone.

### Bulk and batch operations
Authorize every element, not just the first. Reject the whole batch or return per-item results; never silently process unauthorized items.

## 2. Function-level authorization
- Deny-by-default route policy: a route without an explicit policy annotation fails startup or a CI check.
- Separate admin surfaces (different host or path prefix with its own gateway policy and network restrictions).
- Test every HTTP method on each path: a route that guards `GET` but exposes `DELETE` through a generic handler is a common gap.
- Do not infer permissions from URL patterns alone ("/admin" prefix) inside services; check the role or permission explicitly.

## 3. Property-level control
| Risk | Control |
|---|---|
| Excessive data exposure | Response DTOs per role; serializers with explicit field lists; contract tests comparing response keys to the schema |
| Mass assignment | Request DTOs with allowlisted fields; `additionalProperties: false`; never bind request bodies to persistence models |
| Field-level sensitivity | Mark sensitive fields in schema (for example `x-sensitivity`) and lint that they never appear in public response schemas |
| GraphQL field exposure | Field-level authorization in resolvers or schema directives; hide internal types from public schema |

## 4. Resource consumption limits
| Resource | Limit | Typical enforcement |
|---|---|---|
| Request body | max bytes | proxy and framework body parser |
| Arrays and strings in body | max items and lengths | schema validation |
| Pagination | max page size, cursor-based paging | handler default and cap |
| Batch operations | max items per call | schema |
| Uploads | max size, count, type | proxy, handler |
| Execution | server timeouts, database statement timeout | framework, database |
| Downstream paid calls (SMS, email, AI inference) | per-user and global spend caps | service logic, provider limits |
| Concurrency | max in-flight per client | gateway, semaphore |
| GraphQL | depth, aliases, cost, batch size | validation rules, persisted queries |

### Rate limiting algorithms
- **Fixed window**: count per key per interval; simple; allows up to 2x burst at window boundaries.
- **Sliding window log or counter**: smoother fairness; more state.
- **Token bucket**: bucket of capacity B refilled at rate R; permits bursts up to B with long-run rate R. Good default for APIs.
- **Concurrency limiting**: caps in-flight requests; protects against slow expensive calls better than rate limits.
Respond with `429` and `Retry-After`; optionally publish remaining quota headers. Use a shared store (for example Redis with atomic operations) when multiple gateway instances enforce the same limit.

### GraphQL
- Depth limit (for example 8-12 levels; calibrate from real queries).
- Cost analysis: assign field costs, multiply list fields by requested `first`/`limit`, reject above a budget.
- Limit aliases and batched operations per request; otherwise attackers multiply expensive or sensitive operations (login, OTP verification) in one HTTP request and evade per-request rate limits.
- Disable introspection in production for private APIs if your clients do not need it; this reduces discovery but is not a security control on its own.
- Persisted queries (allowlist of query hashes) for first-party clients remove arbitrary-query risk.
Example with Apollo Server and the `graphql-depth-limit` package (verify package APIs against installed versions):
```javascript
import depthLimit from "graphql-depth-limit";
const server = new ApolloServer({ typeDefs, resolvers, validationRules: [depthLimit(10)] });
```

## 5. Sensitive business flows
Identify flows where automation causes harm without a code bug: account creation, login, password reset, OTP verification, checkout of limited stock, coupon or referral redemption, review posting, messaging, money transfer.
Controls, combined according to value:
- Per-identity, per-device and per-payment-instrument limits, not only per IP.
- Velocity and anomaly rules (many accounts sharing device fingerprint or payout account).
- Step-up verification or human-interaction challenges at risk thresholds.
- Delays and holds for high-value actions (payout change, large transfer).
- Business rules such as purchase limits per customer.
- Monitoring with alerting on flow-level metrics (signups per minute, redemptions per hour).

## 6. Token validation pitfalls (resource server)
| Pitfall | Consequence | Correct behaviour |
|---|---|---|
| Algorithm taken from token header | `none` accepted or HMAC/RSA confusion | Pin expected algorithm(s) in configuration |
| Audience not checked | Token issued for another API accepted | Require exact audience for this API |
| Issuer not checked | Tokens from another tenant or IdP accepted | Require exact issuer; for multi-tenant IdPs validate tenant claim too |
| Expiry or not-before ignored | Replay of old tokens | Enforce with small clock leeway |
| ID token accepted as access token | User identity assertion used for API access | Check token type (`typ` header such as `at+jwt` where used) and audience |
| `kid` or `jku` used to fetch arbitrary keys | Attacker supplies own key | Fetch keys only from configured JWKS URL; select by `kid` within that set |
| Scopes not enforced | Read token used for write | Map operations to required scopes and check them |
| Sensitive data in JWT payload | Disclosure (payload is only encoded) | Keep claims minimal; use encrypted tokens or opaque tokens if needed |

## 7. Unsafe consumption of third-party APIs checklist
- [ ] TLS with certificate validation on every call.
- [ ] Response validated against an expected schema; unexpected fields ignored, wrong types rejected.
- [ ] Data from the third party treated as untrusted in queries, templates and commands.
- [ ] Redirects not followed automatically, or re-validated against an allowlist.
- [ ] Timeouts, response size caps and circuit breakers configured.
- [ ] Credentials for the third party scoped minimally and stored in a secret manager.
- [ ] Webhooks from the third party authenticated (signature with constant-time comparison, timestamp tolerance, replay protection by event id).
- [ ] Behaviour defined when the third party is down or returns errors.

## 8. API inventory template
| Host | Version | Environment | Exposure | Auth | Owner | Data sensitivity | Status | Sunset date |
|---|---|---|---|---|---|---|---|---|
| api.example.com | v2 | prod | public | OAuth2 JWT | payments-team | financial | active | - |
| api.example.com | v1 | prod | public | API key | payments-team | financial | deprecated | 2027-03-31 |
| staging-api.example.com | v2 | staging | should be internal | OAuth2 JWT | payments-team | synthetic only | review exposure | - |

Generate from route registrations, gateway configuration and DNS records; compare with documentation in CI and alert on drift.

Freshness: verify library APIs and gateway directives against current product documentation; last reviewed 2026-12.
