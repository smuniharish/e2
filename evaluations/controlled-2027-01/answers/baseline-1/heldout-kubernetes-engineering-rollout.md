# Checkout Deployment: why rollouts cause 502s, and a safer configuration

## Outage mechanism

1. **No readiness probe.** A new pod is marked Ready as soon as its containers start. The Service and Endpoints (and the ingress or load balancer) send traffic immediately, but the app needs about 40 s to warm its caches. Requests fail or time out, and the ingress returns **502/503**. The rolling update also treats the new pods as available immediately, so it terminates old pods quickly. Capacity falls while the new pods are not really serving.
2. **Shutdown with no drain.** When an old pod terminates, it gets SIGTERM while the endpoint removal is still propagating to kube-proxy and the ingress, which is asynchronous. If the app exits immediately, or does not stop accepting connections gracefully, in-flight requests and keep-alive connections that are still routed to it get 502s. There is no `preStop` delay.
3. **A liveness probe that calls the database.** During a rollout, warming pods add database load. A database blip or slow query makes liveness fail on **all** pods at once, and the kubelet restarts healthy pods. This is a cascading failure. Restarts also repeat the 40 s warm-up.
4. **CPU limit = request = 250m.** Cache warm-up and JIT or startup work are CPU-heavy. With a 250m limit, CFS throttles startup, which stretches warm-up and probe latency. Probes may time out, and liveness kills pods that are merely slow. The HPA sees high CPU on warming pods and scales out, which adds more cold pods.
5. **No PodDisruptionBudget.** Weekly node drains can evict many checkout pods at the same time. Combined with the problems above, this causes an outage.
6. On a shared cluster, pods may be packed onto few nodes or one zone, so a single node drain removes a large share of capacity.

## Recommended configuration

```yaml
apiVersion: apps/v1
kind: Deployment
spec:
  replicas: 12            # omit if HPA manages it, to avoid resetting on apply
  minReadySeconds: 10
  progressDeadlineSeconds: 600
  strategy:
    type: RollingUpdate
    rollingUpdate:
      maxUnavailable: 0
      maxSurge: 25%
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
            requests: {cpu: "500m", memory: "512Mi"}
            limits: {memory: "512Mi"}      # no CPU limit, or a higher one
          startupProbe:
            httpGet: {path: /healthz/started, port: 8080}
            periodSeconds: 5
            failureThreshold: 24            # up to 120 s to warm
          readinessProbe:
            httpGet: {path: /healthz/ready, port: 8080}   # ready only after cache warm; local checks
            periodSeconds: 5
            failureThreshold: 2
          livenessProbe:
            httpGet: {path: /healthz/live, port: 8080}    # process-only, no DB
            periodSeconds: 10
            failureThreshold: 3
            timeoutSeconds: 2
          lifecycle:
            preStop:
              exec: {command: ["sleep", "10"]}
---
apiVersion: policy/v1
kind: PodDisruptionBudget
spec:
  minAvailable: 75%   # or maxUnavailable: 1–2
  selector: {matchLabels: {app: checkout}}
```

App changes:
- Expose a **readiness** endpoint that returns 200 only after the caches are warm. It may check critical dependencies with a short timeout and a cached result, but be careful: a database outage would then make every pod unready, and that should be a deliberate choice.
- Handle **SIGTERM** gracefully: fail readiness, stop accepting new connections, finish in-flight requests, close keep-alives, then exit before the grace period ends.
- Optionally pre-warm caches from a shared cache such as Redis to shorten warm-up.

HPA:
- Set `minReplicas` at the level needed for peak plus N+1 resilience. Consider raising it from 6.
- Add `behavior.scaleDown.stabilizationWindowSeconds` (for example 300) and a scale-up policy. Consider scaling on request rate or latency rather than CPU alone, because warm-up CPU distorts the signal.

Ingress and load balancer:
- Align timeouts and keep-alive with the drain.
- Where supported, use pod readiness gates or target-group health checks (for example AWS LB Controller readiness gates) so the external load balancer also waits for the pod.

## Trade-offs of each change

| Change | Benefit | Cost / risk |
|---|---|---|
| Readiness probe gated on warm-up | No traffic to cold pods; rollout waits for real availability | Rollouts take longer (~40–60 s per wave); a bad readiness dependency can make every pod unready |
| startupProbe | Liveness doesn't kill slow-starting pods | Slower detection of pods that truly hang at start |
| Liveness without DB | Prevents cascade restarts on DB issues | A deadlocked-but-responding process may need app-level checks to detect |
| maxUnavailable 0, maxSurge 25% | Capacity never drops during rollout | Needs spare cluster capacity for 3 extra pods; longer rollout; quota on shared cluster |
| preStop sleep + grace period | Drains in-flight and lets endpoint removal propagate | Slower termination; grace period must exceed sleep + drain time |
| Remove CPU limit / raise request | No throttling during warm-up; stable latency | Noisy-neighbour risk on shared cluster; higher request reserves more capacity (cost); keep memory limit. Alternative: limit 2–4× request |
| PDB | Node drains evict gradually | Drains can stall if the PDB is too strict or pods are unready; coordinate with platform team's upgrade tooling and timeouts |
| Topology spread | A single node or zone loss removes only a small share | May leave pods Pending if constraints are hard; use ScheduleAnyway |
| minReadySeconds | Catches pods that crash soon after ready | Slightly slower rollouts |
| HPA tuning | Fewer cold-start storms | Higher baseline cost with higher min replicas |

## Verification

- In staging, run a load test at production-like RPS while doing a rollout and a `kubectl drain`. The target is zero 5xx at the ingress.
- Track metrics: ingress 5xx rate, p99 latency, number of Ready pods during the rollout, probe failures, CPU throttling (`container_cpu_cfs_throttled_periods_total`), and PDB `disruptionsAllowed`.
- Roll the change out gradually, one change at a time where practical: probes and preStop first, then resources, then the PDB. Consider a canary or progressive delivery tool (Argo Rollouts) with automated analysis.
