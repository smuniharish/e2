# DNS and traffic management

Practical guidance for name resolution, load balancing, TLS termination, CDN caching and connection lifecycle during changes.

Freshness: provider features (alias records, health-checked routing, deregistration settings) differ; verify against the provider's current documentation. Last reviewed 2026-12.

## 1. Record types
| Type | Purpose | Notes |
|---|---|---|
| A / AAAA | Name to IPv4 / IPv6 address | Publish AAAA only when the IPv6 path is actually served and monitored |
| CNAME | Alias to another name | Cannot coexist with other records at the same name, so not allowed at the zone apex |
| ALIAS / ANAME / apex flattening | Provider-specific apex alias resolved server-side | Not a standard record type; behavior and TTL handling vary by provider |
| MX | Mail exchangers with preference | Target must be a name with A/AAAA, not a CNAME |
| TXT | Free text: domain verification, SPF, DKIM keys, DMARC policy | Long values split into strings of 255 bytes or less |
| NS | Delegates a zone to name servers | Parent and child NS sets must agree; glue needed for in-zone name servers |
| SOA | Zone authority, serial, timers, negative-caching TTL | Last field bounds how long NXDOMAIN answers are cached |
| SRV | Service location: priority, weight, port, target | Used by some protocols and service discovery systems |
| CAA | Which certificate authorities may issue for the domain | Missing CAA allows any CA; wrong CAA blocks renewals |
| PTR | Reverse mapping from address to name | Controlled by the address owner; matters for mail reputation |
| DS / DNSKEY | DNSSEC chain of trust | Key rollovers must respect TTLs or validation fails |

## 2. TTL strategy
- Long TTLs (hours) reduce query load and dependence on DNS availability; short TTLs (30-300 s) allow faster changes but increase query volume and dependency on authoritative availability.
- Before a planned migration, lower the TTL at least one old-TTL period ahead (if TTL is 86400, lower it more than a day before), make the change, verify, then raise it again.
- Negative answers are cached too, bounded by the SOA minimum field and SOA TTL; creating a record right after clients queried for it can take that long to become visible.
- Resolvers may enforce minimum or maximum TTLs, and some clients (JVM settings, connection pools, embedded devices) cache beyond the TTL; long-lived connections never re-resolve until reconnect.
- Monitor resolution from several networks after changes rather than trusting a single resolver.

## 3. DNS-based failover and its limits
- Health-checked DNS answers can steer new resolutions away from a failed endpoint, but clients holding cached answers or open connections keep using the old endpoint until TTL expiry and reconnect.
- Expect failover time of roughly health check detection + TTL + client cache behavior; measure it rather than assuming.
- Use DNS for coarse regional steering (latency, geography, weighted migration) and load balancers or anycast for fast failover within a region.
- Avoid single DNS provider dependency for critical domains when the risk justifies the operational cost of synchronized multi-provider zones.
- Health checks used for DNS steering must test the real user path (TLS, application readiness), not just TCP open.

## 4. Anycast
- The same IP prefix is announced from multiple sites; routing delivers packets to the topologically nearest site.
- Strengths: fast failover by withdrawing announcements, DDoS absorption across sites, low latency for UDP services such as DNS.
- Risks: route changes can move TCP flows mid-connection to a different site (keep connections short or share state), and "nearest" by routing is not always lowest latency.

## 5. Layer 4 vs layer 7 load balancing
| Aspect | L4 (TCP/UDP) | L7 (HTTP/gRPC) |
|---|---|---|
| Routing basis | Addresses, ports, connection tuple | Host, path, headers, cookies, methods |
| Balancing unit | Connection | Request (multiplexed streams balanced individually) |
| TLS | Passthrough possible | Terminates TLS to inspect requests |
| Features | Low overhead, protocol agnostic, preserves end-to-end encryption | Retries, timeouts, header manipulation, rate limiting, auth, observability per request |
| Pitfall | Long-lived HTTP/2 or gRPC connections pin load to a few backends | More processing cost, larger attack surface, must handle protocol upgrades correctly |

