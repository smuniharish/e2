# Checkout Deployment: why rollouts cause 502s, and a safe rollout and availability design

## 1. How the outage happens
Several defects line up during every rollout:

1. **There is no readiness probe, so pods get traffic while still cold.** Without readiness, a container counts as Ready as soon as it starts, and the Service adds it to its endpoints immediately. For about 40 s the new pod is warming caches. Requests hit slow or failing code paths, and the ingress or load balancer returns **502/504**. The rolling update also treats the pod as available straight away. It tears down old pods at the default 25% `maxUnavailable` (3 of 12), so serving capacity drops while the new pods cannot actually serve.
2. **There is no graceful termination handling, so old pods drop requests in flight.** When a pod is deleted, endpoint removal spreads to kube-proxy and the ingress at the same time as SIGTERM is sent. With no `preStop` delay and no drain logic, the process exits while load balancers still send it traffic. The result is connection resets, which appear as 502s.
3. **The tight CPU limit (250m, equal to the request) makes warm-up slower and causes throttling.** Cache warming and JIT or startup work are CPU-heavy. A 250m limit throttles them under CFS quota, which stretches the 40 s warm-up further, and the pods are also taking real traffic during it. Latency rises and timeouts become 502s.
4. **The liveness probe calls the database, which turns slowness into a restart cascade.** Under rollout load, with extra connections from new pods, cold caches and throttled CPU, database round trips slow down. Liveness then fails across many pods at once, and the kubelet restarts healthy containers. Those restarts become cold starts with the same problems. A database blip can restart the whole fleet.
5. **The HPA interacts badly with the rollout.** Cold, throttled pods show high CPU utilisation, so the HPA scales out and adds more cold pods. When utilisation falls it scales in, which is another disruption.
6. **Weekly node upgrades have no PDB.** Drains can evict many checkout pods at once. Those pods may be clustered on a few nodes because nothing spreads them out. The replacements then suffer the same cold-start problem.

Together these explain 2–3 minutes of 502s: roughly 12 pods, several 40 s warm-up waves, plus restarts.

## 2. Target configuration (essentials)

```yaml
apiVersion: apps/v1
kind: Deployment
metadata: {name: checkout}
spec:
  # replicas omitted: owned by HPA
  revisionHistoryLimit: 5
  minReadySeconds: 10
  progressDeadlineSeconds: 600
  strategy:
    type: RollingUpdate
    rollingUpdate: {maxSurge: 25%, maxUnavailable: 0}
  template:
    spec:
      terminationGracePeriodSeconds: 60
      topologySpreadConstraints:
        - {maxSkew: 1, topologyKey: topology.kubernetes.io/zone, whenUnsatisfiable: ScheduleAnyway,
           labelSelector: {matchLabels: {app: checkout}}}
        - {maxSkew: 1, topologyKey: kubernetes.io/hostname, whenUnsatisfiable: ScheduleAnyway,
           labelSelector: {matchLabels: {app: checkout}}}
      containers:
        - name: checkout
          resources:
            requests: {cpu: 500m, memory: 512Mi}   # from measured steady state
            limits: {memory: 768Mi}                # memory limit kept; CPU limit removed
          startupProbe:
            httpGet: {path: /startup, port: http}  # succeeds when caches are warm
            periodSeconds: 5
            failureThreshold: 24                  # up to 120 s boot budget
          readinessProbe:
            httpGet: {path: /ready, port: http}   # warm + can serve; may check critical deps with a short timeout
            periodSeconds: 5
            failureThreshold: 2
          livenessProbe:
            httpGet: {path: /healthz, port: http} # local only: event loop/threads alive, no DB call
            periodSeconds: 10
            timeoutSeconds: 2
            failureThreshold: 3
          lifecycle:
            preStop: {sleep: {seconds: 15}}       # exec sleep on clusters < 1.30
---
apiVersion: policy/v1
kind: PodDisruptionBudget
metadata: {name: checkout}
spec:
  maxUnavailable: 1            # or 10-15% for faster drains
  selector: {matchLabels: {app: checkout}}
---
# HPA: minReplicas 6 (> PDB floor), maxReplicas 40,
# behavior.scaleDown.stabilizationWindowSeconds: 300, scaleUp policies limited to e.g. 4 pods/60 s
```

