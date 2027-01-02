# Checkout Deployment: why rollouts cause 502s, and a safe rollout/availability design

## 1. Outage mechanism
Several defects combine during every rollout, and again during weekly node drains.

1. **No readiness probe.** A pod joins the Service's EndpointSlice as soon as its container starts. For about 40 s it is warming caches, so requests to it are slow, time out or are refused. The ingress or load balancer turns these into **502s**.
2. **Default rolling update (`maxSurge 25%`, `maxUnavailable 25%`).** With no readiness gate, every new pod counts as "available" instantly, so the controller removes old pods immediately. Within seconds up to three old pods are gone and the Service is served largely by **cold pods**. Warm capacity collapses for about 40 s per wave, giving 2–3 minutes of errors across the 12 replicas.
3. **No graceful termination path** (no `preStop`, and SIGTERM handling is unverified). Endpoint removal propagates asynchronously to kube-proxy and the ingress. Old pods exit while proxies still send them traffic, which produces connection resets and more 502s.
4. **Liveness probe calls the database.** During rollouts the DB sees connection storms from cold pods. Any DB slowness then fails liveness on **every** pod, old and new. The kubelet restarts healthy containers, which go cold again. This is a cascading, self-inflicted outage, and it can happen outside rollouts too.
5. **CPU limit = request = 250m.** Cache warm-up is CPU-heavy, and CFS throttling stretches the 40 s to much longer. Throttled pods also miss probe timeouts and serve slow tails.
6. **HPA on CPU with cold pods.** Warm-up CPU looks like load, so the HPA may scale out and add more cold pods. Without a scale-down stabilisation window, replicas can also flap.
7. **No PDB, no topology spread.** A weekly node drain evicts every checkout pod on that node at once. If the scheduler packed several replicas together, capacity drops sharply, and with no readiness gate the replacements take traffic cold.

## 2. Target configuration
```yaml
apiVersion: apps/v1
kind: Deployment
metadata: {name: checkout}
spec:
  # replicas omitted: owned by the HPA
  revisionHistoryLimit: 5
  minReadySeconds: 15
  progressDeadlineSeconds: 600
  strategy:
    type: RollingUpdate
    rollingUpdate: {maxSurge: 25%, maxUnavailable: 0}
  selector: {matchLabels: {app.kubernetes.io/name: checkout}}
  template:
    metadata: {labels: {app.kubernetes.io/name: checkout}}
    spec:
      terminationGracePeriodSeconds: 60
      priorityClassName: business-critical        # if the cluster defines one
      topologySpreadConstraints:
        - {maxSkew: 1, topologyKey: topology.kubernetes.io/zone, whenUnsatisfiable: ScheduleAnyway,
           labelSelector: {matchLabels: {app.kubernetes.io/name: checkout}}}
        - {maxSkew: 1, topologyKey: kubernetes.io/hostname, whenUnsatisfiable: ScheduleAnyway,
           labelSelector: {matchLabels: {app.kubernetes.io/name: checkout}}}
      containers:
        - name: checkout
          image: registry.example.com/checkout@sha256:<digest>
          ports: [{name: http, containerPort: 8080}]
          resources:
            requests: {cpu: 500m, memory: 512Mi}   # set from measured steady state
            limits: {memory: 768Mi}                # memory limit kept; CPU limit removed
          startupProbe:                             # covers worst-case warm-up (≤120 s)
            httpGet: {path: /healthz, port: http}
            periodSeconds: 5
            failureThreshold: 24
          readinessProbe:                           # 200 only when caches warm and not draining
            httpGet: {path: /ready, port: http}
            periodSeconds: 5
            failureThreshold: 2
          livenessProbe:                            # local only: event loop / threads responsive
            httpGet: {path: /healthz, port: http}
            periodSeconds: 10
            timeoutSeconds: 2
            failureThreshold: 3
          lifecycle:
            preStop: {sleep: {seconds: 15}}         # use exec sleep on clusters < 1.30
---
apiVersion: policy/v1
kind: PodDisruptionBudget
metadata: {name: checkout}
spec:
  maxUnavailable: 1
  selector: {matchLabels: {app.kubernetes.io/name: checkout}}
---
apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata: {name: checkout}
spec:
  scaleTargetRef: {apiVersion: apps/v1, kind: Deployment, name: checkout}
  minReplicas: 6
  maxReplicas: 40
  metrics:
    - type: Resource
      resource: {name: cpu, target: {type: Utilization, averageUtilization: 60}}
  behavior:
    scaleUp: {stabilizationWindowSeconds: 0, policies: [{type: Percent, value: 50, periodSeconds: 60}]}
    scaleDown: {stabilizationWindowSeconds: 300}
```

