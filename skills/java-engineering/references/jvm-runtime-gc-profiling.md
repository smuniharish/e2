# JVM runtime, GC and profiling

Freshness: last reviewed 2026-12 against JDK 25 (LTS) and JDK 27 documentation and JEPs. Log formats and defaults change between releases; confirm against the `java` tool reference and GC tuning guide for the release in use.

## 1. Heap and native sizing in containers

Current LTS JVMs read cgroup memory and CPU limits and size themselves from them. Inspect what ergonomics chose inside the real container, not on a laptop:
```text
java -XX:+PrintFlagsFinal -version | grep -E "MaxHeapSize|MaxRAMPercentage|UseG1GC|UseSerialGC|ActiveProcessorCount"
java -XshowSettings:system -version          # shows the container limits the JVM detected (Linux)
```

Budget RSS explicitly. Worked example for a 2 GiB limit:

| Component | How to measure | Example |
|---|---|---|
| Java heap ceiling | `MaxRAMPercentage=65` of 2048 MiB | 1331 MiB |
| Metaspace + class space | NMT `Class` | 120 MiB |
| Code cache | NMT `Code` | 60 MiB |
| Thread stacks (platform threads) | NMT `Thread`; about 1 MiB reserved each, committed lazily | 80 MiB |
| GC structures | NMT `GC` (G1 remembered sets, ZGC metadata) | 70 MiB |
| Direct and mapped buffers (Netty, NIO) | NMT `Other`, `BufferPoolMXBean` | 150 MiB |
| Malloc by native libraries, glibc arenas | RSS minus NMT total | 80 MiB |
| Total | | about 1891 MiB, leaving about 150 MiB headroom |

The default `MaxRAMPercentage` is 25, which wastes memory in single-process containers; 60 to 75 is common, but only measurement of the non-heap components justifies a value. Set `-Xms` equal to `-Xmx` (or `InitialRAMPercentage` equal to `MaxRAMPercentage`) when predictable footprint matters more than returning memory to the host. Cap off-heap buffers with `-XX:MaxDirectMemorySize` when a library allocates direct memory proportional to load.

Native Memory Tracking (about 5 to 10 percent overhead in summary mode; measure first):
```text
java -XX:NativeMemoryTracking=summary ... &
jcmd <pid> VM.native_memory baseline
# apply load for several minutes
jcmd <pid> VM.native_memory summary.diff
```
A steadily rising `Thread` count points at an unbounded platform-thread pool; rising `Class` after redeploys points at a class loader leak; RSS growing while NMT total is flat points at native libraries or allocator fragmentation (try `MALLOC_ARENA_MAX=2` as an experiment, not a default).

## 2. Unified GC logging

```text
-Xlog:gc*,safepoint:file=/logs/gc.log:time,uptime,level,tags:filecount=5,filesize=20m
```
`gc` alone gives one line per collection; `gc*` adds phases, heap region counts and CPU times. `safepoint` adds time-to-safepoint, which explains pauses that are not GC work.

### Worked example: G1 young pauses turning into full GCs
Excerpt (JDK 21, 4 GiB heap, 2 MiB regions, service p99 alert at 10:15):
```text
[10:14:58.101][2210.4s][info][gc,start] GC(812) Pause Young (Normal) (G1 Evacuation Pause)
[10:14:58.142][2210.4s][info][gc,heap ] GC(812) Eden regions: 610->0(596)
[10:14:58.142][2210.4s][info][gc,heap ] GC(812) Survivor regions: 24->38(77)
[10:14:58.142][2210.4s][info][gc,heap ] GC(812) Old regions: 1180->1196
[10:14:58.142][2210.4s][info][gc,heap ] GC(812) Humongous regions: 210->260
[10:14:58.142][2210.4s][info][gc      ] GC(812) Pause Young (Normal) (G1 Evacuation Pause) 4048M->2988M(4096M) 41.207ms
[10:15:01.377][2213.6s][info][gc,start] GC(813) Pause Young (Concurrent Start) (G1 Humongous Allocation)
[10:15:01.990][2214.2s][info][gc      ] GC(814) Pause Young (Normal) (G1 Evacuation Pause) (Evacuation Failure) 4090M->4070M(4096M) 512.334ms
[10:15:03.020][2215.3s][info][gc,start] GC(815) Pause Full (G1 Compaction Pause)
[10:15:05.871][2218.1s][info][gc      ] GC(815) Pause Full (G1 Compaction Pause) 4094M->2710M(4096M) 2851.019ms
```
Reading it:
1. Humongous regions jump from 210 to 260 within one cycle: objects of at least 1 MiB (half the 2 MiB region) are being allocated at high rate. Humongous objects occupy whole contiguous regions in the old generation and fragment it.
2. `Concurrent Start (G1 Humongous Allocation)` shows marking triggered by humongous allocation, too late to reclaim space before eden fills again.
3. The young pause with an evacuation failure (older releases log `To-space exhausted`) means there was no free region to copy survivors into; the pause balloons to 512 ms.
4. `Pause Full` of 2.85 s is the fallback compaction. After it the heap drops to 2710M, so live data is about 2.7 GiB: the heap has only about 35 percent headroom.

