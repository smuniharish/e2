# Java Engineering: key concepts, implementation patterns, troubleshooting

Detail moved out of [SKILL.md](../SKILL.md) so the skill stays small enough to load in full. Read it when the task needs it.

## Key concepts

- **Execution model**: `javac` emits bytecode; HotSpot interprets it, profiles hot methods, compiles them with C1 (quick) and then C2 (optimised) under tiered compilation, and deoptimises when speculative assumptions break. Peak performance arrives only after warm-up.
- **Class loading**: bootstrap, platform and application loaders with parent delegation; classes link and initialise lazily on first active use. Each class loader is a separate namespace, so the same class name loaded twice is two types (a source of `ClassCastException` and Metaspace leaks).
- **Memory areas**: the Java heap (young and old generations; G1 divides it into equal-sized regions and treats objects of at least half a region as humongous) plus native memory: Metaspace, code cache, thread stacks, GC data structures, direct and mapped buffers. Container RSS is heap plus all of these.
- **Collectors**: Serial (single-threaded), Parallel (throughput), G1 (balanced and the default; since JDK 27 the default in all environments, where earlier releases chose Serial on machines with one CPU or less than 1792 MB), ZGC (low pause, generational-only since JDK 24) and Shenandoah (low pause; not included in every vendor's build).
- **Generics**: type arguments are erased at compile time and casts are inserted at use sites. Raw types and unchecked casts cause heap pollution that fails later, far from the bug.
- **Modern types**: records (JDK 16), sealed classes and interfaces (JDK 17), pattern matching for `instanceof` (JDK 16), record patterns and pattern matching for `switch` (JDK 21), unnamed variables and patterns `_` (JDK 22). Primitive types in patterns remain a preview feature as of JDK 27.
- **Java Memory Model**: visibility and ordering come from happens-before edges: monitor unlock before a later lock of the same monitor, `volatile` write before a later read of it, `Thread.start` before the started thread's actions, a thread's actions before another thread's successful `join`, and safe publication of `final` fields once construction completes without `this` escaping.
- **Virtual threads** (final in JDK 21): cheap threads scheduled by the JDK onto carrier platform threads; they unmount on blocking I/O. In JDK 21 to 23 a virtual thread blocking inside `synchronized` pins its carrier; JDK 24 (JEP 491) removed that, leaving pinning for native frames (JNI or FFM calls that call back into blocking Java), blocking during class loading and class initialisation.
- **Structured concurrency** (`StructuredTaskScope`) is still a preview API (seventh preview in JDK 27, with API changes in JDK 25 and 27); scoped values became final in JDK 25.
- **LTS cadence**: LTS releases are 8, 11, 17, 21 and 25; Oracle states the next planned LTS is 29 (September 2027). Feature releases arrive every six months and are superseded by the next one.

## Implementation patterns

Sealed hierarchy, records and an exhaustive switch (JDK 21 or later):
```java
sealed interface PaymentResult permits Approved, Declined, Pending {}
record Approved(String authCode, long amountMinor) implements PaymentResult {
    Approved {
        if (amountMinor <= 0) throw new IllegalArgumentException("amount must be positive");
    }
}
record Declined(String reason) implements PaymentResult {}
record Pending(java.time.Instant retryAt) implements PaymentResult {}

static String describe(PaymentResult r) {
    return switch (r) {                       // no default: the compiler checks exhaustiveness
        case Approved(var code, var amount) -> "approved " + code + " for " + amount;
        case Declined(var reason)           -> "declined: " + reason;
        case Pending p                      -> "retry at " + p.retryAt();
    };
}
```

Virtual threads with bounded downstream concurrency and resource safety (JDK 21 or later):
```java
var dbPermits = new java.util.concurrent.Semaphore(50);   // matches the connection pool size
try (var executor = java.util.concurrent.Executors.newVirtualThreadPerTaskExecutor()) {
    List<java.util.concurrent.Future<Order>> futures = ids.stream()
        .map(id -> executor.submit(() -> {
            dbPermits.acquire();
            try { return repository.load(id); }
            finally { dbPermits.release(); }
        }))
        .toList();
    for (var f : futures) results.add(f.get());
}   // close() waits for submitted tasks to finish
```

Container JVM flags (adjust the percentage from measured native overhead):
```text
JAVA_TOOL_OPTIONS="-XX:MaxRAMPercentage=70 -XX:+ExitOnOutOfMemoryError
  -XX:+HeapDumpOnOutOfMemoryError -XX:HeapDumpPath=/dumps
  -Xlog:gc*,safepoint:file=/logs/gc.log:time,uptime,level,tags:filecount=5,filesize=20m"
```

Hardened XML parsing and a deserialization filter:
```java
var dbf = javax.xml.parsers.DocumentBuilderFactory.newInstance();
dbf.setFeature("http://apache.org/xml/features/disallow-doctype-decl", true);
dbf.setXIncludeAware(false);
dbf.setExpandEntityReferences(false);

var filter = java.io.ObjectInputFilter.Config.createFilter(
    "com.example.dto.*;java.base/*;!*;maxdepth=10;maxrefs=1000;maxbytes=65536");
objectInputStream.setObjectInputFilter(filter);
```

Reproducible Maven archives and dependency convergence:
```xml
<properties>
  <maven.compiler.release>21</maven.compiler.release>
  <project.build.outputTimestamp>2026-12-01T00:00:00Z</project.build.outputTimestamp>
</properties>
<!-- maven-enforcer-plugin with <dependencyConvergence/> and <requireJavaVersion> rules -->
```
Detailed GC log reading, profiling procedures and Kotlin practice are in the reference files.

## Troubleshooting

- Hung or slow process: `jcmd <pid> Thread.print` three times a few seconds apart; with virtual threads use `jcmd <pid> Thread.dump_to_file -format=json <file>`, which includes them.
- CPU hot spot: `jcmd <pid> JFR.start duration=60s settings=profile filename=rec.jfr`, then `jfr print --events jdk.ExecutionSample rec.jfr` or open it in JDK Mission Control; use async-profiler when native or kernel frames matter.
- Memory growth: `jcmd <pid> GC.class_histogram` twice under load; `jcmd <pid> GC.heap_dump <file>` (pauses the process and contains sensitive data) for retention paths.
- Native growth: start with `-XX:NativeMemoryTracking=summary`, take `jcmd <pid> VM.native_memory baseline` then `VM.native_memory summary.diff`.
- Flag confusion: `jcmd <pid> VM.flags` and `VM.command_line` show what is in effect; `-XX:+PrintFlagsFinal` lists the values ergonomics chose.
