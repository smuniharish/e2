# Limits, pools and GC tuning

Freshness: verify runtime flags and Kubernetes behaviour against current product documentation; last reviewed 2026-12.

## 1. Container and Kubernetes limits

| Setting | Effect | Guidance |
|---|---|---|
| Memory request | Used by the scheduler to place the pod; reserved on the node | Set near the measured steady-state working set |
| Memory limit | Kernel enforces via cgroups; exceeding it under pressure leads to an OOM kill | Always set in production; headroom above measured peak |
| CPU request | Scheduling and proportional CPU share under contention | Set from measured average usage |
| CPU limit | Enforced by throttling, not killing | Optional; if set, watch throttling metrics because latency suffers |
| Limit without request | Kubernetes copies the limit into the request unless an admission default applies | Be explicit to avoid surprising scheduling |
| Ephemeral storage limit | Exceeding it can cause eviction | Set for workloads writing logs or temp files locally |
| Requests equal to limits for CPU and memory in every container | Guaranteed QoS class; evicted last under node pressure | Use for latency-critical or stateful workloads |

Namespace-level controls: ResourceQuota caps aggregate usage per namespace; LimitRange sets defaults and min/max per container. Use them to prevent one team or tenant from exhausting a cluster.

Diagnosing an OOM kill:
```bash
kubectl describe pod <pod> | grep -A3 "Last State"     # Reason: OOMKilled, Exit Code: 137
kubectl top pod <pod> --containers                      # requires metrics-server
```
Check the trend of container working-set memory before the kill. A sudden spike suggests a large transient allocation; a slow ramp suggests a leak.

## 2. Runtime memory inside containers

- **JVM**: modern JVMs detect cgroup limits. Prefer `-XX:MaxRAMPercentage=<n>` over a fixed `-Xmx` so the heap scales with the limit; leave room for metaspace, thread stacks, code cache, direct buffers and GC structures. Print the effective value with `java -XX:+PrintFlagsFinal -version | grep -i maxheapsize` inside the container.
- **Go**: set a soft memory limit with `GOMEMLIMIT` (Go 1.19+) somewhat below the container limit so the GC works harder before the kernel kills the process; `GOGC` controls the growth ratio between collections.
- **.NET**: the GC respects container limits; `GCHeapHardLimit` or `GCHeapHardLimitPercent` can cap it explicitly; server vs workstation GC changes footprint.
- **Node.js**: `--max-old-space-size=<MiB>` caps the V8 old generation; it does not cover buffers allocated outside the V8 heap. Without the flag, recent versions size the default from the memory available to the process (including cgroup limits), capped at a few GiB on 64-bit systems; recent releases (for example 22.21 LTS and later) also accept `--max-old-space-size-percentage=<n>%`. Set the value explicitly and log the effective limit (`v8.getHeapStatistics().heap_size_limit`) at startup.
- **Python**: no heap ceiling flag; bound data structures in code and rely on the container limit as the final guard.
- **Native**: allocator settings (for example arena counts in glibc malloc, or jemalloc/tcmalloc options) affect fragmentation and RSS retention.

## 3. Pool configuration checklist

For any pool (database, HTTP client, thread, buffer):
- [ ] Maximum size derived from demand (Little's law) and capped by the downstream global limit divided by instance count at maximum scale-out.
- [ ] Minimum or idle size small enough not to hold scarce downstream connections when idle.
- [ ] Acquisition timeout shorter than the request deadline; exhaustion surfaces as a clear, retryable error.
- [ ] Idle timeout and maximum lifetime below any server-side or load-balancer idle cut-off so the client does not reuse dead connections.
- [ ] Validation on borrow or periodic health checks for long-lived connections.
- [ ] Return-to-pool on every path, enforced by scoped acquisition; leak detection threshold enabled where the library supports it.
- [ ] Metrics: active, idle, pending waiters, wait time, creation failures, timeouts.
- [ ] Per-tenant or per-endpoint partitioning (bulkheads) when one consumer could starve the rest.

Worked example: database allows 500 connections; 40 instances at maximum scale; reserve 50 for admin and migrations. Per-instance maximum = (500 - 50) / 40 = 11. If Little's law says an instance needs 20 concurrent queries at peak, the design must change (fewer, larger instances, a connection proxy, query latency reduction or caching) rather than oversizing pools.

## 4. Cache sizing

- Bound by entry count or by estimated weight in bytes; weight is safer when value sizes vary widely.
- Expected hit rate should justify the memory: measure with production key distributions.
- Combine maximum size with TTL for freshness; TTL alone does not bound memory under high key churn.
- Protect against cache stampede on expiry: request coalescing, early probabilistic refresh, or stale-while-revalidate.
- Account per-instance caches in the container memory budget: cache maximum + working set + runtime overhead < limit.

## 5. GC tuning principles

1. Fix leaks and reduce allocation rate first; tuning cannot fix retention.
2. State one primary goal: pause latency (p99 pause), throughput (fraction of time not in GC) or footprint (RSS).
3. Collect baseline GC logs or metrics under representative load: pause distribution, collection frequency, heap after GC, allocation rate, promotion rate.
4. Change one parameter at a time; rerun the same load; compare distributions, not averages.
5. Typical levers: heap size (larger means fewer collections and more memory), collector choice (low-pause collectors trade CPU and memory for shorter pauses), young generation sizing (short-lived objects die young), target-pause settings where the collector supports them, and soft memory limits for runtimes that provide them.
6. Keep total memory (heap plus native) under the container limit at every setting tested.
7. Record final settings and the measurements that justify them next to the deployment configuration.

## 6. OS resource limits

| Resource | Check | Typical issue |
|---|---|---|
| File descriptors | `ulimit -n`, `/proc/<pid>/limits` | Sockets not closed; limit too low for connection count |
| Processes/threads | `ulimit -u`, `/proc/<pid>/status` Threads | Thread-per-task designs; leaked threads |
| Ephemeral ports | `sysctl net.ipv4.ip_local_port_range`, count of lines from `ss -tan state time-wait` | New connection per request without keep-alive |
| Memory maps | `sysctl vm.max_map_count` | Some databases and search engines require higher values |
| inotify watches | `sysctl fs.inotify.max_user_watches` | File watchers in development tools or sidecars |

Raise limits only after confirming the demand is legitimate and bounded; a leak will exhaust any limit eventually.
