# Scala 3 migration and compatibility

Freshness: checked against docs.scala-lang.org (Scala 3 book, migration guide, compatibility reference), the Scala releases page and the MiMa README; last reviewed 2027-01. Current lines at review: Scala 3.10.x (latest), 3.9.x LTS, 3.3.x LTS, 2.13.x and 2.12.x. Confirm at https://www.scala-lang.org/download/all.html before advising.

## 1. Scala 3 language features for new code
Contextual abstractions:
```scala
trait Ord[A]:
  def compare(x: A, y: A): Int
  extension (x: A) def < (y: A): Boolean = compare(x, y) < 0

object Ord:
  given Ord[Int] with
    def compare(x: Int, y: Int): Int = Integer.compare(x, y)

def max[A](xs: List[A])(using Ord[A]): Option[A] =
  xs.reduceOption((a, b) => if a < b then b else a)

import Ord.given          // givens need an explicit `given` import selector
```
- `given` defines a canonical instance; `using` requests one; `summon[T]` retrieves one explicitly.
- Wildcard imports (`import Ord.*`) do not bring givens into scope; use `import Ord.given` or `import Ord.{given Ord[Int]}`.
- Prefer givens in the companion object of the typeclass or the data type so they are found without imports.
- Implicit conversions require `scala.language.implicitConversions` and `Conversion[A, B]` instances; avoid them in new APIs.

Enums and ADTs:
```scala
enum PaymentResult:
  case Approved(id: String)
  case Declined(reason: String)
  case Pending

def describe(r: PaymentResult): String = r match
  case PaymentResult.Approved(id)    => s"ok $id"
  case PaymentResult.Declined(why)   => s"declined: $why"
  case PaymentResult.Pending         => "pending"
```
- Enums compile to sealed hierarchies; exhaustivity is checked. `enum X extends java.lang.Enum[X]` gives Java interop.

Opaque types:
- Zero-cost at run time; inside the defining scope the alias is transparent, outside it is abstract. Put validation in a companion `apply` or `parse` returning `Either` or `Option`.
- Unlike value classes, opaque types do not box in generic contexts, but they also do not carry runtime type information, so pattern matching on them matches the underlying type.

Other features: union types (`String | Int`) for ad hoc alternatives, intersection types (`A & B`), `export` clauses for composition, top-level definitions, `inline` with compile-time operations, and the macro system based on quotes and splices. Optional braces (indentation syntax) are the default style in the documentation; scalafmt can enforce either style.

## 2. Migration from Scala 2.13
Prerequisites:
1. Move to the latest Scala 2.13 patch and fix all deprecation warnings (`-deprecation`, `-Xsource:3` to preview Scala 3 behaviour).
2. Check every dependency for a `_3` artefact. Scala 3 can use `_2.13` artefacts with `cross CrossVersion.for3Use2_13`, except those relying on Scala 2 macros, which must have Scala 3 versions.
3. Replace compiler plugins that have no Scala 3 equivalent (for example kind-projector syntax is supported through `-Ykind-projector`; check each plugin).
4. Ensure the JDK meets the target: Scala 3.8 and later require JDK 17 or later.

Automatic rewrites with the compiler:
- Compile with `-source:3.x-migration -rewrite` so the compiler rewrites code that changed meaning, then remove the flags. The migration guide lists the compiler versions to chain through for large jumps (for example via 3.7.4 for the 3.4, 3.6 and 3.7 migration sources, 3.9.0 for 3.8 and 3.9, and 3.10.0 for 3.10); follow that sequence rather than jumping directly.
- scalafix migration rules and Scala 3 migration plugin tooling help with syntax such as procedure syntax, auto-application and symbol literals.

