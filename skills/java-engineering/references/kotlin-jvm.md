# Kotlin on the JVM

Freshness: last reviewed 2026-12 against the Kotlin documentation (K2 compiler, the default since Kotlin 2.0) and current kotlinx.coroutines and kotlinx.serialization releases. Compiler options and annotation handling change between Kotlin releases; check the "What's new" page for the version in `libs.versions.toml`.

## 1. Null safety at Java boundaries

Kotlin types are non-null unless marked `?`. Values coming from Java without nullability annotations have **platform types** (shown as `String!` in diagnostics): the compiler lets you treat them as either nullable or non-null and inserts no check until the value is used, so a Java `null` surfaces as a `NullPointerException` at the Kotlin use site or as an `IllegalStateException`/`NullPointerException` from a generated parameter check.

Rules:
- Declare the type explicitly at the boundary so the decision is visible and checked once:
```kotlin
val header: String? = request.getHeader("X-Tenant")       // Java API, may return null
val tenant: String = header ?: throw BadRequest("missing tenant")
```
- Annotate Java code you own with a nullability annotation set Kotlin understands (JSpecify, JetBrains, and several others); Kotlin then exposes real nullable or non-null types. Strictness for each annotation family depends on the compiler version and flags such as `-Xjsr305=strict` (for JSR-305 meta-annotations used by Spring); confirm the default for your version.
- Avoid `!!` except where an invariant is proven nearby; each one is a deliberate crash site.
- `lateinit var` trades a compile-time check for `UninitializedPropertyAccessException`; prefer constructor injection or `by lazy` for computed values.
- Reflection-based libraries can write `null` into non-null properties (see section 5).

## 2. Coroutines and structured concurrency

Coroutines run inside a `CoroutineScope`; children are tied to their parent `Job`, so a scope finishes only when all children finish, and a failure cancels siblings and propagates up.

```kotlin
suspend fun loadDashboard(userId: String): Dashboard = coroutineScope {
    val profile = async { profileClient.get(userId) }       // child 1
    val orders = async { orderClient.recent(userId) }       // child 2
    Dashboard(profile.await(), orders.await())              // failure in either cancels the other
}
```

| Need | Use |
|---|---|
| Parallel decomposition where one failure fails all | `coroutineScope { async ... }` |
| Independent children whose failures are handled individually | `supervisorScope { launch ... }` with per-child handling |
| Blocking JDBC, file or legacy client calls | `withContext(Dispatchers.IO) { ... }` |
| Cap concurrency to a scarce resource | `Dispatchers.IO.limitedParallelism(n)` or a `Semaphore` from kotlinx.coroutines |
| CPU-bound work | `Dispatchers.Default` (sized to CPU cores) |
| Deadline | `withTimeout(2.seconds) { ... }` or `withTimeoutOrNull` |
| Bridge from blocking code (main, tests) | `runBlocking` only at the outermost entry point |
| Expose a suspend API to Java callers | Return a `CompletableFuture` via the `future { }` builder in `kotlinx.coroutines.future` |

Hazards:
- `GlobalScope.launch` and ad-hoc `CoroutineScope(...)` without lifecycle create leaks and lost exceptions; own scopes tied to a component lifecycle and cancel them on shutdown.
- Cancellation is cooperative and delivered as `CancellationException`. `catch (e: Exception)` and `runCatching { }` swallow it, so cancelled work keeps running; rethrow `CancellationException` (or catch narrower types).
- Blocking calls (`Thread.sleep`, JDBC, synchronous HTTP) inside `Dispatchers.Default` or a single-threaded dispatcher starve other coroutines; move them to `Dispatchers.IO`. Its default limit is 64 threads or the number of cores, whichever is larger.
- `runBlocking` inside a coroutine (for example in a request handler) blocks a dispatcher thread and can deadlock.
- Holding a `java.util.concurrent` lock or `synchronized` block across a suspension point is illegal or unsafe; use `kotlinx.coroutines.sync.Mutex` and keep critical sections free of suspension when possible.
- `ThreadLocal` values do not follow a coroutine across threads; use `ThreadLocal.asContextElement()` or the logging library's coroutine context integration (for example MDC context).

Coroutines and virtual threads are complementary: coroutines give structured cancellation in Kotlin code; a virtual-thread executor wrapped with `asCoroutineDispatcher()` can host blocking calls without sizing an IO pool. Measure before replacing `Dispatchers.IO`.

Testing: `kotlinx-coroutines-test` `runTest { }` uses virtual time, so `delay` and timeouts complete instantly; inject dispatchers instead of hard-coding `Dispatchers.IO` so tests can substitute a `StandardTestDispatcher`.

## 3. Java interop

| Kotlin declaration | Java sees | Fix for Java callers |
|---|---|---|
| `companion object { fun of(...) }` | `Foo.Companion.of(...)` | `@JvmStatic` |
| `fun f(a: Int, b: Int = 0)` | Only `f(int, int)` | `@JvmOverloads` |
| `val x = 1` property | `getX()` | `@JvmField` (or `const val` for compile-time constants) |
| Function throwing `IOException` | No `throws` clause; Java cannot catch the checked exception by name | `@Throws(IOException::class)` |
| Top-level functions in `Util.kt` | `UtilKt.f()` | `@file:JvmName("Util")` |
| `suspend fun get(): T` | `Object get(Continuation<? super T>)` | Expose a `CompletableFuture` wrapper |
| `@JvmInline value class Id(val v: Long)` in a signature | Mangled method names | Provide a non-mangled overload or avoid value classes in Java-facing APIs |

