# Checkout Deployment: why rollouts cause 502s and how to fix it

## Outage mechanism
1. **No readiness probe means a pod is "Ready" as soon as its container starts.** The Service/Endpoints (and the ingress/load balancer) send traffic to new pods immediately, while the app is still starting and warming caches for about 40 s. Requests fail or time out, and the proxy returns 502/504.
2. **The rolling update advances too fast.** With default `maxUnavailable 25%` / `maxSurge 25%`, Kubernetes considers new pods available instantly (no readiness, `minReadySeconds 0`). It terminates old pods at once, so within seconds most capacity is replaced by cold pods. The 2–3 min of 502s roughly matches replacing 12 pods in a few waves, each with 40 s of warm-up.
3. **Termination is not graceful.** When an old pod is deleted, endpoint removal propagates asynchronously to kube-proxy and the ingress. Meanwhile the pod gets SIGTERM and stops. In-flight and newly routed requests hit a closed socket, which produces 502s. There is no `preStop` delay and possibly no graceful drain in the app.
4. **CPU limit = request = 250m causes throttling during warm-up.** Cache warming is CPU-heavy. CFS throttling stretches the 40 s warm-up further and slows request handling, raising latency and triggering proxy timeouts. The HPA then sees high CPU on new pods and may scale in confusing ways. The HPA also targets CPU percentage of the request, so throttled pods look pinned at 100%.
5. **The liveness probe calls the database.** A DB blip or slow start makes liveness fail, and the kubelet **restarts healthy pods**, potentially all at once. That is a cascading failure unrelated to the pod's own health, and it adds cold restarts during rollouts.
6. **No PodDisruptionBudget** means weekly node drains can evict many checkout pods at the same time. The same cold-start problem then hits outside rollouts.

## Target configuration
```yaml
apiVersion: apps/v1
kind: Deployment
spec:
  replicas: 12            # managed by HPA; omit from GitOps manifests to avoid fighting the HPA
  minReadySeconds: 10
  progressDeadlineSeconds: 600
  strategy:
    type: RollingUpdate
    rollingUpdate:
      maxSurge: 25%        # ~3 extra pods
      maxUnavailable: 0    # never drop below current capacity
  template:
    spec:
      terminationGracePeriodSeconds: 45
      topologySpreadConstraints:
        - maxSkew: 1
          topologyKey: topology.kubernetes.io/zone
          whenUnsatisfiable: ScheduleAnyway
          labelSelector: {matchLabels: {app: checkout}}
        - maxSkew: 1
          topologyKey: kubernetes.io/hostname
          whenUnsatisfiable: ScheduleAnyway
          labelSelector: {matchLabels: {app: checkout}}
      containers:
        - name: checkout
          resources:
            requests: {cpu: 500m, memory: 512Mi}
            limits:   {memory: 512Mi}   # no CPU limit (or a generous one, e.g. 2)
          startupProbe:
            httpGet: {path: /healthz/started, port: 8080}
            periodSeconds: 5
            failureThreshold: 24         # up to 120 s to warm
          readinessProbe:
            httpGet: {path: /healthz/ready, port: 8080}   # true only after caches warm; local checks
            periodSeconds: 5
            failureThreshold: 2
          livenessProbe:
            httpGet: {path: /healthz/live, port: 8080}    # process-only, NO dependency calls
            periodSeconds: 10
            failureThreshold: 3
          lifecycle:
            preStop:
              exec: {command: ["sleep", "10"]}
---
apiVersion: policy/v1
kind: PodDisruptionBudget
spec:
  maxUnavailable: 1        # or minAvailable: 80%
  selector: {matchLabels: {app: checkout}}
```
In the app: on SIGTERM, fail readiness, stop accepting new connections, finish in-flight requests, then exit before the grace period ends. Keep keep-alive/idle timeouts shorter than the load balancer's to avoid races on reused connections.

HPA changes: set `minReplicas` to cover peak plus surge headroom (for example 8). Add `behavior.scaleDown.stabilizationWindowSeconds: 300` and a scale-up policy. Consider scaling on RPS or latency (custom metrics) rather than CPU alone, because warm-up CPU distorts the signal.

## Changes and trade-offs

| Change | Benefit | Trade-off |
|---|---|---|
| Readiness probe gated on warm cache | No traffic to cold pods | Rollouts take longer; a buggy ready endpoint can block rollouts (caught by `progressDeadlineSeconds`) |
| Startup probe | Protects slow start from liveness kills | Must size the threshold correctly or a hung start takes longer to detect |
| Liveness = process health only | No restart storms on DB blips | Won't self-heal deadlocks that only manifest via the DB; add an internal watchdog if needed |
| Readiness excluding the DB (or only a cached, soft check) | Avoids all pods going unready together on a DB outage, which would turn a degradation into a total outage | Pods may receive traffic they can't fully serve; handle with fast-fail and circuit breakers |
| `maxUnavailable 0`, `maxSurge 25%` | Capacity never drops | Needs spare cluster capacity (~3 pods × request); slower rollout |
| `minReadySeconds` | Catches quick crashes before proceeding | Adds ~10 s per wave |
| preStop sleep + graceful shutdown | No 502s from endpoint propagation lag | Termination takes longer; the grace period must exceed sleep + drain |
| Remove the CPU limit / raise the request | No throttling; faster warm-up and lower latency | Less isolation on a shared cluster; noisy-neighbour risk; a higher request reserves more capacity and costs more. Alternative: keep a limit at 2–4× the request |
| PDB maxUnavailable 1 | Node drains evict slowly and safely | Drains take longer; a PDB that is too strict (or unreachable with few replicas) blocks upgrades, so coordinate with the platform team |
| Topology spread | A single node or zone loss doesn't take out many pods | May leave pods pending in skewed clusters (hence ScheduleAnyway) |
| HPA min raised, stabilisation | Headroom during rollouts and drains | Higher baseline cost |

Optional improvements: persist or pre-load the cache (a warm-up job, an init container or a shared cache such as Redis) to cut the 40 s. Use progressive delivery (Argo Rollouts/Flagger canary with automated analysis on 5xx and latency). Use load-balancer readiness gates when the ingress is a cloud load balancer with direct pod IP targets (for example AWS Load Balancer Controller pod readiness gates), and align the load balancer's deregistration delay with the preStop sleep.

## Verification
- In staging under realistic load (k6), perform repeated rollouts and `kubectl drain` operations. Target zero 5xx, with p99 latency within SLO.
- Chaos test: make the DB slow or unavailable and confirm that pods do **not** restart. Readiness behaviour should match the chosen policy.
- Monitor in production: 5xx rate at the ingress by pod version, readiness transitions, restarts, CPU throttling (`container_cpu_cfs_throttled_periods_total`), rollout duration and PDB `disruptionsAllowed` during node upgrades.
- Roll out the changes incrementally (probes and graceful shutdown first, then resources, then PDB/HPA) and watch one weekly node-upgrade cycle.
