# Kubernetes Hardening Reference

Freshness: verify field availability and defaults against the Kubernetes documentation for your cluster version; last reviewed 2026-12.

## 1. securityContext fields
| Field | Level | Recommended value | Effect |
|---|---|---|---|
| `runAsNonRoot` | pod or container | `true` | Kubelet refuses to start a container whose effective UID is 0 |
| `runAsUser` / `runAsGroup` | pod or container | non-zero numeric IDs | Explicit identity; must match file ownership in the image |
| `fsGroup` | pod | numeric group | Group ownership applied to supported volumes |
| `allowPrivilegeEscalation` | container | `false` | Sets no_new_privs; blocks setuid escalation |
| `privileged` | container | unset or `false` | Privileged disables most isolation |
| `readOnlyRootFilesystem` | container | `true` | Prevents writes outside explicit volumes |
| `capabilities.drop` | container | `["ALL"]` | Removes default capabilities |
| `capabilities.add` | container | only `NET_BIND_SERVICE` if needed | Restricted profile allows only this addition |
| `seccompProfile.type` | pod or container | `RuntimeDefault` | Syscall filtering by the runtime default profile |
| `appArmorProfile.type` | pod or container | `RuntimeDefault` | LSM confinement on AppArmor hosts |
| `seLinuxOptions` | pod or container | leave default type | Custom user or role is forbidden by Baseline |
| `procMount` | container | `Default` | Keeps /proc masking |
| `hostNetwork`, `hostPID`, `hostIPC` | pod | unset or `false` | Sharing host namespaces breaks isolation |
| `automountServiceAccountToken` | pod or SA | `false` unless API access needed | Removes credential from filesystem |

## 2. RBAC audit queries
List cluster-wide bindings and who holds `cluster-admin`:
```bash
kubectl get clusterrolebindings -o json \
  | jq -r '.items[] | select(.roleRef.name=="cluster-admin") | .metadata.name + " -> " + ([.subjects[]? | .kind + ":" + .name] | join(", "))'
```
Find roles granting dangerous verbs or resources:
```bash
kubectl get clusterroles,roles -A -o json | jq -r '
  .items[] as $r | $r.rules[]? |
  select((.verbs | index("*") or index("escalate") or index("bind") or index("impersonate"))
      or (.resources | index("*") or index("secrets") or index("nodes/proxy") or index("pods/exec") or index("persistentvolumes"))) |
  "\($r.kind)/\($r.metadata.namespace // "-")/\($r.metadata.name): verbs=\(.verbs) resources=\(.resources)"'
```
Check effective rights of a subject:
```bash
kubectl auth can-i --list --as=system:serviceaccount:payments:api -n payments
kubectl auth can-i create pods --as=alice --as-group=dev-team -n payments
```
Escalation-relevant rights to flag in review:
- get, list or watch on `secrets` (list and watch return contents).
- create on `pods` or any workload controller (implies access to all namespace secrets and service accounts).
- create on `pods/exec`, `pods/attach`, `pods/portforward`.
- any verb on `nodes/proxy` (kubelet API, bypasses audit and admission).
- `escalate`, `bind`, `impersonate` verbs.
- create on `persistentvolumes` (hostPath).
- update or patch on `validatingwebhookconfigurations` or `mutatingwebhookconfigurations` (can disable policy).
- create `serviceaccounts/token` (mint tokens for other identities).
- `certificatesigningrequests` approval rights.

