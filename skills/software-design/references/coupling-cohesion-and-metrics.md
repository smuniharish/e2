# Coupling, cohesion and dependency metrics

## 1. Coupling scale (loosest to tightest)

| Level | What it looks like | Why it hurts | Typical fix |
| --- | --- | --- | --- |
| Data | `price(order_total, tax_rate)` - only the values needed | rarely | none needed |
| Stamp | passing a whole `Customer` record when only the postcode is used | callee depends on fields it ignores; record changes ripple | pass the field, or a narrow view type |
| Control | `export(data, as_csv=True)` - caller steers callee's logic | caller must know callee's internals; branches multiply | separate operations or a strategy object |
| External | two modules both parse the same file format or wire protocol by hand | format change breaks both | one module owns the format |
| Common | modules read and write the same global or singleton state | action at a distance, test interference, races | pass state explicitly; give it one owner |
| Content | reaching into another module's private fields or patching its internals | any refactor breaks the caller | use the public interface; add one if missing |

Also watch for **temporal coupling** (call `init()` before `run()`), **semantic coupling** (both sides must agree that `-1` means "unknown") and **deployment coupling** (two services that must release together).

## 2. Cohesion scale (strongest to weakest)

| Level | Module contents | Example |
| --- | --- | --- |
| Functional | everything contributes to one well-defined task | `tax_calculation` |
| Sequential | output of one part is input to the next | `parse -> validate -> normalise` for one record type |
| Communicational | parts operate on the same data | report functions over one ledger |
| Procedural | parts follow a control sequence but on different data | "startup steps" |
| Temporal | grouped because they run at the same time | `on_shutdown` doing logging, cache flush and metrics |
| Logical | grouped because they are the same kind of thing | `utils`, `helpers`, `managers` |
| Coincidental | no meaningful relation | `misc.py` |

A quick test: describe the module in one sentence without "and" or "or". If you cannot, cohesion is probably procedural or weaker.

## 3. Package dependency metrics

For a package P:

- Ca (afferent coupling): number of outside packages that depend on P.
- Ce (efferent coupling): number of outside packages P depends on.
- I (instability) = Ce / (Ca + Ce); 0 is maximally stable (many dependents, no dependencies), 1 is maximally unstable.
- A (abstractness) = abstract types (interfaces, protocols, abstract classes) / total types in P.
- D (distance from the main sequence) = |A + I - 1|; near 0 is balanced. High D with low I and low A is the "zone of pain" (concrete and depended upon, hard to change); high D with high I and high A is the "zone of uselessness" (abstractions nobody uses).

Rules of thumb, not laws:

- Depend in the direction of stability: a package should depend on packages with lower I than its own.
- Stable packages should be abstract enough to be extended without modification; volatile packages can be concrete.
- Track trends per release; a single snapshot says little.

### Runnable instability calculator (Python)

Feed it package-level edges extracted by any tool (import graph exporter, build system query, or the parser approach in the architecture fitness-function example).

```python
from collections import defaultdict


def instability(edges: list[tuple[str, str]]) -> dict[str, dict[str, float]]:
    """edges are (from_package, to_package); self-edges are ignored."""
    afferent: dict[str, set[str]] = defaultdict(set)
    efferent: dict[str, set[str]] = defaultdict(set)
    nodes: set[str] = set()
    for src, dst in edges:
        nodes.update((src, dst))
        if src != dst:
            efferent[src].add(dst)
            afferent[dst].add(src)
    result = {}
    for n in sorted(nodes):
        ca, ce = len(afferent[n]), len(efferent[n])
        result[n] = {"Ca": ca, "Ce": ce, "I": ce / (ca + ce) if ca + ce else 0.0}
    return result


def stability_violations(edges, metrics):
    """Dependencies that point from a more stable to a less stable package."""
    return [(s, d) for s, d in edges if s != d and metrics[s]["I"] < metrics[d]["I"]]


def cycles(edges: list[tuple[str, str]]) -> list[list[str]]:
    graph: dict[str, list[str]] = defaultdict(list)
    for s, d in edges:
        if s != d:
            graph[s].append(d)
    found, state, stack = [], {}, []

    def visit(n: str) -> None:
        state[n] = "open"
        stack.append(n)
        for m in graph[n]:
            if state.get(m) == "open":
                found.append(stack[stack.index(m):] + [m])
            elif m not in state:
                visit(m)
        stack.pop()
        state[n] = "done"

    for n in list(graph):
        if n not in state:
            visit(n)
    return found


edges = [("web", "orders"), ("orders", "pricing"), ("billing", "pricing"),
         ("pricing", "util"), ("orders", "util"), ("pricing", "orders")]
m = instability(edges)
assert m["util"]["I"] == 0.0 and m["web"]["I"] == 1.0
assert cycles(edges) == [["orders", "pricing", "orders"]]
print(m["orders"], stability_violations(edges, m))
```

The example graph contains a cycle between `orders` and `pricing`; break it by moving the shared concept into a lower package or inverting one dependency through an interface owned by the more stable package.

## 4. Change coupling from version-control history

Files that repeatedly change in the same commit are coupled even if no import links them (shared formats, duplicated rules, implicit protocols). Export history as plain text (for example a log listing changed file names per commit) and count pairs:

```python
from collections import Counter
from itertools import combinations


def change_coupling(commits: list[list[str]], min_support: int = 3):
    pair_counts: Counter = Counter()
    file_counts: Counter = Counter()
    for files in commits:
        unique = sorted(set(files))
        file_counts.update(unique)
        pair_counts.update(combinations(unique, 2))
    rows = []
    for (a, b), together in pair_counts.items():
        if together >= min_support:
            degree = together / min(file_counts[a], file_counts[b])
            rows.append((round(degree, 2), together, a, b))
    return sorted(rows, reverse=True)


history = [["order.py", "invoice.py"], ["order.py", "invoice.py", "README.md"],
           ["order.py", "invoice.py"], ["order.py"], ["auth.py"]]
assert change_coupling(history)[0] == (1.0, 3, "invoice.py", "order.py")
```

Interpretation: a high degree between modules that are supposed to be independent is a design smell - a hidden shared decision. Either give the decision one owner, or accept that they are one module. Exclude bulk commits (formatting, licence headers, dependency bumps) before analysis or they dominate the counts.

## 5. Cohesion measures for classes

Lack-of-cohesion measures (the LCOM family) count method pairs that share no fields. A practical variant: build a graph whose nodes are methods, connect two methods if they use a common field or one calls the other, and count connected components. More than one component suggests the class contains several responsibilities that can be split along those components. Treat the number as a pointer for review, not a gate - data classes and facades legitimately score oddly.

## 6. Review procedure

1. Extract the package graph; list cycles and stability violations.
2. Compute Ca, Ce, I (and A, D if abstract types are meaningful in the language) for changed packages.
3. Run change-coupling analysis over the last few hundred commits; list pairs above the threshold that cross module boundaries.
4. For each finding, name the hidden decision or shared concept and propose: move, merge, invert, or accept with a reason.
5. Encode accepted rules as dependency checks in CI so they do not regress.
