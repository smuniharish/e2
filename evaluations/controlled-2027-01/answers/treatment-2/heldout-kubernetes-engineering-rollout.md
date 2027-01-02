# Checkout rollout 502s: mechanism and availability design

## How the outage happens
Several gaps compound during every rollout, and node upgrades reuse most of them.

1. **No readiness probe means "Ready" as soon as the container starts.** The new pod enters the Service's EndpointSlice within seconds, while it still needs about 40 s to warm caches. The ingress or load balancer sends checkout traffic to a pod that cannot serve it yet. Requests time out or the socket is refused, and the proxy returns **502/504**.
2. **Default rolling-update parameters (25% surge / 25% unavailable).** With 12 replicas, Kubernetes removes up to 3 old pods immediately and adds 3 new ones. Because "new pod Ready" is meaningless, it proceeds to the next batch at once. Within seconds much of the serving capacity is replaced by cold pods.
3. **No graceful termination.** When an old pod is deleted, endpoint removal and SIGTERM happen *concurrently*. Without a `preStop` delay the process exits before every proxy has stopped routing to it, so in-flight and newly routed requests are dropped, which is another source of 502s.
4. **CPU limit = request = 250m.** Cache warming is CPU-heavy. The CFS quota throttles it, so warm-up stretches beyond 40 s and tail latency spikes. Throttled pods also show 100% CPU utilisation, which can make the **HPA add even more cold pods**.
5. **Liveness probe calls the database.** Many pods warming at once load the database (a thundering herd). DB latency rises, liveness times out, and kubelet **restarts healthy pods**. That discards their warmed caches and adds yet more load. One DB blip can turn into a fleet-wide restart storm, and the probe turns a dependency problem into a local crash loop.
6. **Weekly node upgrades, no PDB, no spread.** Drains evict every checkout pod on a node at once. If the scheduler packed several replicas on one node, or one zone, a drain takes out a large slice of capacity. The replacements then come up cold and unready, as in step 1.

Together these give 2-3 minutes of 502s: the roll-through time plus warm-up plus restart churn.

## Target configuration
```yaml
spec:
  # replicas omitted: HPA owns scale
  revisionHistoryLimit: 5
  minReadySeconds: 15
  progressDeadlineSeconds: 600
  strategy:
    type: RollingUpdate
    rollingUpdate: {maxSurge: 25%, maxUnavailable: 0}
  template:
    spec:
      terminationGracePeriodSeconds: 60
      topologySpreadConstraints:
        - {maxSkew: 1, topologyKey: topology.kubernetes.io/zone, whenUnsatisfiable: ScheduleAnyway, labelSelector: {matchLabels: {app: checkout}}}
        - {maxSkew: 1, topologyKey: kubernetes.io/hostname, whenUnsatisfiable: DoNotSchedule, labelSelector: {matchLabels: {app: checkout}}}
      containers:
        - name: checkout
          resources:
            requests: {cpu: 250m, memory: <measured>}   # re-measure; raise if steady state is higher
            limits: {memory: <above measured peak>}      # no CPU limit (see trade-offs)
          startupProbe:
            httpGet: {path: /healthz, port: http}
            periodSeconds: 5
            failureThreshold: 24          # up to 120 s, ~3x measured warm-up
          readinessProbe:
            httpGet: {path: /ready, port: http}   # true only when caches are warm and the server accepts work
            periodSeconds: 5
            failureThreshold: 3
          livenessProbe:
            httpGet: {path: /healthz, port: http} # in-process check only; no DB call
            periodSeconds: 10
            timeoutSeconds: 2
            failureThreshold: 6           # 60 s tolerance for GC or load pauses
          lifecycle:
            preStop: {sleep: {seconds: 15}}   # exec sleep on clusters older than 1.30
---
apiVersion: policy/v1
kind: PodDisruptionBudget
spec: {maxUnavailable: 1, selector: {matchLabels: {app: checkout}}}
---
# HPA: minReplicas 8, maxReplicas 40, CPU target ~60-70% of requests,
# scaleDown stabilizationWindowSeconds: 300
```
The application must also handle SIGTERM: stop accepting new connections, finish in-flight requests, and exit before the grace period ends. `/ready` should return 503 as soon as shutdown starts.

## Each change and its trade-off
| Change | Benefit | Trade-off / risk |
|---|---|---|
| Readiness gated on warm cache | No traffic to cold pods; HPA also ignores CPU from pods not yet ready during initialisation | Rollouts take longer (~40-60 s per batch). If readiness checked the DB, a DB outage would mark *all* pods unready, so keep it local plus warm-state, and handle DB errors in the request path |
| Startup probe | Liveness cannot kill a slow-booting pod | Pods that truly hang at boot are detected only after 120 s |
| Local-only liveness, higher threshold | Ends DB-triggered restart storms | A wedged pod takes up to 60 s to restart; genuine dependency loss must be handled by circuit breaking and alerts, not restarts |
| `maxUnavailable: 0`, `maxSurge: 25%` | Capacity never drops below desired during rollout | Needs room for 3 extra pods in the namespace quota and cluster. On a shared cluster, confirm quota headroom or the autoscaler, or rollouts stall at Pending |
| `minReadySeconds: 15`, `progressDeadlineSeconds: 600` | A pod must stay ready before the rollout advances; a bad image stalls with old pods still serving | Slower rollouts; the failed state needs alerting and `rollout undo` |
| preStop 15 s + grace 60 s + SIGTERM handling | Endpoint removal propagates before shutdown, so no dropped in-flight requests | Pod termination takes longer; grace must exceed preStop + longest request |
| No CPU limit (keep honest request) | No throttling during warm-up or bursts, so lower tail latency | Burstable QoS; a runaway pod can use idle node CPU and affect neighbours on a shared cluster. If the platform requires limits, set them well above request (for example 1 CPU) and monitor throttling |
| PDB `maxUnavailable: 1` | Drains evict one checkout pod at a time | Node drains take longer. Requires HPA min > PDB floor, which holds with min 8 |
| HPA min 6 → 8 | Headroom while pods warm or a node drains | Higher baseline cost |
| Topology spread (zone + host) | A node or zone loss takes out few replicas | `DoNotSchedule` on hostname can leave pods Pending on small node pools |

Optional improvements: warm caches from a shared or precomputed source to shorten warm-up and DB load. Stagger warm-up with jitter. Use progressive delivery (canary at 5-10% via Gateway weights, gated on 5xx and latency SLIs) for checkout's highest-risk changes.

## Verification
1. `kubectl apply --dry-run=server` and `kubectl diff` in staging, with no deprecated APIs.
2. **Rollout test under synthetic checkout load:** deploy a new version and require zero rollout-attributable 5xx and p99 within SLO. Watch `kubectl rollout status` and EndpointSlices; only warm pods should appear.
3. **Bad-image test:** the rollout halts at the progress deadline with old pods serving, and `rollout undo` restores service.
4. **Drain test:** `kubectl drain` a node hosting checkout pods. The PDB is honoured and the error rate stays in SLO.
5. **DB latency injection:** no liveness restarts. Readiness and error-handling behaviour is as designed.
6. **Throttling metrics** (`container_cpu_cfs_throttled_periods_total`) drop after removing the limit. Check node-level CPU contention.

Coordinate the production change and the next node-upgrade window with the platform team (quota headroom, drain behaviour), and keep a rollback of the previous manifests ready.
