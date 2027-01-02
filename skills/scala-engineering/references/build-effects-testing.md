# Build, effects and testing

Freshness: checked against the sbt 2.x documentation, the Cats Effect documentation (getting started and thread model), the Apache Pekko site and the Akka BSL licence FAQ; last reviewed 2027-01. sbt 2.1.x is current at review. Confirm library versions before pinning them.

## 1. sbt
sbt 2.x changes to know when reading older builds:
- Build definitions are written in Scala 3 (the 3.8 line), so build code and plugins must be Scala 3 compatible, and sbt 2 itself needs JDK 17 or later.
- The sbt 0.13 key syntax (`test in Test`, `scalacOptions in Compile`) is removed; use slash syntax (`Test / test`, `Compile / scalacOptions`).
- The `IntegrationTest` configuration is removed; put integration tests in a separate subproject that depends on the main one.
- Plugins must be published for sbt 2; check each entry in `project/plugins.sbt` before upgrading.

Reproducibility rules:
```text
# project/build.properties
sbt.version=2.1.4
```
- Pin the sbt version, plugin versions and Scala versions; avoid dynamic versions (`latest.integration`, `1.+`).
- Use `ThisBuild /` for settings shared across subprojects, and aggregate modules at the root.
- Cache dependency downloads (Coursier cache) in CI keyed on build files.
- Useful tasks: `dependencyTree`, `evicted`, `update`, `+test` (cross), `publishLocal`, `show Compile / dependencyClasspath`.

Mill: builds are defined as modules with explicit task dependencies and aggressive caching. Recent Mill versions advertise declarative configuration files in addition to Scala build scripts; consult the Mill documentation for the version in use rather than assuming a file format. Typical commands: `mill __.compile`, `mill __.test`, `mill show <module>.ivyDeps` (names vary by version).

Scala CLI suits scripts and small tools (`//> using scala 3.x` and `//> using dep ...` directives in source files).