Behaviour changes to test explicitly:
| Area | Scala 2.13 | Scala 3 |
|---|---|---|
| Implicit resolution | Based on implicit scope and specificity rules | Different ranking and import rules; ambiguity can surface |
| Pattern bindings in for-comprehension generators | Filtered silently with `withFilter` | Patterns that may fail need `case` to filter; without it the compiler warns (since 3.2) and a non-matching element raises `MatchError` at run time |
| Macros | Scala 2 macros | Must be rewritten with quotes, splices or `inline` |
| Type inference | Local | Improved, can change inferred types of public members; annotate public APIs explicitly |
| Procedure syntax, `'symbol` literals, `do-while` | Allowed (deprecated) | Removed |

Procedure: migrate module by module starting from leaves; keep the test suite unchanged in behaviour; compare serialised formats (JSON codecs derived by macros) between versions with golden tests.

## 3. Cross-building and the classpath
```scala
ThisBuild / crossScalaVersions := Seq("3.3.9", "2.13.18")

libraryDependencies ++= Seq(
  "org.typelevel" %% "cats-core" % catsVersion,                             // picks _3 or _2.13
  ("com.example" %% "legacy-only-213" % "1.2.0").cross(CrossVersion.for3Use2_13)
)
```
- `+compile`, `+test` and `+publish` run tasks for every cross version (sbt); `++3.3.9` switches the current version.
- A library must not appear twice with different suffixes; sbt reports conflicting cross-version suffixes. Fix by choosing one suffix for the whole graph.
- Version-specific sources go in `src/main/scala-2` and `src/main/scala-3`.

## 4. TASTy and consumer constraints
- Scala 3 publishes `.tasty` files alongside bytecode. A Scala 3 compiler can read TASTy produced by the same or an earlier minor version; reading TASTy from a newer minor requires upgrading the consumer.
- Scala 2.13's `-Ytasty-reader` can consume Scala 3 libraries only up to Scala 3.7; libraries compiled with Scala 3.8+ cannot be read by Scala 2.13.
- Libraries should therefore compile with the oldest Scala 3 LTS they support (for example 3.3.x) to maximise consumers; applications can use the latest release.
- From Scala 3.8 the standard library itself is compiled by Scala 3 and stays binary compatible with the 2.13 standard library.

## 5. Binary compatibility with MiMa
```scala
// project/plugins.sbt
addSbtPlugin("com.typesafe" % "sbt-mima-plugin" % mimaPluginVersion)

// build.sbt
mimaPreviousArtifacts := Set(organization.value %% moduleName.value % "1.4.0")
mimaBinaryIssueFilters ++= Seq(
  // justify every filter; prefer private[pkg] or a new major version
  ProblemFilters.exclude[DirectMissingMethodProblem]("acme.internal.Impl.helper")
)
```
- Run `mimaReportBinaryIssues` in CI for every module that is published.
- Common breaking changes: removing or renaming public members, changing parameter or return types, adding abstract members to traits, changing default arguments in ways that alter synthetic methods, converting case classes (which affects `copy` and `apply`), and changing a class to a trait.
- Use `private[pkg]` for internals and mark packages as internal in documentation; MiMa still checks package-private members unless filtered, because the JVM sees them as public.
- MiMa checks bytecode only. For Scala 3 libraries, TASTy-level compatibility (inline methods and macros are expanded in the consumer) also matters: changing an `inline` method body changes behaviour for consumers only when they recompile.

Versioning:
| Scheme | Rule |
|---|---|
| Semantic versioning | Binary breaks only in major versions |
| Early semver (common in Scala) | Before 1.0, minor bumps may break; patch bumps must not |
| sbt `versionScheme` | Declare `ThisBuild / versionScheme := Some("early-semver")` so eviction warnings use the right rule |

## 6. Library publishing checklist
1. Cross-build for the supported Scala versions; compile Scala 3 artefacts with the chosen LTS compiler.
2. Run MiMa against the previous release and decide the version bump from the result.
3. Declare `versionScheme`, licence, SCM information and developers in POM metadata.
4. Publish signed artefacts from a clean tagged commit in CI (for example sbt-ci-release), never from a developer machine.
5. Document the minimum JDK, Scala versions and any `for3Use2_13` dependencies in the release notes.
