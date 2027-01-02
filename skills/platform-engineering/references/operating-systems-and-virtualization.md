# Operating Systems and Virtualization for Service Operators

Freshness: Linux facts follow the kernel.org release page and the in-tree cgroup v2 and PSI documentation (longterm kernels listed 2026-12: 7.3, 6.18, 6.12, 6.6, 6.1), systemd `systemd.resource-control` (latest manual) and Kubernetes documentation (cgroup v1 deprecated since v1.35). Windows facts follow Microsoft's Windows Server release information page (updated 2026-12-12) and the Windows containers documentation. Lifecycle dates move; last reviewed 2026-12.

Contents: 1. What the platform must decide - 2. Isolation choices: processes, containers, VMs - 3. Resource control on Linux - 4. Resource control on Windows - 5. Process and service supervision - 6. Images and golden machine builds - 7. Patching and lifecycle - 8. Failure modes and recovery - 9. Verification - 10. Sources - 11. Limitations

Scope: the operating-system and hypervisor layer that a platform team hands to service teams. Profiling and tuning are in the [performance engineering skill](../../performance-engineering/SKILL.md) and [memory and resource management skill](../../memory-resource-management/SKILL.md); container build practice is in the [container engineering skill](../../container-engineering/SKILL.md); pod-level requests and limits are in the [Kubernetes engineering skill](../../kubernetes-engineering/SKILL.md); vulnerability prioritisation is in the [vulnerability management skill](../../vulnerability-management/SKILL.md).

## 1. What the platform must decide

Every golden path implicitly answers these questions; write the answers down so service teams do not rediscover them in incidents:

| Decision | Options | Default to propose and why |
|---|---|---|
| Isolation unit | Process on shared host, container, container in a lightweight VM, full VM, dedicated host | Container on a VM for most stateless services; VM or VM-isolated container where tenants are mutually untrusted |
| OS family and channel | Distribution LTS, vendor enterprise Linux, Windows Server LTSC, Windows Server Annual Channel | One Linux LTS and, only if needed, one Windows LTSC; each extra OS doubles patch, image and tooling work |
| Kernel source | Distribution kernel, kernel.org longterm, cloud-provider kernel | Distribution or provider kernel; kernel.org states it cannot support distribution kernels, so support comes from whoever built it |
| Resource control | Unbounded, rlimits only, cgroup limits, VM sizing | cgroup v2 limits on every service plus VM sizing for blast radius |
| Change model | In-place patching, immutable image replacement, live patching for the gap | Immutable replacement on a fixed cadence; live patching only to shorten exposure before the next replacement |
| Recovery model | Repair the host, replace the host | Replace; repair only for stateful hosts with a documented runbook |

## 2. Isolation choices: processes, containers, VMs

The key question is what shares a kernel. Everything that shares a kernel shares its vulnerabilities, its scheduler and its memory pressure.

| Unit | Shares | Isolation strength | Start time and density | Use when |
|---|---|---|---|---|
| Process under a service manager | Kernel, filesystem, users unless separated | Weak; relies on users, permissions, namespaces if configured | Fastest, densest | Single-purpose host, trusted code, legacy daemons |
| Container (namespaces plus cgroups on Linux; process isolation on Windows) | Host kernel | Moderate; a kernel flaw or privileged container breaks out | Fast, dense | Trusted or same-tenant workloads, standard services |
| Container with VM isolation (Windows Hyper-V isolation, Linux microVM or sandboxed runtimes) | Hypervisor; each container gets its own kernel | Strong, hardware-assisted boundary | Slower start, more memory per unit | Multi-tenant or untrusted code, running a different OS build than the host |
| Full virtual machine | Hypervisor and physical host | Strong; hypervisor escape is the boundary | Slowest, least dense | Different OS, kernel modules, strict tenancy, licensing per VM |
| Dedicated or bare-metal host | Nothing at software level | Strongest; still shares firmware and supply chain | Lowest density | Compliance-driven tenancy, hardware-sensitive performance, nested virtualization |

Facts to carry into decisions:
- Windows process-isolated containers share the host kernel and are blocked from starting when the container image build number differs from the host's (Microsoft documents a Windows Server 2022 image on Windows 11 as the exception). Hyper-V isolation gives each container its own kernel and removes the host-version coupling at the cost of a utility VM per container. Plan Windows host upgrades and image rebuilds together.
- Hypervisor type matters less than its patch cadence and its management plane: compromise of the management plane (virtualization manager, cloud control plane credentials, hypervisor host administrator) reaches every guest, so protect it as the most privileged asset in a virtualized estate (SP 800-125 covers hypervisor security concerns in depth).
- Noisy neighbours exist at every level: containers share page cache and I/O queues; VMs share physical CPU caches, memory bandwidth and storage. Isolation strength is not performance isolation.

## 3. Resource control on Linux