Other points:
- Kotlin's `List`, `Map` and `Set` are read-only views, not immutable: Java code (or a cast to `MutableList`) can still mutate the underlying collection. Copy defensively at trust boundaries.
- Kotlin classes and members are `final` by default; frameworks that subclass or proxy (Spring AOP, JPA lazy loading) need the `all-open` compiler plugin (`kotlin("plugin.spring")`) or explicit `open`. JPA entities also need a no-arg constructor (`kotlin("plugin.jpa")`).
- Java functional interfaces accept Kotlin lambdas (SAM conversion); for Kotlin interfaces declare `fun interface` to enable it.

## 4. Gradle Kotlin DSL and toolchains

```kotlin
// build.gradle.kts
plugins {
    alias(libs.plugins.kotlin.jvm)
    alias(libs.plugins.kotlin.serialization)
}

kotlin {
    jvmToolchain(21)                       // compile and test with JDK 21 regardless of the Gradle JDK
    compilerOptions {
        allWarningsAsErrors.set(true)
        freeCompilerArgs.add("-Xjsr305=strict")
    }
}

dependencies {
    implementation(platform(libs.kotlinx.coroutines.bom))
    implementation(libs.kotlinx.coroutines.core)
    implementation(libs.kotlinx.serialization.json)
    testImplementation(libs.kotlinx.coroutines.test)
}

dependencyLocking { lockAllConfigurations() }
tasks.withType<AbstractArchiveTask>().configureEach {
    isPreserveFileTimestamps = false
    isReproducibleFileOrder = true
}
```
```toml
# gradle/libs.versions.toml (versions are illustrative; pin the ones you have tested)
[versions]
kotlin = "x.y.z"
coroutines = "x.y.z"
[libraries]
kotlinx-coroutines-bom = { module = "org.jetbrains.kotlinx:kotlinx-coroutines-bom", version.ref = "coroutines" }
kotlinx-coroutines-core = { module = "org.jetbrains.kotlinx:kotlinx-coroutines-core" }
[plugins]
kotlin-jvm = { id = "org.jetbrains.kotlin.jvm", version.ref = "kotlin" }
```
Notes:
- Keep the Kotlin Gradle plugin, the Kotlin standard library and compiler plugins on the same version; mismatches cause metadata errors such as "Module was compiled with an incompatible version of Kotlin".
- Kotlin and Java sources in one module compile Kotlin first; Java target and Kotlin `jvmTarget` must agree or Gradle reports an inconsistent JVM target error. A toolchain sets both.
- Use `./gradlew dependencies --write-locks` after intentional upgrades and commit `gradle.lockfile`; verify the wrapper with `distributionSha256Sum`.

## 5. kotlinx.serialization versus reflection-based JSON

| Aspect | kotlinx.serialization | Jackson with jackson-module-kotlin | Gson |
|---|---|---|---|
| Mechanism | Compiler plugin generates serializers at build time | Runtime reflection plus `kotlin-reflect` to read constructor parameters | Runtime reflection, bypasses constructors |
| Non-null and default values | Enforced: missing non-null field without default fails; defaults applied | Honoured when the Kotlin module is registered | Not honoured: can store `null` in non-null properties and skip defaults |
| Polymorphism | Explicit `sealed` hierarchies or registered subclasses only | Annotations; default typing is a deserialization attack surface | Custom adapters |
| Startup and native images | No reflection | Reflection metadata required | Reflection metadata required |

```kotlin
@Serializable
data class OrderEvent(val id: String, val amountMinor: Long, val currency: String = "EUR")

val json = Json { ignoreUnknownKeys = true }       // tolerate new producer fields
val event = json.decodeFromString<OrderEvent>(payload)
```
Pitfalls: `encodeDefaults` is false by default, so fields equal to their default are omitted from output (surprising for consumers in other languages); renaming a property breaks the wire format unless `@SerialName` is used; for Jackson, forgetting to register the Kotlin module (`jacksonObjectMapper()`) causes "no creators" errors or silently uses defaults.

## 6. Kotlin-specific pitfalls

- `data class` `equals`/`hashCode` compare arrays by reference; use `List` or override.
- `data class` `copy()` and component functions are public API: adding a constructor parameter is a binary-incompatible change for Java and Kotlin callers.
- `==` is structural equality (calls `equals`); `===` is identity. Comparing boxed platform numbers with `===` is unreliable.
- `object` declarations and companion state are JVM singletons: shared mutable state in them needs the same thread-safety as Java statics.
- `Sequence` is lazy and single-pass in many sources; `List` operations allocate a new list per step. Choose deliberately in hot paths.
- `use { }` is Kotlin's try-with-resources for `Closeable`/`AutoCloseable`; forgetting it leaks resources exactly as in Java.
- Extension functions are resolved statically by declared type; they do not override members and cannot be polymorphic.
- Scope functions (`let`, `apply`, `also`, `run`) nested several deep hide which receiver `this` or `it` refers to; limit nesting.
- `inline` functions with reified types are copied into call sites; changing their body requires recompiling callers in other modules.