Actions, in order of preference:
- Find the humongous allocator with JFR (`jdk.ObjectAllocationOutsideTLAB` and `jdk.ObjectAllocationSample` events, stack traces) and stop materialising whole payloads (stream them, page them, reuse buffers).
- If large arrays are legitimate, raise `-XX:G1HeapRegionSize` (a power of two; check the allowed range for the release) so they are no longer humongous.
- Increase heap headroom (larger limit or `MaxRAMPercentage`) so live data is under roughly half the heap.
- Only then consider `-XX:InitiatingHeapOccupancyPercent` or `-XX:G1ReservePercent`; G1 adapts IHOP by default.
Verify with the same log over a comparable load window: no `Pause Full`, no evacuation failure, humongous region count stable.

### ZGC lines
ZGC logs per-cycle summaries such as `GC(42) Major Collection (Allocation Rate)` or `Minor Collection (Allocation Rate)` followed by heap before and after. The warning signs are `Allocation Stall` lines (application threads waited for memory; the pause-free promise is broken). The fix is more heap headroom or less allocation, rarely more concurrent GC threads.

### What to extract from any GC log
| Metric | Healthy signal |
|---|---|
| Heap after GC over time | Flat sawtooth floor; a rising floor is retention |
| Pause p99 and max | Within the latency budget |
| GC CPU share (`gc,cpu` user+sys vs wall) | Low single-digit percent for most services |
| Full GCs or allocation stalls | None in steady state |
| Time to safepoint | Small relative to the pause itself |

## 3. JIT and class loading diagnostics

- Warm-up cost: compare latency of the first minutes against steady state; tiered compilation means early requests run interpreted or C1-compiled.
- `-XX:+PrintCompilation` (diagnostic output to stdout) shows methods being compiled and `made not entrant` deoptimisations; repeated deoptimisation of a hot method suggests megamorphic call sites or changing types.
- `jcmd <pid> Compiler.codecache` shows code cache usage; `CodeCache is full. Compiler has been disabled` in logs means performance will collapse; raise `-XX:ReservedCodeCacheSize`.
- `-Xlog:class+load=info` or `-verbose:class` shows which jar each class came from: the fastest way to resolve `NoSuchMethodError` caused by duplicate classes.
- `jcmd <pid> VM.classloader_stats` and `VM.metaspace` show class loader counts and Metaspace per loader.

## 4. JDK Flight Recorder

Always-on low-overhead recording plus on-demand dumps:
```text
-XX:StartFlightRecording=name=bg,settings=default,maxage=6h,maxsize=500m,disk=true,dumponexit=true,filename=/recordings/
jcmd <pid> JFR.dump name=bg filename=/recordings/incident.jfr
jcmd <pid> JFR.start name=prof settings=profile duration=120s filename=/recordings/prof.jfr
jfr summary /recordings/prof.jfr
jfr print --events jdk.GarbageCollection,jdk.VirtualThreadPinned --stack-depth 20 /recordings/prof.jfr
```
Useful events: `jdk.ExecutionSample` (CPU), `jdk.ObjectAllocationSample` (allocation pressure by stack), `jdk.JavaMonitorEnter` and `jdk.ThreadPark` (contention), `jdk.GarbageCollection` and `jdk.GCPhasePause`, `jdk.VirtualThreadPinned` (pinning, with reason and carrier from JDK 24), `jdk.SocketRead`/`jdk.FileRead` (blocking I/O). JDK 25 added experimental CPU-time profiling on Linux (JEP 509) and method timing and tracing (JEP 520); check availability before relying on them. Recordings can contain environment variables, arguments and stack data: treat them as sensitive.