**Application changes:**
- `/ready` returns 503 until warm-up completes, and again as soon as SIGTERM is received.
- On SIGTERM, stop accepting new connections, finish in-flight requests (well under 45 s) and close DB pools.
- Cap DB pool size per pod so that 40 pods do not exceed DB connection limits.
- Consider warming caches from a shared cache or snapshot to shorten the 40 s.

## 3. Changes and trade-offs

| Change | Benefit | Trade-off / risk |
|---|---|---|
| Readiness probe gated on warm-up | No traffic to cold pods | Deciding whether readiness should check the DB. If it does, a DB outage marks *all* pods unready and returns 503 everywhere. Prefer local readiness, with DB failures handled per request (fail fast, circuit breaker) |
| Startup probe (120 s budget) | Liveness cannot kill slow boots | A truly hung boot is detected more slowly |
| Liveness local only | Removes restart cascades caused by DB blips | A pod wedged by a broken DB client stays alive, so rely on readiness and alerts for that |
| `maxUnavailable: 0`, `maxSurge: 25%`, `minReadySeconds: 15` | Full warm capacity throughout | Rollouts take longer (about 4 waves × ~60 s), and 3 extra pods need cluster headroom (quota and nodes) |
| `progressDeadlineSeconds: 600` | A bad image stalls while old pods keep serving | You need alerting or automation for `ProgressDeadlineExceeded` |
| `preStop` 15 s + grace period 60 s | Endpoints propagate before exit, and in-flight requests finish | Pod termination is slower, which lengthens rollouts and drains |
| Remove CPU limit, raise request to measured value | No throttling during warm-up or peaks, so better p99 | QoS drops from Guaranteed to Burstable (evicted earlier under node pressure), with a noisy-neighbour risk on a shared cluster. A higher request costs more. Alternative: keep a limit, but set it well above the request (e.g. 2 cores) |
| PDB `maxUnavailable: 1` | Drains evict one pod at a time, each replaced and ready first | Node drains are slower. The HPA minimum (6) stays above the PDB floor, so drains are never blocked |
| Topology spread across zones and hosts | A node or zone loss removes only a fraction of capacity | `ScheduleAnyway` is soft. `DoNotSchedule` on hostname is stricter, but can leave pods Pending |
| HPA target 60%, scale-down window 300 s | Headroom for spikes, and no flapping | Higher average cost. The HPA's CPU-initialisation handling reduces warm-up noise, but validate it. Consider a requests-per-second or concurrency metric later |
| Priority class | Checkout survives preemption on a shared cluster | Lower-priority workloads can be preempted, which needs platform-team agreement |

## 4. Rollout process
- Apply through the delivery pipeline: `kubectl apply --dry-run=server`, `kubectl diff`, apply, then `kubectl rollout status --timeout=15m`.
- Gate each rollout on SLIs (5xx rate, p99) as a canary. Use a progressive delivery controller or Gateway API weights, and roll back automatically when the budget is breached.
- Coordinate weekly node upgrades with the platform team: surge nodes, drain one node at a time, honour PDBs, and avoid drains during checkout peaks.

## 5. Verification (staging, under production-like load)
1. **Rollout test:** synthetic checkout traffic during a full rollout gives zero rollout-attributable 5xx, with p99 within SLO.
2. **Bad-image test:** the rollout stalls at the progress deadline while old pods keep serving.
3. **Drain test:** `kubectl drain` of a node hosting checkout pods respects the PDB, with no error spike.
4. **Dependency fault:** block the DB for 60 s. There are no container restarts, errors are handled fast, and recovery is automatic.
5. **Throttling:** the `container_cpu_cfs_throttled_periods` metric stays near zero during warm-up, and warm-up time is measured.
6. **HPA:** load scales out in the expected time, and `kubectl describe hpa` shows no metric errors.
7. Record the results, and write runbooks for rollback (`kubectl rollout undo` plus a Git revert) and triage.

Values above are starting points. Set requests, the probe budgets and the grace period from measured warm-up, shutdown and load data.
