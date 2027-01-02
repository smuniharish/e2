---
name: networking-engineering
description: Design, secure and operate networked systems with explicit addressing, routing, transport, latency, availability, segmentation and failure behavior, including DNS record and TTL strategy, DNS failover and anycast, L4 versus L7 load balancing, health checks, TLS termination, CDN caching and connection draining. Use when this discipline materially affects the task.
---

# Networking Engineering

## Purpose
Design, secure and operate networked systems with explicit addressing, routing, transport, latency, availability, segmentation and failure behavior. Traffic management decisions (name resolution, balancing, termination, caching, draining) determine how quickly users are moved away from failures and whether changes cause errors.

## When to use
Use for enterprise networks, data centers, cloud networking, service connectivity, protocols, gateways and network troubleshooting. Also use for DNS migrations, load balancer and CDN configuration, certificate and TLS termination design, regional failover and zero-downtime deployment traffic behavior.

Do not use it for application-level API design, in-cluster Kubernetes networking objects, or security control review on their own; route those through the table below.

## Specialist routing
| Task signal | Specialist skill |
|---|---|
| Kubernetes Services, Ingress, Gateway API, service mesh | `kubernetes-engineering` |
| Cloud VPCs, provider load balancers and DNS services | `aws-engineering`, `azure-engineering`, `cloud-platform-engineering` |
| Network security controls, exposure and segmentation review | `cloud-security`, `security-engineering` |
| Web security headers, TLS for web applications | `web-application-security` |
| Regional failover and recovery objectives | `disaster-recovery-engineering` |
| Latency and throughput measurement | `performance-engineering` |
| Deployment rollout and draining behavior | `devops-delivery` |
| Network telemetry and alerting | `observability-engineering` |

## Required inputs and context
Inspect the system boundary, intended use, operating environment, existing design records, applicable codes and standards, stakeholders, interfaces, hazards, lifecycle constraints and available evidence. Identify what is known, assumed and unknown. Do not substitute generic software guidance for qualified domain engineering or local regulatory review.

Networking-specific inputs: current topology and addressing plan, DNS zones with current record TTLs and authoritative providers, load balancer, CDN and TLS configuration (certificate issuers and expiry), traffic volumes and latency targets per flow, availability and failover objectives, trust zones and firewall policy, change windows and who approves production network changes.

## Workflow
1. Map endpoints, traffic flows, trust zones, availability domains, latency and throughput needs.
2. Choose topology, addressing, routing, transport and name-resolution strategies appropriate to scale and failure model.
3. Design segmentation, identity-aware access, encryption, firewall policy, egress controls and management-plane isolation.
4. Define MTU, DNS, NAT, load balancing, QoS, congestion and connection lifecycle behavior.
5. Plan redundancy, convergence, failover, capacity, observability and configuration management.
6. Test packet loss, latency, route failure, DNS failure, certificate expiry, overload and segmentation boundaries.
7. For changes in name resolution, lower TTLs at least one old-TTL period before the change, verify from multiple resolvers, then restore TTLs.
8. Design health checks that reflect the user path, bounded outlier ejection, and connection draining aligned with deployment grace periods.
9. Define caching policy per route (cache key, TTL, revalidation, purge) and protect origins from direct access.
10. Maintain diagrams, configuration backups, change controls and incident runbooks.

## Decision guidance
- Network reachability is not application availability.
- Redundancy must be tested for convergence and common-mode failure.
- Do not expose management interfaces or unrestricted egress for convenience.
- Treat DNS, certificates and time synchronization as critical dependencies.

| Decision | Guidance |
|---|---|
| DNS failover vs load balancer failover | DNS for coarse regional steering; balancer or anycast for fast failover, since cached answers and open connections delay DNS failover |
| L4 vs L7 balancing | L4 for protocol-agnostic, passthrough or very high throughput; L7 for request routing, retries, per-request balancing of HTTP/2 and gRPC |
| TLS edge, re-encrypt or passthrough | Re-encrypt when L7 features and internal encryption are both required; passthrough for end-to-end or client-certificate auth at the backend |
| Short or long TTL | Short only where fast change is needed and authoritative DNS is highly available; otherwise longer TTLs reduce dependency |
| Cache or not | Cache public, versioned content aggressively; personal responses `private` or `no-store` |

## Core practices
- **Must:** Implement protocols against the authoritative current specification, noting normative requirement keywords and updating or obsoleting documents.
- **Must:** Build security into every lifecycle stage: prepare the organisation, protect the software and its build, produce well-secured releases, and respond to vulnerabilities with root-cause fixes.
- **Must:** Use standard attribute names and units for traces, metrics and logs so telemetry can be correlated across services and tools.

## Verification and acceptance
- Flow and trust-zone diagrams; route and ACL review; capacity/latency measurements; failover tests; DNS/TLS checks; configuration backup and restore.
- DNS answers checked from several resolvers and networks (`dig +short example.com A @<resolver>`); CAA and certificate chain verified (`openssl s_client -connect host:443 -servername host`).
- Failover time measured end to end including client caching, not just health check detection.
- A deployment under load shows no failed requests attributable to draining; backend connection balance checked after scale-out.
- Cache behavior verified per route (hit ratio, no personal response served from shared cache).

## Common failure modes
- Flat networks; permissive egress; single DNS dependency; MTU mismatch; route asymmetry; stale ACLs; no config backups; unbounded connection pools.
- CNAME attempted at the zone apex, or TTL lowered only at change time so old answers persist for a day.
- Health checks that test a shared dependency, removing every backend at once.
- HTTP/2 or gRPC connections pinned to old backends after scale-out.
- Certificate expiry from failed automated renewal with no alert.
- CDN caching personalized or authenticated responses due to a wrong cache key.

## Change safety and recovery
- Production DNS, routing, firewall, load balancer, CDN and certificate changes need an approved change with a named owner, a window, pre-checks and a written rollback step; a mistaken change can cut off every user, including the operators' own access path.
- Keep the previous configuration exported and the old records or backends available until the change is verified; with lowered TTLs, rolling back a DNS change takes effect within the short TTL, otherwise within the old TTL.
- Keep an out-of-band management path before changing firewall rules or routes that carry management traffic.
- If a CDN serves personal data from a shared cache, purge affected paths, fix the cache key, and treat it as a potential privacy incident for `security-incident-response`.

## Expected output
Network architecture, traffic-flow and trust-zone diagrams, addressing plan, policy set, capacity/failover tests and operational runbooks. Include DNS change plans with TTL timeline, balancing and TLS mode decisions, cache policy per route and draining parameters.

## Reference files
- [DNS and traffic management](references/dns-and-traffic-management.md) - record types, TTL strategy, DNS failover limits, anycast, L4 versus L7 balancing, health checks, TLS termination, CDN caching and connection draining.

## Interaction with other skills
Combine with requirements, architecture, safety, security, quality, testing, reliability, lifecycle and human-factors disciplines as relevant. Resolve conflicts using `engineering-decisions`; treat applicable safety and regulatory requirements as hard constraints.

## Agent conduct and safety
- Never present an AI-generated design or calculation as approved professional engineering work.
- Do not change physical systems, production controls, protection settings or safety limits without authorization and qualified review.
- State assumptions, units, tolerances, boundary conditions, standards editions and model limitations.
- Distinguish analysis, simulation, verification, validation and certification.
- Escalate hazards, uncertainty and non-conformance to accountable domain specialists.

## Completion checklist
Report the design or analysis scope, applicable requirements, assumptions, calculations or tests actually performed, evidence, unresolved risks and required qualified approvals.
