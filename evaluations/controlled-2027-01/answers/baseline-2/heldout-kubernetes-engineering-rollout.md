# Checkout Deployment: Why Rollouts Cause 502s and How to Fix It

## Outage mechanism

Several gaps combine to cause the 2–3 minutes of 502s:

1. **No readiness probe.** Kubernetes marks a pod Ready as soon as its containers start. The pod joins the Service endpoints, so the ingress or load balancer routes traffic to it immediately, even though the app needs **about 40 s** to warm its caches and may not be listening yet. Those requests fail (connection refused or timeout), and the ingress reports **502**.
2. **The rolling update proceeds too fast.** Because new pods count as "ready" at once, the Deployment controller kills old pods quickly (default `maxUnavailable: 25%`, so 3 of 12 pods at a time). The whole fleet is replaced with cold pods within seconds. Capacity collapses for roughly the warm-up window, multiplied by the number of waves, which is the 2–3 minutes.
3. **No graceful termination.** When an old pod is deleted, endpoint removal propagates asynchronously to kube-proxy and the ingress. The pod receives SIGTERM and may exit while the load balancer still sends it requests. In-flight requests and keep-alive connections get reset, producing more 502s.
4. **A liveness probe that calls the database.** During a rollout, cold pods plus the connection storm can make the database slow. Liveness checks then fail, and the kubelet **restarts healthy pods**, so the problem cascades across the whole fleet. A database blip becomes a full outage, and restarted pods start cold again.
5. **CPU limit = request = 250m.** Cache warm-up is CPU-heavy. With a hard 250m limit, CFS throttling stretches warm-up well beyond 40 s and makes probes time out. The HPA also sees high CPU during rollout and scales out, adding even more cold pods.
6. **No PodDisruptionBudget.** Weekly node drains can evict many checkout pods at once (they may be co-located), causing the same cold-capacity gap outside deployments.

## Proposed configuration

```yaml
apiVersion: apps/v1
kind: Deployment
spec:
  replicas: 12            # managed by HPA; omit when using GitOps + HPA
  minReadySeconds: 10
  progressDeadlineSeconds: 600
  strategy:
    type: RollingUpdate
    rollingUpdate:
      maxSurge: 25%        # 3 extra pods
      maxUnavailable: 0    # never drop below desired capacity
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
            limits:   {memory: 512Mi}          # no CPU limit, or a generous one (e.g. 1500m)
          startupProbe:
            httpGet: {path: /healthz/started, port: 8080}
            periodSeconds: 5
            failureThreshold: 24               # up to 120 s to warm
          readinessProbe:
            httpGet: {path: /healthz/ready, port: 8080}   # true only after caches warm; local checks
            periodSeconds: 5
            failureThreshold: 2
          livenessProbe:
            httpGet: {path: /healthz/live, port: 8080}    # process-only, NO database call
            periodSeconds: 10
            failureThreshold: 3
          lifecycle:
            preStop:
              sleep: {seconds: 10}    # or exec sleep on older versions; lets endpoints deregister
---
apiVersion: policy/v1
kind: PodDisruptionBudget
spec:
  minAvailable: 80%          # or maxUnavailable: 1–2
  selector: {matchLabels: {app: checkout}}
```

Application changes:
- `/ready` returns 200 only after cache warm-up has finished and the server is listening. It should reflect the pod's own ability to serve. Don't fail readiness on every pod for a shared database outage, because removing all endpoints turns a degradation into a hard outage. Use circuit breakers in the app instead.
- `/live` checks only the process (event loop responsive, not deadlocked).
- On SIGTERM: fail readiness, stop accepting new connections, drain in-flight requests, close keep-alives, then exit before the grace period ends.

HPA:
- Use `behavior.scaleUp` stabilisation, and consider scaling on request rate or latency instead of, or in addition to, CPU. Raise `minReplicas` to cover peak load during node drains. Set the CPU target relative to the new request (for example 60–70%).

## Trade-offs of each change

| Change | Benefit | Cost / risk |
|---|---|---|
| Readiness probe gated on warm cache | No traffic to cold pods | Slower rollouts; a buggy readiness check can block rollouts (the progress deadline catches this) |
| Startup probe | Liveness doesn't kill slow-starting pods | Slow detection of pods that genuinely fail to start |
| Liveness without DB dependency | Prevents cascading restarts | Won't auto-restart pods whose DB pool is wedged; add app-level pool health and a local self-check |
| `maxUnavailable: 0`, `maxSurge: 25%` | Full capacity throughout the rollout | Needs spare cluster capacity (3+ pods' worth); rollouts take longer (about 4 waves × ~50 s) |
| `minReadySeconds` | Catches crash-after-ready | Adds time to the rollout |
| preStop sleep + graceful shutdown | No resets on termination | Pod termination takes longer; the grace period must exceed preStop plus the drain |
| Remove CPU limit / raise request | Faster warm-up, no throttling | A noisy-neighbour risk on a shared cluster; higher requests reduce bin-packing. Mitigate with a namespace LimitRange/ResourceQuota, or keep a generous limit |
| PDB | Drains evict gradually | Can block node upgrades if too strict or if pods are unhealthy. Keep at least 1 allowed disruption and coordinate with the platform team |
| Topology spread | A single node or zone loss doesn't take out many pods | Scheduling may be less dense |
| HPA tuning | Stable scaling during the rollout | More idle capacity and cost |

## Further hardening
- **Warm caches faster:** preload from a shared cache (Redis) or a snapshot, or serve with lazy loading so readiness happens sooner.
- **Progressive delivery:** a canary with Argo Rollouts or Flagger, with automated analysis on 5xx rate and latency.
- **Ingress:** enable retries on connection errors for idempotent requests only (checkout POSTs need idempotency keys), and set upstream keep-alive timeouts shorter than the app's.
- **Node upgrades:** use surge upgrades with the PDB respected, and schedule them outside peak checkout hours.

## Verification
- In staging, run a load test during a rollout and during a node drain. The target is zero 5xx and p99 within the SLO.
- Watch metrics: ready endpoints against desired replicas, 502 rate at the ingress, CPU throttling (`container_cpu_cfs_throttled_periods_total`), pod restarts and rollout duration.
- Add an SLO alert on checkout 5xx, and run a game day that simulates database latency to confirm that liveness no longer cascades.
