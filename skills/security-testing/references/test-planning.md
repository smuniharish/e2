# Security test planning

## 1. From requirements to tests
Write each requirement as a pass/fail statement, then choose the cheapest reliable verification method.

| Requirement (example) | Method | Test or check |
|---|---|---|
| All queries use bound parameters | SAST rule + code review | Custom rule flags string-built SQL; zero findings on changed code |
| Users can only read their tenant's invoices | Automated integration test | Authorization matrix rows for every invoice operation |
| Session id changes after login | Automated integration test | Capture cookie before and after login; assert different |
| Session cookie has Secure, HttpOnly, SameSite | Automated test or DAST | Header assertion on login response |
| Passwords hashed with Argon2id at agreed parameters | Unit test + code review | Stored hash prefix and parameters match configuration |
| Uploads larger than 10 MB rejected before buffering | Integration test | Send 11 MB body; assert 413 and bounded memory |
| No secrets in repository | Secret scanning | Pre-commit and CI scan with zero findings |
| Dependencies free of known Critical vulnerabilities with reachable code | SCA + triage | CI job and triage record |
| TLS 1.2+ only with strong suites | Configuration scan | TLS scanner output against staging endpoint |
| Security events logged without secrets | Code review + log test | Log assertion for login failure includes user id and no password |

Record in a traceability table: requirement id, verification method, test location, last result, revision.

## 2. Constructing an authorization matrix
1. List principals: anonymous; each role in tenant A; same roles in tenant B; suspended or deleted user; user with expired session; service identities; support or impersonation mode.
2. List operations from the API inventory, including every HTTP method per path and GraphQL mutations and queries.
3. For each operation define the object ownership variants: own object, same-tenant other user's object, other tenant's object, non-existent object.
4. Fill expected results from the authorization model (allow, 401, 403, 404).
5. Generate tests from the table; prefer data-driven tests so new operations add rows, not code.
6. Add a CI check that every route in the inventory has at least one matrix row; unknown routes fail the build.

Size control: if principals x operations x ownership variants is too large, test every operation with the minimal deny set (anonymous, other tenant, lowest role) plus the allow case, and full combinations for high-risk operations.

## 3. Negative and abuse-case test families
| Area | Cases |
|---|---|
| Authentication | wrong password, unknown user (same response), locked account, expired session, reused session after logout, MFA code reuse, MFA brute-force throttling |
| Tokens | bad signature, `alg` set to `none`, algorithm switched from RS256 to HS256, wrong audience, wrong issuer, expired, future `nbf`, ID token used as access token, revoked refresh token reuse |
| Authorization | other-tenant object ids, sequential id enumeration, method switching (GET allowed, DELETE not), hidden admin routes, nested resource with mismatched parent |
| Mass assignment | privileged fields in create and update bodies (role, tenantId, ownerId, price, verified, balance) |
| Injection | quote and comment sequences, boolean tautologies, operator objects for document stores, shell metacharacters, template expressions, LDAP filter metacharacters |
| XSS | payloads per output context: element, attribute, URL, script block, plus DOM sources (`location.hash`) |
| SSRF | loopback, private ranges, link-local metadata address, IPv6 loopback, IPv4-mapped IPv6 (`::ffff:127.0.0.1`), shared address space (`100.64.0.0/10`), decimal and hex IP forms, hostnames resolving to private IPs, redirects to internal hosts, non-HTTP schemes |
| Files | traversal sequences and encodings, oversize, wrong magic bytes with allowed extension, archive with path escapes, SVG with script |
| Resource limits | oversize body, page size above cap, batch above cap, deep or aliased GraphQL, burst above rate limit, slow request bodies |
| Business flows | repeated coupon redemption, concurrent double spend, negative quantities, price tampering, replayed webhooks |
Keep payloads minimal and non-destructive; never include real credentials or personal data.

## 4. Concurrency tests
For double-spend or race conditions, fire N parallel requests at the same resource and assert invariants afterwards:
```python
import concurrent.futures

def test_coupon_single_use(client_for, coupon):
    client = client_for("customer")
    with concurrent.futures.ThreadPoolExecutor(max_workers=20) as pool:
        results = list(pool.map(lambda _: client.post("/api/redeem", json={"code": coupon.code}), range(20)))
    assert sum(r.status_code == 200 for r in results) == 1
```

## 5. Triage procedure for tool output
1. **Normalise**: tool, rule id, location, component, claimed source and sink, severity as reported.
2. **Deduplicate**: same root cause at the same location across tools or runs.
3. **Confirm the path**: is the source attacker-controlled in a supported configuration? Is there an effective control? Is the sink reachable from an exposed entry point?
4. **Assess exploitability**: required privileges, user interaction, network position, available exploit, data or capability gained.
5. **Verdict**: confirmed, not actionable (with evidence: control location, unreachable code, test-only path), or needs review (with the missing fact).
6. **Prioritise** confirmed findings by exploitability and impact, not by tool severity alone.
7. **Suppress with discipline**: inline or central suppression with justification, reviewer and expiry; review suppressions periodically.
8. **Feed back**: tune rules that generate repeated false positives; add custom rules for patterns found manually.

## 6. Penetration test scope template
- **Objectives**: specific attacker goals (cross-tenant data access, privilege escalation to admin, payment manipulation, SSRF to internal network).
- **In scope**: hosts, APIs and versions, mobile builds, environments.
- **Out of scope**: third-party services, denial-of-service testing, social engineering (unless agreed), production data.
- **Accounts and data**: test accounts per role and tenant, synthetic data, API specs, threat model.
- **Rules of engagement**: testing windows, rate limits, contacts, stop conditions, handling of discovered credentials or personal data.
- **Deliverables**: findings with reproduction steps, severity rationale, affected assets, remediation advice; retest window.
- **Authorization**: written approval from the system owner and, for cloud-hosted systems, compliance with the provider's testing policy.

## 7. CI gate policy example
| Check | Trigger | Blocks merge when |
|---|---|---|
| Secret scan | every push | any verified secret |
| SAST (incremental) | every PR | new High/Critical not suppressed with justification |
| SCA | every PR and daily | new Critical with known exploit and reachable package; otherwise ticket with SLA |
| Security unit/integration tests | every PR | any failure |
| DAST baseline | nightly on staging | does not block; creates tickets |
| Fuzzing | continuous or nightly | new crash creates ticket; blocks release if unresolved Critical |

## 8. Fix verification checklist
- [ ] Reproduction test fails on the vulnerable revision.
- [ ] Test passes on the fixed revision.
- [ ] Variants (encodings, other methods, other object types) tested.
- [ ] Siblings searched and fixed or ticketed.
- [ ] Test added to the permanent suite with a reference to the finding.
- [ ] Retest result recorded on the ticket with revision and environment.