## 5. async-profiler

A sampling profiler that walks Java and native stacks without safepoint bias, useful when time is in JNI, GC threads or the kernel (`asprof` in current releases, `profiler.sh` earlier):
```text
asprof -d 30 -e cpu -f cpu.html <pid>       # also: -e alloc, -e lock
asprof -d 30 -e wall -t -f wall.html <pid>  # wall clock per thread, finds blocking
```
In containers, `perf_event_paranoid` and seccomp settings may block CPU events; fall back to `-e itimer` or JFR.

## 6. Thread dumps and virtual-thread pinning

Procedure for a hang or throughput collapse:
1. Take three dumps 5 to 10 seconds apart: `jcmd <pid> Thread.print -l > td1.txt` (includes owned locks).
2. Look for threads `BLOCKED` on the same monitor across all dumps, deadlock reports at the end of the output, and pools where every worker is `WAITING` on the same queue or connection pool.
3. With virtual threads, `Thread.print` lists platform threads only; use `jcmd <pid> Thread.dump_to_file -format=json /tmp/threads.json` to see virtual threads grouped by container.

Worked example: an order service on JDK 21 moved to `newVirtualThreadPerTaskExecutor()`; throughput falls to roughly the number of CPU cores under load. JFR shows thousands of `jdk.VirtualThreadPinned` events whose stack contains a `synchronized` method in a legacy HTTP client that performs a socket read while holding the monitor. Every carrier (the scheduler defaults to parallelism equal to available processors) is pinned in a blocking read, so no other virtual thread can mount. Fixes, best first: upgrade to JDK 24 or later where `synchronized` no longer pins (JEP 491); or upgrade the library to one that uses `ReentrantLock`; or keep that call on a bounded platform-thread executor. Increasing `-Djdk.virtualThreadScheduler.parallelism` only delays the problem. On JDK 24 and later, remaining pinning comes from native frames and class initialisation; JFR still reports those with the reason.

## 7. Heap dumps

```text
jcmd <pid> GC.heap_dump -all=false /dumps/app.hprof     # live objects only; triggers a full GC
-XX:+HeapDumpOnOutOfMemoryError -XX:HeapDumpPath=/dumps
```
A dump is roughly the size of the live heap, pauses the JVM while written and contains every secret in memory. Analyse with a heap analyser such as Eclipse MAT: open the dominator tree, sort by retained size, and follow the path to GC roots of the largest unexpected retainer. Compare two class histograms taken minutes apart first.

## 8. Startup: CDS and the AOT cache

| JDK | Mechanism | Commands |
|---|---|---|
| 12+ | Default CDS archive for JDK classes | On by default; `-Xshare:off` disables |
| 13+ | Dynamic AppCDS | `-XX:ArchiveClassesAtExit=app.jsa` in a training run, then `-XX:SharedArchiveFile=app.jsa` |
| 19+ | Auto-created archive | `-XX:+AutoCreateSharedArchive -XX:SharedArchiveFile=app.jsa` |
| 24+ | AOT class loading and linking (JEP 483) | `-XX:AOTMode=record -XX:AOTConfiguration=app.aotconf`, then `-XX:AOTMode=create ... -XX:AOTCache=app.aot`, then `-XX:AOTCache=app.aot` |
| 25+ | One-step creation and method profiles (JEPs 514, 515) | `-XX:AOTCacheOutput=app.aot` on the training run, then `-XX:AOTCache=app.aot` |
| 26+ | AOT object caching with any collector, including ZGC (JEP 516) | Same flags |

Rules: the training run must exercise representative startup paths; the cache is valid only for the same JDK build and a compatible class path; build it in the image build stage with the exact runtime image used in production. Measure time to first successful request, not just JVM start.

## 9. Packaging checklist
- `jdeps --ignore-missing-deps --print-module-deps app.jar` gives the module list for `jlink --add-modules ... --strip-debug --no-header-files --no-man-pages --output runtime`.
- `jpackage` (JDK 16 and later) builds platform installers; it is for desktop or server installers, not container images.
- Multi-release jars (`Multi-Release: true`, classes under `META-INF/versions/N/`) let a library ship newer-API implementations while keeping an older baseline; test on each targeted release.
- Run `jdeps --jdk-internals` on every jar before an LTS upgrade; internal APIs are strongly encapsulated since JDK 17.