### cgroup v2 is the baseline
- Use a distribution that mounts cgroup v2 by default (`stat -fc %T /sys/fs/cgroup/` returns `cgroup2fs`). Kubernetes lists distributions that do (for example Ubuntu 21.10+, Debian 11+, RHEL 9+) and requires kernel 5.8 or later for its cgroup v2 support. Kubernetes deprecated cgroup v1 in v1.35 and the kubelet refuses to start on a v1 node by default; a v1 fleet is now migration debt.
- Let systemd own the hierarchy (the systemd cgroup driver for container runtimes) so that one manager, not two, writes cgroup files.
- Runtimes must read cgroup v2 limits to size themselves. Kubernetes documents minimum versions (for example OpenJDK 11.0.16 or 15+, Node.js 20.3.0+); older runtimes read host memory and size heaps past the limit, which ends in OOM kills.

### Limits and what happens at them

| Resource | cgroup v2 file | systemd directive | Behaviour at the limit | Operator guidance |
|---|---|---|---|---|
| Memory (soft) | `memory.high` | `MemoryHigh=` | Processes are throttled and reclaimed hard; never triggers the OOM killer by itself | systemd calls this the main mechanism for controlling a unit's memory; set it below `memory.max` so pressure is visible before a kill |
| Memory (hard) | `memory.max` | `MemoryMax=` | OOM killer runs inside the cgroup if usage cannot be reduced | Backstop only; alert on `memory.events` `oom_kill` and `high` counters |
| Whole-workload kill | `memory.oom.group` | `ManagedOOMMemoryPressure=` (pressure-based kill by systemd-oomd) | With `memory.oom.group=1` all tasks in the cgroup die together, avoiding a half-dead service | Enable for multi-process services that cannot run degraded |
| CPU cap | `cpu.max` (`$MAX $PERIOD`, default `max 100000`) | `CPUQuota=` (percent of one CPU) | Throttled for the rest of the period once quota is used | Caps cause latency spikes for bursty, multi-threaded services; prefer weights unless hard caps are contractual |
| CPU share | `cpu.weight` (1-10000, default 100) | `CPUWeight=` | Proportional share only under contention | Default choice for fairness between co-located services |
| Processes/threads | `pids.max` | `TasksMax=` | `fork`/`clone` fails | Stops fork bombs and thread leaks from taking the host |
| I/O | `io.max`, `io.weight` | `IOReadBandwidthMax=`, `IOWeight=` | Throttled per device | Set for batch jobs sharing disks with latency-sensitive services |

Protections (`memory.low`, `memory.min`) can be overcommitted; the kernel only honours them up to what the parent has. Do not treat the sum of protections as a capacity plan.

### Per-process limits (rlimits)
- `RLIMIT_NOFILE` caps file descriptors; hitting it surfaces as `EMFILE` on `accept`, `open` or socket creation. Set it in the unit (`LimitNOFILE=`) or container runtime, sized to peak connections plus files plus headroom, and alert on descriptor usage ratio.
- `RLIMIT_NPROC` counts threads per real user ID, not per service, so two services under one account share it. Give each service its own account.
- `RLIMIT_CORE` at 0 disables core dumps; decide deliberately, because dumps can contain secrets and personal data. If enabled, route them to a protected store with retention.

### OOM behaviour and pressure signals
- The kernel selects an OOM victim by a badness score adjusted by `/proc/<pid>/oom_score_adj` (-1000 to +1000; -1000 disables OOM killing for that task). Reserve negative values for the node agent and service manager; a protected leaking process forces the killer onto innocent ones.
- Docker documents that a container has no resource limits by default and that it lowers the daemon's OOM priority but not containers'. Unbounded containers on a shared host make the host's OOM choice your failure domain.
- Pressure Stall Information (`/proc/pressure/{cpu,memory,io}` and per-cgroup `*.pressure`) reports the share of time tasks stalled; `full` means all non-idle tasks were stalled, i.e. thrashing. Alert on sustained memory and I/O `full` pressure, which warns before OOM kills and before latency SLO breaches. `systemd-oomd` can act on pressure per unit (`ManagedOOMMemoryPressure=kill`).

## 4. Resource control on Windows

