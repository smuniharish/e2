# Kubernetes troubleshooting

A triage procedure for workload failures. Work from the outside in: object status, then events, then container state, then logs, then live inspection. Record each command and its output in the incident or review notes.

Freshness: verify flags against the installed kubectl and cluster version; last reviewed 2026-12.

## 1. First five commands
```shell
kubectl get pods -n <ns> -o wide                                  # phase, restarts, node, IP
kubectl describe pod <pod> -n <ns>                                # conditions, container states, events
kubectl get events -n <ns> --sort-by=.lastTimestamp               # recent scheduler/kubelet/controller events
kubectl logs <pod> -n <ns> -c <container> --previous              # output of the last crashed instance
kubectl get deploy,rs,sts,ds,job -n <ns>                          # controller-level desired vs ready
```
Read `describe` from the bottom (Events) up, then the `State`, `Last State`, `Reason` and `Exit Code` of each container.

## 2. Triage tree by symptom

| Status / reason | Meaning | Likely causes | Next commands and fixes |
|---|---|---|---|
| `Pending` with `FailedScheduling` | No node satisfies the pod | Requests exceed allocatable; node affinity/selector mismatch; untolerated taint; topology spread `DoNotSchedule` unsatisfiable; PVC unbound; `hostPort` conflict; quota | `kubectl describe pod` scheduler message; `kubectl describe node <n>` (Allocatable vs Allocated); `kubectl get pvc`; reduce requests, add capacity, fix labels/tolerations, relax spread to `ScheduleAnyway` |
| `Pending`, PVC `Pending` | Storage not provisioned | Wrong StorageClass name; no default class; zone mismatch with `Immediate` binding; CSI driver errors | `kubectl describe pvc <c>`; `kubectl get storageclass`; prefer `WaitForFirstConsumer` |
| `ContainerCreating` for minutes | Sandbox, volume or network setup failing | Volume attach/mount failure, missing Secret/ConfigMap key, CNI IP exhaustion | Events show `FailedMount` or `FailedCreatePodSandBox`; check the referenced object exists in the same namespace |
| `ErrImagePull` / `ImagePullBackOff` | Kubelet cannot pull | Typo in repo/tag; tag deleted; private registry without `imagePullSecrets` or node identity; registry rate limit; architecture mismatch | Events show the registry error; verify the digest exists; check pull secret type `kubernetes.io/dockerconfigjson`; check image platform matches node architecture |
| `CreateContainerConfigError` | Pod spec references missing config | Missing ConfigMap/Secret or key referenced by `env.valueFrom` | Create the object or mark the reference `optional: true` deliberately |
| `CrashLoopBackOff` | Container starts then exits repeatedly; restart delay backs off up to five minutes | App error, bad config, failed dependency at startup, wrong command/args, permission denied on read-only FS, liveness killing a slow start | `kubectl logs --previous`; check `Exit Code`; run the image locally with the same env; add a startup probe if liveness is killing it |
| `OOMKilled`, exit 137 | Kernel killed the container at its memory limit | Limit below working set; memory leak; runtime heap not bounded to the cgroup | Compare limit with working-set metrics; heap-dump in staging; set runtime heap caps; raise limit with evidence |
| Exit 137 without OOMKilled | SIGKILL from outside | Liveness failure or grace period expiry | Check events for `Unhealthy` / `Killing`; lengthen grace period or fix SIGTERM handling |
| Exit 143 | Process ended on SIGTERM | Normal termination or liveness restart | Confirm whether expected |
| Exit 1 / 2 / other | Application error | Read logs | Fix app or config |
| `Running` but `0/1 Ready` | Readiness failing | Wrong probe path/port; dependency down; app still warming | `kubectl describe` shows probe failure message; `kubectl exec` and curl the probe endpoint locally |
| High `RESTARTS`, `Running` | Liveness keeps restarting | Probe timeout too short, probe depends on downstream, GC pauses | Inspect `Unhealthy` events; increase `timeoutSeconds`/`failureThreshold`; make the probe local |
| `Terminating` forever | Object cannot be removed | Finalizer not cleared; admission webhook blocking updates; node unreachable | `kubectl get pod <p> -o jsonpath='{.metadata.finalizers}'`; check webhooks; for lost nodes, confirm the node is really gone before forcing deletion |
| `Evicted` | Kubelet evicted for node pressure | Node disk or memory pressure; pods using more than requested | `kubectl describe node` conditions; set ephemeral-storage requests/limits; raise memory requests |
| Rollout stuck, `ProgressDeadlineExceeded` | New ReplicaSet never becomes ready | Any of the above in new pods; quota preventing surge pods | `kubectl rollout status`; `kubectl describe rs <new-rs>`; `kubectl get resourcequota` |

