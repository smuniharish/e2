# Views, styles and fitness functions

## 1. Choosing views

A view exists to answer a stakeholder concern. Start from the concern, pick the viewpoint (the conventions: notation, model kinds, what analysis it supports), then draw the view. Do not draw views nobody asked a question about.

| Concern | Stakeholders | Useful view | Contents |
| --- | --- | --- | --- |
| What is the system for and what does it depend on? | everyone, auditors, new joiners | System context | the system as one box, users, external systems, data crossing the boundary, trust zones |
| What runs where and talks to what? | developers, operators, security | Container (runtime building blocks) | applications, services, data stores, queues; each with technology and responsibility; labelled relationships with protocol and purpose |
| How is a container organised internally? | developers of that container | Component | major modules, their responsibilities and allowed dependencies |
| Where is it deployed and how does it fail? | operators, reliability, cost owners | Deployment | nodes, zones, regions, clusters, managed services, replication, network boundaries |
| How does a critical flow behave over time? | developers, reliability, security | Dynamic (sequence) | numbered interactions for one scenario, including failure and retry paths |
| Who owns which code and data? | managers, architects | Ownership or team view | teams mapped to containers and data stores |
| Which data is sensitive and where does it go? | privacy, security | Data-flow view | data classes, stores, processors, transfers across boundaries and jurisdictions |

Hierarchical diagram sets (context, containers, components, optional code) give a zoomable map; a five-view set (logical, development, process, physical, plus scenarios that tie them together) emphasises separate structures for separate concerns. Either works. Consistency matters more than the set:

- One abstraction level per diagram; every box has a name, a type and a one-line responsibility.
- Every arrow is labelled with intent ("submits order", "publishes OrderPlaced") and, at container level, the protocol.
- Every diagram has a title, a key for shapes, colours and line styles, and the date or commit it reflects.
- Correspondence: each container in the deployment view appears in the container view and vice versa; name things identically across views.
- Prefer diagrams as text (kept next to code and reviewed in pull requests) when the team will maintain them; generated views from code or infrastructure definitions resist drift best.

## 2. Architecture description contents (minimum)

1. Purpose and scope of the description, its audience and the system version it describes.
2. Stakeholders and their concerns (a table).
3. For each view: the concern it frames, the conventions used, the diagram, and notes on rationale.
4. Correspondences and known inconsistencies between views.
5. Quality-attribute scenarios and the tactics that satisfy them.
6. Decisions (links to ADRs), open issues and risks.

## 3. Style selection detail

| Signal in the scenarios | Leans towards | Watch for |
| --- | --- | --- |
| Several teams need to release independently weekly or faster | independently deployable services aligned to bounded contexts | contract testing, per-service observability, platform maturity |
| One team, fast-changing domain model | modular monolith with enforced module boundaries | boundary erosion; enforce with fitness functions |
| Many downstream consumers, audit trail, replay | event log or publish-subscribe | schema evolution, idempotent consumers, ordering per key, poison messages |
| Heavy read load with different shapes than writes | read models or caches (CQRS where justified) | staleness, rebuild procedures, duplicated logic |
| Strict cross-entity invariants within one transaction | keep entities in one database and one deployable | splitting forces sagas and compensations |
| Extreme spiky load, short stateless work | functions or managed autoscaling | cold starts, per-invocation cost at steady load, execution time limits |
| Need to isolate domain logic from volatile vendors or frameworks | ports and adapters inside the deployable | indirection without a second adapter is speculative |
| Data-heavy transformations, reprocessing | batch or streaming pipeline | backfill strategy, exactly-once is usually effectively-once via idempotency |

Two questions settle most debates: (1) which named scenario does the more distributed option satisfy that the simpler one cannot, and (2) who will operate the extra moving parts at 03:00?

## 4. Fitness functions

A fitness function turns an architectural intent into an automated check with a pass/fail result. Classify each one:

| Kind | Example | Where it runs |
| --- | --- | --- |
| Structural (static) | domain package must not import web or persistence packages; no dependency cycles between modules | unit-test stage in CI |
| Size and coupling | a module's efferent coupling stays below an agreed limit; artefact size below budget | CI, trend dashboard |
| Performance | p95 latency of the checkout journey under the reference load stays within budget | nightly or pre-release load test |
| Resilience | service keeps serving reads when the cache is killed | scheduled failure-injection test in a non-production environment |
| Security | no public storage buckets; every endpoint requires authentication unless allow-listed | policy-as-code in CI and deployment |
| Deployability | each service deploys without deploying any other | pipeline check |

Good fitness functions are fast, deterministic, owned and linked to the scenario or ADR they protect. A failing fitness function is a design conversation, not something to silence: either fix the code or change the rule through a new ADR.

### Runnable example: layer dependency rule (Python)

The check below parses source files with the standard-library parser and fails if a module in one layer imports a forbidden layer. It needs no third-party packages.

```python
import ast
import pathlib
import sys

# layer -> layers it must not import
FORBIDDEN = {
    "app.domain": ("app.web", "app.persistence"),
    "app.persistence": ("app.web",),
}


def module_name(root: pathlib.Path, path: pathlib.Path) -> str:
    parts = path.relative_to(root).with_suffix("").parts
    return ".".join(p for p in parts if p != "__init__")


def imported_modules(tree: ast.AST) -> set[str]:
    found: set[str] = set()
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            found.update(alias.name for alias in node.names)
        elif isinstance(node, ast.ImportFrom) and node.module and node.level == 0:
            found.add(node.module)
    return found


def violations(root: pathlib.Path) -> list[str]:
    problems = []
    for path in sorted(root.rglob("*.py")):
        name = module_name(root, path)
        tree = ast.parse(path.read_text(encoding="utf-8"), filename=str(path))
        for layer, banned in FORBIDDEN.items():
            if name == layer or name.startswith(layer + "."):
                for target in imported_modules(tree):
                    if any(target == b or target.startswith(b + ".") for b in banned):
                        problems.append(f"{name} imports {target} (forbidden for {layer})")
    return problems


if __name__ == "__main__":
    found = violations(pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "."))
    print("\n".join(found) or "OK: no layer violations")
    sys.exit(1 if found else 0)
```

Limitations: relative imports (level > 0) are skipped for brevity and dynamic imports (importlib) are invisible; add a rule that forbids them in the domain layer or resolve relative imports against the package path. Equivalent dedicated tools exist for most ecosystems (import-rule linters, module-boundary checks in build tools, architecture unit-test libraries); prefer an established one when the team already uses it.

Freshness: tool names and options for architecture-rule checking change; verify against current documentation of the tool you adopt; last reviewed 2026-12.

## 5. Keeping the description alive

- Store ADRs and diagrams-as-text in the repository; review them in the same pull request as the change they describe.
- Regenerate container and deployment views from infrastructure definitions or service catalogues where possible.
- Re-run the scenario walkthrough when a revisit trigger fires, after a major incident, or before a significant scale change.
- Mark superseded ADRs with a link to the replacement; never rewrite history.
