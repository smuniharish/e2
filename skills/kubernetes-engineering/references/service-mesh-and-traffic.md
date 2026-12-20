# Service mesh and traffic management

How traffic reaches pods, how to shift it safely, and when a service mesh earns its operational cost.

Freshness: verify API versions and feature states against current Kubernetes and Gateway API documentation; last reviewed 2026-12.

## 1. Traffic path layers
| Layer | Object | Balances | Notes |
|---|---|---|---|
| L4 in-cluster | Service (ClusterIP) via kube-proxy or eBPF dataplane | Per connection | Long-lived HTTP/2 or gRPC connections stick to one pod; new pods get no traffic until clients reconnect |
| L4 edge | Service `type: LoadBalancer` | Per connection | Cloud LB health-checks nodes or pods depending on `externalTrafficPolicy` and provider |
| L7 edge | Ingress or Gateway + HTTPRoute/GRPCRoute | Per request | TLS termination, host/path/header routing, weights (Gateway API) |
| L7 east-west | Mesh proxies or proxyless clients | Per request | mTLS identity, retries, timeouts, outlier ejection, per-hop telemetry |

Per-request balancing matters whenever clients hold connections open. Fixes without a mesh: client-side balancing against a headless Service, periodic connection recycling (max connection age), or routing through an L7 proxy.

## 2. Ingress vs Gateway API
- **Ingress (`networking.k8s.io/v1`)**: host and path rules, one TLS block, `ingressClassName`. Anything else (rewrites, weights, timeouts) is controller-specific annotations, which do not port between controllers.
- **Gateway API (`gateway.networking.k8s.io/v1`)**: GatewayClass (implementation), Gateway (listeners, ports, TLS, which namespaces may attach routes), HTTPRoute and GRPCRoute (matching, filters, weighted backends). Ownership splits cleanly: the platform team owns Gateways, application teams own Routes.
- Choose Gateway API for new multi-team clusters or when weighted/header routing is needed and the installed implementation supports it; keep Ingress where it already works and requirements are simple.

Shared Gateway owned by the platform team:
```yaml
apiVersion: gateway.networking.k8s.io/v1
kind: Gateway
metadata: {name: public, namespace: infra}
spec:
  gatewayClassName: <implementation-class>
  listeners:
    - name: https
      protocol: HTTPS
      port: 443
      hostname: "*.example.com"
      tls:
        mode: Terminate
        certificateRefs: [{kind: Secret, name: wildcard-example-com}]
      allowedRoutes:
        namespaces:
          from: Selector
          selector:
            matchLabels: {gateway-access: public}
```

Weighted canary owned by the application team:
```yaml
apiVersion: gateway.networking.k8s.io/v1
kind: HTTPRoute
metadata: {name: orders, namespace: orders}
spec:
  parentRefs: [{name: public, namespace: infra, sectionName: https}]
  hostnames: ["orders.example.com"]
  rules:
    - matches: [{headers: [{name: x-canary, value: "always"}]}]
      backendRefs: [{name: orders-canary, port: 80}]
    - matches: [{path: {type: PathPrefix, value: /}}]
      backendRefs:
        - {name: orders-stable, port: 80, weight: 95}
        - {name: orders-canary, port: 80, weight: 5}
```
Check `kubectl describe httproute orders` for `Accepted=True` and `ResolvedRefs=True` on each parent. A backend in another namespace additionally needs a ReferenceGrant in the backend's namespace.

## 3. Progressive traffic shifting procedure
1. Deploy the canary as a separate Deployment and Service with identical config except the image.
2. Send internal or header-selected traffic first; compare canary vs stable error rate and latency percentiles, not canary vs a fixed threshold alone.
3. Shift weights in steps (for example 1% -> 5% -> 25% -> 50% -> 100%) with a bake period per step long enough to see representative traffic.
4. Abort automatically when the canary's error rate or latency is significantly worse than stable or burns error budget faster than the agreed rate; set weight back to 0.
5. Promote by switching the stable Deployment to the new image, then remove the canary.
6. Database or message-schema changes must be backward compatible for the whole window when both versions run.
A progressive delivery controller can automate steps 3-5 using metric queries; it is only as good as the metrics and thresholds supplied.

## 4. Connection draining and zero-downtime termination
- Endpoint removal and SIGTERM happen concurrently; proxies, kube-proxy rules and cloud load balancers learn about removal with delay.
- Pattern: `preStop` sleep of 5-15 s, then the app stops accepting new connections, finishes in-flight requests, closes keep-alive connections (HTTP/2 servers send GOAWAY), and exits before `terminationGracePeriodSeconds`.
- Cloud load balancers have their own deregistration delay; it must be no longer than the pod's grace period or requests reach dead pods.
- Readiness probes are not needed for draining on deletion; endpoints are marked terminating automatically.

## 5. Service mesh trade-offs
| Benefit | Cost or risk |
|---|---|
| Uniform mTLS and workload identity without app changes | Certificate authority, rotation and trust-domain management become critical infrastructure |
| Retries, timeouts, circuit breaking, outlier ejection as config | Misconfigured retries multiply load during incidents (retries x fan-out); timeouts must be budgeted end to end |
| Per-hop golden-signal telemetry and traces | Telemetry cost and cardinality; apps still must propagate trace headers |
| Traffic splitting and mirroring | Another control plane to upgrade; version skew between control plane and proxies |
| Authorization policy between services | Policy sprawl; debugging adds a proxy layer to every request |

Sidecar model: a proxy per pod; adds memory and CPU per replica, a hop of latency, and startup/shutdown ordering concerns (Jobs that never finish because the sidecar keeps running). Kubernetes native sidecar containers (init containers with `restartPolicy: Always`, enabled by default from 1.29 and stable from 1.33) start before and stop after the main containers and do not block Job completion; the mesh must be configured to inject them. Sidecarless or node-proxy models reduce per-pod overhead but change the isolation boundary and L7 feature set.

## 6. Adoption criteria
Adopt a mesh only when most of the following hold:
- Tens of services or more with east-west calls needing mutual authentication that libraries cannot deliver consistently across languages.
- Requirement for per-request traffic shifting between internal services, not only at the edge.
- A team with capacity to own upgrades, CA operation, on-call for the mesh control plane and performance testing.
- Measured proxy overhead is acceptable against latency SLOs.

Prefer alternatives when they suffice: Gateway API at the edge for canaries; NetworkPolicy for L3/L4 segmentation; client libraries or gRPC built-in features for retries and deadlines; OpenTelemetry instrumentation for traces.

## 7. Resilience settings checklist
- Timeouts set at every hop and decreasing downstream (caller timeout > callee timeout + margin).
- Retries only for idempotent operations, limited count, with jittered backoff and a retry budget.
- Outlier ejection bounded so it never ejects most of a pool.
- Health checks distinguish "not ready" from "dead".
- Load tests run with the mesh enabled, comparing p50/p99 latency and CPU against a baseline without it.