## 3. Live inspection
```shell
kubectl exec -it <pod> -c <container> -- sh                     # only if the image has a shell
kubectl debug -it <pod> --image=busybox:1.36 --target=<container>   # ephemeral debug container sharing the process namespace
kubectl debug node/<node> -it --image=busybox:1.36             # node-level shell in a privileged pod (requires authorization)
kubectl port-forward pod/<pod> 8080:8080                       # test the app bypassing Service and ingress
kubectl top pod <pod> --containers                             # needs metrics-server
kubectl get pod <pod> -o yaml                                  # full spec and status as stored
kubectl auth can-i list secrets --as=system:serviceaccount:<ns>:<sa> -n <ns>   # RBAC check
```
Distroless or minimal images have no shell; use `kubectl debug` with `--target` rather than adding tools to production images. Node debugging and ephemeral containers are privileged operations; obtain authorization first.

## 4. Service and routing failures
1. Confirm the Service exists and its selector matches pod labels:
   ```shell
   kubectl get svc <svc> -o jsonpath='{.spec.selector}'
   kubectl get pods -l <key>=<value> --show-labels
   kubectl get endpointslices -l kubernetes.io/service-name=<svc> -o wide
   ```
   Empty endpoints mean no ready pods match. Endpoints from another workload mean the selector is too broad.
2. Confirm `targetPort` matches the container port (number or named port).
3. Test from inside the cluster:
   ```shell
   kubectl run tmp --rm -it --restart=Never --image=busybox:1.36 -- wget -qO- http://<svc>.<ns>.svc.cluster.local:<port>/ready
   ```
4. DNS: `nslookup <svc>.<ns>.svc.cluster.local` from the debug pod; check CoreDNS pods and logs if resolution fails.
5. NetworkPolicy: if any policy selects the pod, only explicitly allowed traffic is admitted; list with `kubectl get networkpolicy -n <ns>`.
6. Ingress/Gateway: `kubectl describe ingress <i>` or `kubectl describe httproute <r>` and check status conditions (`Accepted`, `ResolvedRefs`); then the controller logs.

## 5. Node-level checks
```shell
kubectl get nodes -o wide
kubectl describe node <node>        # Conditions: MemoryPressure, DiskPressure, PIDPressure, Ready; Allocated resources
kubectl get pods -A --field-selector spec.nodeName=<node>
```
A node `NotReady` for longer than the eviction toleration causes its pods to be marked for replacement; StatefulSet pods are not replaced until the old pod is confirmed gone, to protect identity.

## 6. Worked example: CrashLoopBackOff after a config change
1. `kubectl get pods` shows `orders-7c9...  0/1  CrashLoopBackOff  6`.
2. `kubectl logs orders-7c9... --previous` ends with `missing required setting DATABASE_URL`.
3. `kubectl describe pod` shows `envFrom: configMapRef orders-config`; `kubectl get cm orders-config -o yaml` shows the key was renamed to `DB_URL` in the last commit.
4. Fix: restore the key (or update the app), commit, let the delivery pipeline roll forward. Because `maxUnavailable: 0`, the old ReplicaSet kept serving throughout; confirm with `kubectl rollout status`.
5. Follow-up: add config schema validation in CI so the change fails before deployment.

## 7. Rollback limits
- `kubectl rollout undo` restores only the pod template of a Deployment, StatefulSet or DaemonSet. ConfigMaps, Secrets, Services, CRDs and database migrations applied with the release stay changed; revert them through the delivery path, and keep schema changes backward compatible so the old version can run against them.
- A GitOps controller re-applies the Git state after an imperative undo; revert the commit as well or the bad version returns.
- StatefulSets with the default `OrderedReady` policy can stall on a broken pod after the template is reverted; once the revert is applied, delete the stuck pod so it is recreated from the reverted template (documented as forced rollback).
- Deleted PVCs under `reclaimPolicy: Delete`, deleted namespaces and removed CRDs (which delete their custom resources) are irreversible without a backup; treat them as escalation points, not rollback steps.

## 8. Evidence to capture
- Command outputs with timestamps, object revisions (`kubectl rollout history`), and the Git commit deployed.
- Redact Secret values, tokens and personal data before sharing outputs.