- Job objects group processes so limits (for example working set size and priority) and termination apply to the whole tree. With `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, closing the last handle terminates every process in the job; use it so a crashed supervisor does not orphan workers. Nested jobs are available from Windows Server 2012 onward.
- Windows containers isolate the file system, registry, network ports, process and thread IDs and the Object Manager namespace. They still share the host kernel under process isolation; anything that pierces the boundary (host mounts, named pipes, privileged access) needs the same review as a privileged Linux container.
- Service recovery (Service Control Manager recovery actions) restarts services, but combine it with a restart limit and an alert; silent restart loops hide memory leaks.
- Windows Server 2025 and 2022 support hotpatch (security updates applied to in-memory code without a restart) on eligible Azure, Azure Local and Azure Arc-connected configurations. It runs on a quarterly cumulative-update baseline that still needs a restart, followed by two months of hotpatch releases. Plan four reboots a year minimum, not zero.

## 5. Process and service supervision

- Run every long-lived process under a supervisor (systemd unit, Windows service, container runtime with restart policy, orchestrator). Define: start command, user, working directory, environment source, resource limits, restart policy with a limit, stop timeout and dependency ordering.
- Graceful stop: the service must handle the stop signal (`SIGTERM` on Linux, service stop control on Windows) by refusing new work, draining in-flight requests and exiting before the supervisor's stop timeout, after which it is killed. Align that timeout with load-balancer deregistration and orchestrator grace periods.
- Health is three signals: the process exists (supervisor), it can serve (readiness), it is making progress (liveness or watchdog). A process-exists check alone misses deadlocks.
- Log to stdout/stderr or the system journal/event log and ship centrally; do not write unbounded log files to the root volume. A full root filesystem stops logging, package management and often the service itself.
- Time sync (chrony, Windows Time service) is a dependency of TLS, tokens, distributed tracing and leases; monitor offset as a service health signal.

## 6. Images and golden machine builds

- Build VM images and container base images from code (Packer templates, image pipelines, Dockerfiles) in CI, not by hand on a running host. Each image carries its OS version, patch level, build timestamp and source commit as metadata.
- Harden in the image: remove unused packages and services, disable password SSH, set audit and logging agents, apply the organisation's benchmark profile. Keep secrets out of images; inject them at boot from a secret manager bound to the instance identity.
- Per-instance configuration belongs in boot-time configuration (cloud-init, unattend files, instance metadata) and must be idempotent, so a rebooted or replaced instance converges to the same state.
- Scan images for vulnerabilities at build and continuously after publication, because an image that was clean at build becomes vulnerable as advisories appear.
- Set an image maximum age (for example 30 days for internet-facing fleets); instances older than the newest approved image by more than the window are replaced, not patched in place.
- Keep the last known good image available for rollback and test that rollback path.

## 7. Patching and lifecycle

NIST SP 800-40 Rev. 4 (April 2022) frames patching as preventive maintenance with a defined enterprise strategy; the operational translation for a platform team:

1. Inventory: know every OS, kernel and hypervisor version in the estate, including appliances and the hypervisor hosts themselves.
2. Lifecycle calendar: track vendor end-of-support dates and plan upgrades a year ahead. Examples as of 2026-12: Windows Server 2016 extended support ends 2027-01-12; Windows Server 2019 ends 2029-01-09; Windows Server 2022 ends 2031-10-14; Windows Server 2025 mainstream ends 2029-11-13. Ubuntu LTS releases get 5 years of standard security maintenance for the Main repository, extendable through Ubuntu Pro. Kernel.org longterm branches carry projected end-of-life dates (6.1 and 6.6 projected Dec 2027).
3. Rings: canary hosts, then a small production ring, then the fleet, each with a soak period and automated health gates. Hypervisor hosts patch by evacuating (live migration or draining) before reboot.
4. Cadence and emergency path: a routine cadence (for example monthly image rebuild and replacement) plus an emergency path for actively exploited vulnerabilities, with a documented maximum exposure window agreed with security.
5. Reboot management: a patch is not applied until the running kernel or binary is the patched one. Report "pending reboot" as unpatched. Linux kernel livepatching and Windows hotpatch shorten exposure but do not replace reboots: kernel livepatch can only redirect traceable functions, and Windows hotpatch still needs the quarterly baseline restart.
6. Verify: confirm running versions after rollout from telemetry, not from the patch tool's job status.

Unsupported OS versions are a risk decision, not an operational default: if one must remain, record the owner, compensating controls (network isolation, extended security updates), and the retirement date.

## 8. Failure modes and recovery

| Symptom | Likely cause | Recovery and prevention |
|---|---|---|
| Service killed with exit code 137 or `oom_kill` in `memory.events` | Hard memory limit reached; runtime ignoring cgroup limit; leak | Set `memory.high` below `memory.max`, upgrade runtime to a cgroup-v2-aware version, cap heap explicitly, fix leak with profiling |
| p99 latency spikes every 100 ms window, CPU usage looks low | CPU quota throttling (`cpu.stat` `nr_throttled` rising) | Raise or remove `cpu.max`, use `cpu.weight`, reduce thread count to match quota |
| `EMFILE` / "too many open files" | `RLIMIT_NOFILE` too low or descriptor leak | Raise limit in unit file, alert on usage ratio, find leak with `ls /proc/<pid>/fd` |
| Host unresponsive, random processes killed | Unbounded workloads and host-level OOM | Limits on every workload, reserved memory for system components, pressure-based alerting |
| Windows container fails to start after host update | Process-isolated image build number no longer matches host | Rebuild image on matching base, or use Hyper-V isolation; upgrade hosts and images as one change |
| Node agent or monitoring breaks after OS upgrade | Agent reads cgroup v1 paths | Upgrade agents before flipping cgroup version; test on canary ring |
| Fleet reports patched but exposure persists | Reboot pending; live patch not covering the vulnerable function | Report running kernel/build, enforce reboot within the window |
| Disk full on root volume | Unrotated logs, core dumps, container image cache | Separate volumes for data and logs, log rotation, image garbage collection, alert at 80% |
| Hypervisor host failure takes many services down | Anti-affinity missing; replicas on same host or rack | Anti-affinity rules, spread across failure domains, test host evacuation |
| Drifted hosts behave differently | Manual changes on long-lived hosts | Immutable replacement, drift detection, rebuild rather than repair |

Recovery order for a misbehaving host: drain it from traffic, capture diagnostics (logs, `dmesg`/event log, pressure and cgroup stats) to durable storage, then replace it from the current image. Investigate the captured data offline; do not debug on a host still serving users.

## 9. Verification

Before a base image, OS version or host configuration becomes the default:
1. cgroup and runtime check: on a canary, confirm `cgroup2fs`, that each service's effective limits match the declared ones, and that language runtimes report the container limit, not host memory.
2. Memory limit test: drive a service past `memory.high` and then `memory.max`; confirm throttling is observable, the OOM kill is contained to the service, the supervisor restarts it within its limit, and alerts fire.
3. CPU throttle test: run a load test with the intended `cpu.max`; record throttled periods and p99 latency against the SLO.
4. Limit exhaustion: exceed file descriptor and process limits in a test environment; confirm clear errors and alerts rather than host failure.
5. Graceful shutdown: send the stop signal under load; confirm zero failed in-flight requests within the stop timeout.
6. Patch drill: roll a patch through all rings with health gates; confirm running versions from telemetry and that rollback to the previous image works.
7. Host loss: terminate or evacuate a hypervisor host; confirm replicas survive and capacity recovers within the recovery objective.
8. Windows containers: confirm host and image build compatibility for every supported host version before a host upgrade.

Record results with the image version so later regressions can be compared.

## 10. Sources

- Linux kernel: cgroup v2 administration guide https://docs.kernel.org/admin-guide/cgroup-v2.html; PSI https://docs.kernel.org/accounting/psi.html; livepatch https://docs.kernel.org/livepatch/livepatch.html; release and longterm list https://www.kernel.org/category/releases.html.
- Linux man-pages: `getrlimit(2)` https://man7.org/linux/man-pages/man2/getrlimit.2.html; `proc_pid_oom_score_adj(5)` https://man7.org/linux/man-pages/man5/proc_pid_oom_score_adj.5.html.
- systemd: https://www.freedesktop.org/software/systemd/man/latest/systemd.resource-control.html.
- Kubernetes (`kubernetes-docs`): https://kubernetes.io/docs/concepts/architecture/cgroups/.
- Docker (`docker-docs`): https://docs.docker.com/engine/containers/resource_constraints/.
- Microsoft: Windows Server release information https://learn.microsoft.com/en-us/windows/release-health/windows-server-release-info; job objects https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects; isolation modes https://learn.microsoft.com/en-us/virtualization/windowscontainers/manage-containers/hyperv-container; version compatibility https://learn.microsoft.com/en-us/virtualization/windowscontainers/deploy-containers/version-compatibility; hotpatch https://learn.microsoft.com/en-us/windows-server/get-started/hotpatch.
- Canonical: Ubuntu release cycle https://ubuntu.com/about/release-cycle.
- NIST: SP 800-40 Rev. 4 https://csrc.nist.gov/pubs/sp/800/40/r4/final; SP 800-125 https://csrc.nist.gov/pubs/sp/800/125/final (2011; principles still apply, product details do not).
- Registered sources for related practice: `brendan-gregg-use` (USE method for resource saturation), `google-sre-book`, `nist-sp-800-53` (configuration management and flaw remediation controls).

## 11. Limitations

- Kernel tuning (sysctl, schedulers, huge pages, NUMA), filesystem choice and storage drivers are not covered; use the performance and memory skills and measure.
- Hypervisor products (KVM/QEMU, Hyper-V, VMware ESXi, Xen, cloud hypervisors) are discussed by class only; their configuration maximums, live-migration limits and licensing need product documentation.
- macOS, BSD, mainframe and real-time operating systems are out of scope.
- Lifecycle dates and Windows hotpatch eligibility change; re-check the linked pages before planning upgrades.
- Security hardening benchmarks (CIS, STIG) are referenced as a practice, not reproduced; apply the organisation's chosen profile.