## 3. Admission policy examples
ValidatingAdmissionPolicy (CEL, built in; `admissionregistration.k8s.io/v1` in recent versions) requiring images from an internal registry and forbidding the `latest` tag:
```yaml
apiVersion: admissionregistration.k8s.io/v1
kind: ValidatingAdmissionPolicy
metadata:
  name: trusted-registry
spec:
  failurePolicy: Fail
  matchConstraints:
    resourceRules:
      - apiGroups: [""]
        apiVersions: ["v1"]
        operations: ["CREATE", "UPDATE"]
        resources: ["pods"]
  validations:
    - expression: >-
        object.spec.containers.all(c, c.image.startsWith('registry.example.com/'))
        && (!has(object.spec.initContainers) || object.spec.initContainers.all(c, c.image.startsWith('registry.example.com/')))
      message: "Images must come from registry.example.com"
    - expression: "object.spec.containers.all(c, !c.image.endsWith(':latest'))"
      message: "The latest tag is not allowed"
---
apiVersion: admissionregistration.k8s.io/v1
kind: ValidatingAdmissionPolicyBinding
metadata:
  name: trusted-registry-binding
spec:
  policyName: trusted-registry
  validationActions: [Deny]
  matchResources:
    namespaceSelector:
      matchExpressions:
        - key: kubernetes.io/metadata.name
          operator: NotIn
          values: [kube-system]
```
Signature verification requires a webhook-based engine (see the supply chain skill reference); CEL policies cannot verify signatures.

Limits of this example: an image reference with no tag (`registry.example.com/app`) resolves to `latest` and passes the second rule, and the tag rule does not check `initContainers` or `ephemeralContainers`. Where reproducibility matters, require a digest (`c.image.contains('@sha256:')`) across all container lists instead of banning one tag. Roll the binding out with `validationActions: [Warn, Audit]` before `Deny`.

## 4. Node, kubelet and control plane
- Kubelet: `authentication.anonymous.enabled: false`, `authentication.webhook.enabled: true`, `authorization.mode: Webhook`, read-only port disabled (`readOnlyPort: 0`), `protectKernelDefaults: true` where the node is tuned accordingly, certificate rotation enabled.
- API server: anonymous auth limited, audit policy configured with request-level logging for secrets access metadata (not bodies) and RequestResponse for RBAC changes, admission plugins including NodeRestriction.
- Etcd: client and peer TLS, access limited to the API server, encrypted backups, encryption at rest for Secrets via KMS provider.
- Nodes: minimal OS, automatic security updates with controlled reboot, no SSH by default (use break-glass), instance metadata protected (IMDSv2 with hop limit 1 on AWS; equivalent restrictions elsewhere) so pods cannot steal node credentials.
- Managed clusters: private API endpoint or IP allow-list, provider workload identity instead of node role credentials for pods.

## 5. Runtime detection signals
| Signal | Source | Why |
|---|---|---|
| `pods/exec` or `attach` in production namespaces | API audit log | Interactive access is unusual |
| New ClusterRoleBinding or RoleBinding to powerful roles | API audit log | Privilege escalation or persistence |
| Privileged pod or hostPath creation | Admission and audit logs | Escape preparation |
| Service account token used from outside the cluster network | API audit log source IPs | Token theft |
| Shell spawned in a container without shells expected | Runtime sensor (eBPF-based tools) | Post-exploitation |
| Writes to `/etc`, binaries or `/proc/sys` | Runtime sensor | Tampering |
| Outbound connections to unusual destinations or metadata address | Network flow logs, sensor | Exfiltration, credential theft |
| Crypto-mining CPU pattern | Metrics | Abuse |
Map detections to adversary technique identifiers for container and cloud matrices so coverage gaps are visible.

## 6. Review checklist
- [ ] Every application namespace has PSA `enforce: restricted` (or documented Baseline exception).
- [ ] No workload sets `privileged`, host namespaces, hostPath or added capabilities outside system namespaces.
- [ ] All containers: numeric non-root UID, read-only root FS, `allowPrivilegeEscalation: false`, drop ALL, seccomp RuntimeDefault, limits set.
- [ ] Images pinned by digest from approved registries, scanned, signed and verified at admission.
- [ ] Each workload has its own service account; token automount disabled unless needed.
- [ ] No non-system subject has cluster-wide secret read, pod create, escalation verbs or `nodes/proxy`.
- [ ] Human access via identity-provider groups; nobody in `system:masters`; break-glass audited.
- [ ] Default-deny ingress and egress per namespace; DNS and required flows allowed; metadata blocked.
- [ ] Secrets encrypted at rest; external store preferred; no Secret manifests in Git in plaintext.
- [ ] Kubelet and API server hardened; audit logs shipped; detection rules tested.
- [ ] Container runtime and node kernel patched within policy.