Application changes:
- Handle SIGTERM: stop accepting new connections, finish in-flight requests, close DB pools, then exit well within the grace period (60 s > 15 s preStop + maximum request time + shutdown work).
- Make `/ready` fail during warm-up and during shutdown.
- Keep any dependency checks in readiness short and tolerant of brief blips, so that one slow database call does not drain every endpoint at once.

## 3. Trade-offs of each change

| Change | Benefit | Trade-off or cost |
|---|---|---|
| Startup and readiness probes gated on warm caches | No traffic until pods can serve; the rollout waits for real availability | Rollouts and scale-out take about 40–60 s per wave; a broken readiness endpoint can stall rollouts (bounded by `progressDeadlineSeconds`) |
| Liveness local-only, no DB | A database incident no longer restarts the whole fleet | A genuinely wedged process that still answers `/healthz` is detected later; the endpoint must check real progress |
| `maxUnavailable: 0`, `maxSurge: 25%` | Capacity never drops below desired during a rollout | Needs spare cluster capacity for 3 extra pods, with possible node scale-up and cost; rollouts are slower |
| `minReadySeconds: 10` | Catches pods that fail just after becoming ready | Adds 10 s per wave |
| preStop sleep + SIGTERM draining | Endpoint removal propagates before the process stops; no resets | Each termination takes 15 s+ longer; grace period must be sized above it |
| Remove the CPU limit, raise the request to the measured value | No throttling during warm-up or bursts; more accurate HPA signal | Burstable QoS and a noisy-neighbour risk on a shared cluster; higher requests reduce bin-packing. Alternative: keep a limit well above the request (for example 2× the request) if the platform requires limits |
| PDB `maxUnavailable: 1` | Node drains evict checkout pods one at a time | Slower node upgrades; a misconfigured PDB can block drains, so keep HPA min (6) above the floor |
| Topology spread across zones and hosts | One node or zone loss takes out a small share of pods | `ScheduleAnyway` is best effort; `DoNotSchedule` can leave pods Pending |
| HPA min 6 + scale-down stabilisation + scale-up rate limits | Avoids churn from warm-up CPU spikes | Slower reaction to sudden drops; cost of over-provisioning |

Also consider:
- A **canary rollout** (Gateway API weights or a progressive delivery controller) gated on the 5xx rate and p99 of checkout, with automatic rollback.
- **Pre-warming** by loading caches from a shared cache such as Redis, to shorten the 40 s.
- Checking ingress settings such as upstream retries for idempotent requests and keep-alive timeouts shorter than the app's.

## 4. Verification before production
1. Run `kubectl apply --dry-run=server` and `kubectl diff`, and confirm no deprecated APIs are in use.
2. **Staging rollout under synthetic checkout load:** 0 rollout-attributable 5xx, `kubectl rollout status` completes, and capacity (ready pods) never drops below desired.
3. **Bad-image test:** the rollout stalls at `progressDeadlineSeconds`, old pods keep serving, and `kubectl rollout undo` works.
4. **Drain test:** `kubectl drain` of a node hosting checkout pods respects the PDB, and the error rate stays within SLO.
5. **Database fault injection:** add latency or block the DB. Readiness degrades, but liveness must not trigger restarts (restart count stays 0).
6. **Measurements:** warm-up time with the new CPU request, throttling metrics (`container_cpu_cfs_throttled_periods_total`), and HPA behaviour under a load ramp.
7. **Node-upgrade window:** monitor checkout SLIs through the next weekly upgrade, and keep a runbook covering triage, rollback and PDB override. Production changes go through the agreed delivery path and approval.
