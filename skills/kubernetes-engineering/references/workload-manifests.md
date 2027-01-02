# Workload manifest patterns

Freshness: verify API versions and field defaults against the Kubernetes documentation for the target cluster version; last reviewed 2026-12.

Starting points for common workload objects. Every value is an example: replace it with measured numbers and the organisation's labels, registry and storage drivers. Validate with `kubectl apply --dry-run=server` against the target cluster version before use.

## Concepts behind these patterns
- **Storage.** A PVC requests storage from a StorageClass; `volumeBindingMode: WaitForFirstConsumer` delays binding until scheduling so zonal disks land in the pod's zone; `reclaimPolicy` Delete or Retain decides what happens to data when the claim is removed. Access modes: ReadWriteOnce, ReadOnlyMany, ReadWriteMany, ReadWriteOncePod.
- **Config.** ConfigMaps hold non-secret config; Secrets are base64-encoded, not encrypted by default, and need etcd encryption at rest plus tight RBAC. Environment variables from ConfigMaps do not update in running pods; mounted volumes update eventually (except `subPath` mounts).
- **Namespaces and quotas.** ResourceQuota caps aggregate requests/limits/object counts per namespace; LimitRange supplies defaults and bounds per container. When a quota on CPU or memory exists, pods without requests are rejected unless a LimitRange supplies defaults.

Related failure modes:
- **Config change ignored** -> env vars from ConfigMap are read once at start -> roll pods via checksum annotation or versioned ConfigMap names.
- **Data loss on PVC deletion** -> StorageClass `reclaimPolicy: Delete` -> use Retain for important data and back up independently.

## 1. Stateless Deployment

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: orders
  labels: {app.kubernetes.io/name: orders}
spec:
  replicas: 3
  revisionHistoryLimit: 5
  progressDeadlineSeconds: 300
  minReadySeconds: 10
  strategy:
    type: RollingUpdate
    rollingUpdate: {maxSurge: 1, maxUnavailable: 0}
  selector:
    matchLabels: {app.kubernetes.io/name: orders}
  template:
    metadata:
      labels: {app.kubernetes.io/name: orders}
    spec:
      serviceAccountName: orders
      automountServiceAccountToken: false
      terminationGracePeriodSeconds: 45
      securityContext:
        runAsNonRoot: true
        seccompProfile: {type: RuntimeDefault}
      topologySpreadConstraints:
        - maxSkew: 1
          topologyKey: topology.kubernetes.io/zone
          whenUnsatisfiable: ScheduleAnyway
          labelSelector:
            matchLabels: {app.kubernetes.io/name: orders}
        - maxSkew: 1
          topologyKey: kubernetes.io/hostname
          whenUnsatisfiable: DoNotSchedule
          labelSelector:
            matchLabels: {app.kubernetes.io/name: orders}
      containers:
        - name: orders
          image: registry.example.com/orders@sha256:<digest>
          ports: [{name: http, containerPort: 8080}]
          envFrom: [{configMapRef: {name: orders-config}}]
          resources:
            requests: {cpu: 250m, memory: 256Mi}
            limits: {memory: 512Mi}
          startupProbe:
            httpGet: {path: /healthz, port: http}
            periodSeconds: 5
            failureThreshold: 24
          readinessProbe:
            httpGet: {path: /ready, port: http}
            periodSeconds: 5
            failureThreshold: 3
          livenessProbe:
            httpGet: {path: /healthz, port: http}
            periodSeconds: 10
            timeoutSeconds: 2
            failureThreshold: 3
          lifecycle:
            preStop:
              sleep: {seconds: 10}
          securityContext:
            allowPrivilegeEscalation: false
            readOnlyRootFilesystem: true
            capabilities: {drop: ["ALL"]}
```
The built-in `sleep` preStop action is stable from Kubernetes 1.34 (beta and enabled by default from 1.30); on older clusters use `exec: {command: ["sleep", "10"]}`, which needs a `sleep` binary in the image. The startup probe allows up to 120 s of boot before liveness takes over. `readOnlyRootFilesystem: true` needs an `emptyDir` mounted at every path the app writes (commonly `/tmp`); without it the container fails at start with permission errors.

## 2. PodDisruptionBudget and HPA

```yaml
apiVersion: policy/v1
kind: PodDisruptionBudget
metadata: {name: orders}
spec:
  maxUnavailable: 1
  selector:
    matchLabels: {app.kubernetes.io/name: orders}
---
apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata: {name: orders}
spec:
  scaleTargetRef: {apiVersion: apps/v1, kind: Deployment, name: orders}
  minReplicas: 3
  maxReplicas: 20
  metrics:
    - type: Resource
      resource:
        name: cpu
        target: {type: Utilization, averageUtilization: 70}
  behavior:
    scaleDown:
      stabilizationWindowSeconds: 300
```
When an HPA owns replicas, remove `replicas` from the Deployment applied by GitOps or every sync resets the scale.

## 3. Namespace guardrails

```yaml
apiVersion: v1
kind: ResourceQuota
metadata: {name: team-quota, namespace: team-a}
spec:
  hard:
    requests.cpu: "20"
    requests.memory: 40Gi
    limits.memory: 80Gi
    persistentvolumeclaims: "20"
---
apiVersion: v1
kind: LimitRange
metadata: {name: defaults, namespace: team-a}
spec:
  limits:
    - type: Container
      defaultRequest: {cpu: 100m, memory: 128Mi}
      default: {memory: 256Mi}
      max: {memory: 4Gi}
```

## 4. Zonal storage that binds where the pod lands

```yaml
apiVersion: storage.k8s.io/v1
kind: StorageClass
metadata: {name: ssd-retain}
provisioner: <csi-driver-name>
reclaimPolicy: Retain
allowVolumeExpansion: true
volumeBindingMode: WaitForFirstConsumer
```

## 5. CronJob that never overlaps and cleans up

```yaml
apiVersion: batch/v1
kind: CronJob
metadata: {name: nightly-report}
spec:
  schedule: "0 2 * * *"
  timeZone: "Etc/UTC"
  concurrencyPolicy: Forbid
  startingDeadlineSeconds: 600
  successfulJobsHistoryLimit: 3
  failedJobsHistoryLimit: 3
  jobTemplate:
    spec:
      backoffLimit: 2
      activeDeadlineSeconds: 3600
      ttlSecondsAfterFinished: 86400
      template:
        spec:
          restartPolicy: Never
          containers:
            - name: report
              image: registry.example.com/report@sha256:<digest>
              resources:
                requests: {cpu: 500m, memory: 512Mi}
                limits: {memory: 1Gi}
```