## 2. Formatting and linting
```text
# .scalafmt.conf
version = "<pinned scalafmt version>"
runner.dialect = scala3
maxColumn = 100
rewrite.scala3.convertToNewSyntax = true   # optional, project decision
```
- Pin `version`; unpinned formatters produce churn between developers.
- `sbt scalafmtCheckAll scalafmtSbtCheck` in CI.
- scalafix: semantic rules need SemanticDB (`semanticdbEnabled := true`); useful rules include `OrganizeImports` (built in to recent scalafix), `RemoveUnused` (with the compiler's unused warnings enabled) and migration rules. Run `scalafixAll --check` in CI.
- Compiler warnings: Scala 3 supports `-Werror`, `-Wunused:all`, `-Wvalue-discard`; Scala 2.13 uses `-Xfatal-warnings`, `-Wunused`, `-Xlint`. Tools such as sbt-tpolecat set sensible defaults per version.
- WartRemover adds further checks (for example banning `null`, `asInstanceOf`, `Any` inference) for teams that want them.

## 3. Testing
MUnit (lightweight, good IDE and effect integrations):
```scala
class UserIdSuite extends munit.FunSuite:
  test("parses positive ids"):
    assertEquals(Ids.UserId.parse("42").map(_.value), Right(42L))

  test("rejects zero"):
    assert(Ids.UserId.parse("0").isLeft)
```

ScalaCheck properties (via `munit-scalacheck` or ScalaTest's `ScalaCheckPropertyChecks`):
```scala
import org.scalacheck.Prop.forAll

property("encode then decode is identity"):
  forAll { (s: String) => Codec.decode(Codec.encode(s)) == Right(s) }
```
- Good property candidates: round-trips (codecs, serialisers), invariants (sorted output, balance never negative), model-based comparisons against a simple reference implementation.
- Write custom `Gen`s that reflect real input shapes; report the seed on failure so it can be replayed.

ScalaTest offers several styles (`AnyFunSuite`, `AnyWordSpec`, `AnyFlatSpec`); pick one per project. For effectful code use munit-cats-effect (`CatsEffectSuite`) or ZIO Test (`ZIOSpecDefault`) so tests run inside the runtime instead of blocking with `unsafeRunSync`. Use `TestControl` (Cats Effect) or `TestClock` (ZIO) to test timeouts and retries deterministically.

Integration tests: Testcontainers for Scala to run databases and brokers; separate subproject in sbt 2.

## 4. Effects, Futures and blocking
Cats Effect thread model (from its documentation):
- The runtime has a compute pool sized to the number of CPUs where fibers run, a blocking pool that grows on demand for blocking calls, and dedicated threads for timers and event polling.
- Blocking a compute thread (JDBC, `Thread.sleep`, synchronous HTTP, file I/O, `Await.result`) reduces throughput and, with enough blocking calls, starves the runtime.
- `IO.blocking(thunk)` shifts work to the blocking pool; `IO.interruptible(thunk)` does the same and allows cancellation by interrupting the thread.
- `ExecutionContext.global` is not a good compute pool: it is designed to add threads when it detects blocking (via `blocking {}`), which hides problems and oversubscribes CPUs.
- The runtime can report starvation when the compute pool falls behind; treat the warning as a defect.

ZIO 2 equivalents: `ZIO.attemptBlocking`, `ZIO.attemptBlockingInterrupt`, `ZIO.blocking(effect)`; resources via `ZIO.acquireRelease` and `Scope`; dependency wiring with `ZLayer`.

Futures:
```scala
given ec: ExecutionContext = ExecutionContext.fromExecutorService(
  java.util.concurrent.Executors.newFixedThreadPool(Runtime.getRuntime.availableProcessors())
)
val blockingEc = ExecutionContext.fromExecutorService(
  java.util.concurrent.Executors.newFixedThreadPool(32)   // bounded; matches connection pool size
)
def load(id: Long): Future[User] = Future(jdbcLoad(id))(using blockingEc)
```
- Futures start immediately when created and cannot be cancelled; they memoise results. Retries and timeouts need explicit construction.
- Never `Await.result` inside request handling; only at program edges (main, tests).

Choosing between them:
| Concern | Future | Cats Effect 3 | ZIO 2 |
|---|---|---|---|
| Evaluation | Eager | Lazy description | Lazy description |
| Cancellation | None | Built in, with masking | Built in (interruption) |
| Resource safety | Manual | `Resource`, `bracket` | `Scope`, `acquireRelease` |
| Errors | `Throwable` | `Throwable` plus `EitherT` or typed patterns | Typed error channel `ZIO[R, E, A]` |
| Ecosystem | Standard library, Play, Akka or Pekko | http4s, fs2, doobie, skunk | zio-http, zio-json, ZIO Streams |

Mixing: convert at clear boundaries (`IO.fromFuture(IO(future))`, `ZIO.fromFuture`); do not pass effect values through Future-based APIs.

## 5. Akka licensing and Apache Pekko
- Akka changed from Apache 2.0 to the Business Source License 1.1 for later versions. Under the BSL, production use requires a commercial licence from the vendor (the FAQ describes the terms), and each version converts to Apache 2.0 three years after release.
- Apache Pekko is a fork of Akka 2.6.x, the last Apache-licensed line, maintained by the Apache Software Foundation under Apache 2.0.
- Decision: if you depend on Akka, record the exact version and licence. Options are to remain on Apache-licensed Akka 2.6.x or a BSL release whose three-year change date has passed (neither receives fixes from the vendor; weigh the security risk), buy a licence for current Akka, or migrate to Pekko.

Migration to Pekko (procedure):
1. Inventory Akka modules and third-party libraries that depend on Akka (Akka HTTP, Alpakka, Play versions, persistence plugins).
2. Replace dependencies with `org.apache.pekko` equivalents and rename packages from `akka.` to `org.apache.pekko.`; configuration keys move from `akka { }` to `pekko { }`.
3. Clustered systems and persistence need a migration plan for wire formats and stored events (serializer identifiers, manifests, journal table names); test rolling upgrades in staging, because Akka and Pekko nodes do not form one cluster without specific compatibility steps described in the Pekko documentation.
4. Run the full test suite, then canary.

## 6. Dependency and security scanning
- Keep dependencies current with Scala Steward (opens pull requests for sbt and Mill builds) or Renovate/Dependabot where they support the build tool.
- Scan the resolved classpath for known vulnerabilities: sbt-dependency-check (OWASP Dependency-Check), or generate an SBOM (for example with an sbt CycloneDX plugin) and scan it with the organisation's scanner. GitHub's dependency graph can receive sbt dependencies through a submission action.
- Check licences of the resolved graph (sbt-license-report or SBOM tooling), paying attention to Akka BSL versions.
- Treat Java serialisation, reflection-based deserialisers and `Class.forName` on input as high risk; prefer schema-derived codecs.
- Apply security fixes through the normal build with tests; record suppressions with an expiry date.