Algorithms: round robin (uniform backends), least outstanding requests (variable request cost), consistent hashing (cache affinity; plan for rebalancing on membership change). Avoid session stickiness unless state truly cannot be externalized.

## 6. Health checks
- **Active**: balancer probes an endpoint on an interval; set healthy/unhealthy thresholds to avoid flapping. The endpoint should reflect ability to serve (dependencies the instance cannot work without), not deep checks of shared dependencies that would mark every instance down at once.
- **Passive (outlier detection)**: eject backends with consecutive errors or high latency observed in real traffic; cap the ejected share so a widespread failure does not remove all capacity.
- **Fail open** when all backends appear unhealthy only if serving degraded is better than serving nothing; decide explicitly.
- Probes should not require authentication secrets that expire unnoticed; monitor the probe itself.

## 7. TLS termination
| Mode | Description | Use when |
|---|---|---|
| Edge termination | TLS ends at the balancer; plaintext to backends | Trusted, isolated backend network and no policy requiring encryption in transit internally |
| Re-encryption | TLS ends at balancer, new TLS session to backend | L7 features needed and internal traffic must be encrypted |
| Passthrough | Balancer routes by SNI without decrypting | End-to-end encryption, client certificate auth at the backend, or L7 features not needed |
- SNI lets one address serve many certificates; clients without SNI get the default certificate.
- Automate certificate issuance and renewal; alert at 30 and 7 days before expiry and on renewal failure; include intermediate chains.
- Set minimum protocol to TLS 1.2, prefer TLS 1.3; disable legacy ciphers. Enable HSTS only after confirming every subdomain in scope serves HTTPS.
- Forward client identity with `X-Forwarded-For`/`Forwarded` only from trusted proxies; backends must not trust these headers from arbitrary sources.

## 8. CDN caching
- Control caching with response headers: `Cache-Control: public, max-age=60, s-maxage=600, stale-while-revalidate=30, stale-if-error=86400`. `s-maxage` applies to shared caches; `private` and `no-store` keep personal responses out of shared caches.
- Fingerprinted static assets (`app.3f9a1c.js`) can be cached for a year with `immutable`; HTML and API responses need short TTLs or revalidation with `ETag`/`Last-Modified`.
- The cache key determines what is shared. Include only needed query parameters and headers; `Vary` on high-variety headers (such as `User-Agent`) fragments the cache. Never cache responses that depend on cookies or authorization unless the key includes them correctly.
- Purge by tag or path for urgent fixes; prefer versioned URLs so purge is not on the critical path.
- Protect the origin: restrict it to CDN egress ranges or authenticated origin pulls, and size it for cache-miss storms after purges.

## 9. Connection draining and lifecycle
- On removal of a backend: stop sending new requests, let in-flight requests finish within a deregistration delay (for example 30-300 s, matched to the longest normal request), then terminate.
- The application should handle termination signals by failing readiness, finishing in-flight work, then closing listeners; the platform's grace period must exceed drain time.
- HTTP/1.1 keep-alive and HTTP/2 connections persist across deploys; send `Connection: close` or HTTP/2 `GOAWAY` during shutdown so clients reconnect elsewhere.
- Long-lived HTTP/2 or gRPC connections cause imbalance after scale-out because new backends receive no existing connections; use L7 balancing, client-side balancing, or a maximum connection age to force rebalancing.
- WebSockets and streaming need explicit reconnect logic with backoff and jitter on the client.
- Retry only idempotent requests, with a budget, timeout below the caller's timeout, and jittered backoff, to avoid retry storms during failover.

## 10. Verification checklist
- [ ] Records validated from multiple resolvers; CAA and certificate chain valid; DNSSEC (if used) validates.
- [ ] TTL lowered ahead of migrations and restored afterwards.
- [ ] Failover time measured end-to-end under realistic client caching.
- [ ] Health checks reflect user path; outlier ejection bounded.
- [ ] TLS mode documented; certificate expiry alerts tested.
- [ ] Cache headers reviewed per route; no personalized response cached publicly.
- [ ] Deploy under load shows zero failed requests from draining; connection balance checked after scale-out.
