# Detection by language

Static tools find candidates; they do not prove code is dead. Combine them with dynamic evidence (coverage, telemetry, logs) and a textual search for dynamic references before removing anything. This file lists the main mechanisms per ecosystem, how to read their output, and how to handle false positives.

Freshness: tool names, flags, rule codes and default behaviours change between releases; last reviewed 2026-12. Confirm against the installed version's documentation before relying on a specific flag.

## 1. Per-language detection

| Ecosystem | Built-in compiler or interpreter signals | Linters and analysers | Unused dependencies | Notes |
| --- | --- | --- | --- | --- |
| Python | none for unused code at runtime | an unused-code finder that reports items with a confidence score and supports allowlist files (for example vulture); fast linters report unused imports and unused local variables (pyflakes-derived rules such as F401 and F841) | compare declared dependencies with imports using a dependency-checking tool; check optional extras | dynamic features (getattr, decorators, entry points declared in packaging metadata, framework routing) cause false positives |
| TypeScript / JavaScript | compiler options noUnusedLocals and noUnusedParameters; allowUnreachableCode set to false turns unreachable code into an error | lint rules for unused variables; project-wide tools that find unused files, exports and dependencies from configured entry points (for example knip) | the same project-wide tools; package-manager "why" commands | side-effect imports, dynamic import(), framework conventions (file-based routes) need entry-point configuration |
| Rust | dead_code, unused_imports, unused_variables and unused_mut lints warn by default; the unused_crate_dependencies lint is allow-by-default and can be enabled | the dead_code lint does not flag public items of a library crate because downstream crates might use them | heuristic unused-dependency tools work on stable (for example cargo-machete); compile-based tools (for example cargo-udeps) need a nightly toolchain | items used only in tests appear dead in non-test builds; cfg-gated code needs each feature combination built |
| Go | the compiler rejects unused imports and unused local variables | an unused-identifier check in a widely used static checker (rule U1000); a reachability tool that reports functions unreachable from main and can explain why a function is live | go mod tidy removes module requirements no package needs | reflection and exported identifiers used by other modules are invisible to whole-program analysis of one module |
| Java / Kotlin | compiler lint options cover a few cases only | IDE inspections; static analysers with unused private field, method and variable rules | build-tool dependency analysis (declared but unused, used but undeclared) | reflection, dependency injection, serialisation and annotation processors cause false positives |
| C# / .NET | compiler warnings for variables declared or assigned but never used (CS0168, CS0219) | code-style analysers for unused private members (IDE0051), unread private members (IDE0052) and unused parameters (IDE0060), which can be raised to build errors via editorconfig severity | package reference analysis in IDEs and third-party tools | reflection, source generators and framework conventions (controllers, DI registration) |

Enable checks gradually: start as warnings in CI with a baseline of existing findings, block only new findings, then burn down the baseline.

## 2. Dynamic evidence

- **Coverage from realistic runs:** run integration, end-to-end or staging traffic with coverage enabled; lines never executed across a representative period are candidates. Unit-test coverage alone is weak evidence.
- **Production telemetry:** add a counter or structured log line to a suspected path ("legacy_export_called") and observe for a full business cycle including month-end, quarter-end and seasonal jobs.
- **Access logs:** for endpoints, group by route, client identifier and version; identify every caller before deprecation.
- **Package and client data:** download counts by version and client user-agent strings indicate who still uses old APIs.

Record the observation window, the traffic it covered and any gaps (for example "no year-end run observed").

## 3. Searching for dynamic references

Before removing a symbol, search the whole estate (all repositories you can access) for:
- The exact name, plus snake_case, camelCase, kebab and upper-case variants, and the name split across string concatenation.
- Configuration and infrastructure files: YAML, JSON, TOML, environment files, Helm charts, Terraform, CI pipelines, cron definitions.
- Routing tables, dependency-injection registrations, plugin registries, serialisation type names, message type names, database stored procedures and triggers.
- Templates, documentation and runbooks that instruct humans to call it.
- Feature-flag definitions and flag-management systems.

## 4. A small reachability check with false-positive handling

The script below finds module-level functions that are never referenced by name in the same file, and shows why string-based dispatch produces false positives that need an allowlist entry.

```python
import ast

SOURCE = '''
def used():
    return helper()

def helper():
    return 1

def orphan():
    return 2

def handle_export():
    return 3

HANDLERS = {"export": "handle_export"}

def dispatch(kind):
    return globals()[HANDLERS[kind]]()

if __name__ == "__main__":
    print(used(), dispatch("export"))
'''

ALLOWLIST = {"handle_export": "reached via string dispatch in HANDLERS"}


def unreferenced_functions(src: str) -> set[str]:
    tree = ast.parse(src)
    defined = {n.name for n in tree.body if isinstance(n, ast.FunctionDef)}
    referenced = {n.id for n in ast.walk(tree) if isinstance(n, ast.Name)}
    return defined - referenced


candidates = unreferenced_functions(SOURCE)
assert candidates == {"orphan", "handle_export"}
reported = sorted(c for c in candidates if c not in ALLOWLIST)
print("candidates:", sorted(candidates))
print("after allowlist:", reported)
assert "orphan" in reported and "handle_export" not in reported
```

Observations:
- handle_export is reached only through a string, so a name-based tool reports it; an allowlist entry with a reason prevents a harmful deletion.
- Name matching across a whole repository has the same limits; real tools add heuristics and confidence levels but cannot see every dynamic path.

## 5. Handling findings

| Finding type | Action |
| --- | --- |
| True positive, private | delete with its tests; run build and tests |
| True positive, exported but internal to the repository | update callers and delete in one change |
| True positive, public or networked | follow the deprecation and removal procedure |
| False positive (dynamic entry point) | allowlist with reason and owner; consider making the entry point explicit so tools can see it |
| Test-only usage | delete code and tests together unless it is a deliberate test helper |
| Generated code | fix the generator or its inputs, not the output |
| Unused dependency | remove from the manifest; rebuild; regenerate lock file and SBOM; check licence reports |

## 6. CI guardrails

- Compiler and linter unused-code checks enabled with a baseline and a rule that new findings fail the build.
- Unused-dependency check in CI for each package manager.
- Feature flags carry an owner and an expiry date; a scheduled report lists expired flags.
- New experimental modules carry an owner and a review date in their documentation.
- Allowlist files are reviewed like code; entries without a reason are rejected.
