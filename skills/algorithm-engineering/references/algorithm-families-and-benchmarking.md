# Algorithm families, correctness arguments and benchmarking

Every non-trivial algorithm needs a short argument for why it is correct and a measured check that it is fast enough. This file covers the common families, the matching correctness argument for each, worked invariants, and a benchmarking protocol with runnable code.

## 1. Families and their correctness arguments

| Family | Recognise it when | Correctness argument | Typical bound | Common traps |
| --- | --- | --- | --- | --- |
| Iterative scan with invariant | single pass over input maintains a summary | loop invariant: initialisation, maintenance, termination | O(n) | invariant not actually maintained on the last element |
| Two pointers / sliding window | contiguous ranges, sorted input, pair sums | invariant on the window plus a monotonicity argument that skipped positions cannot be optimal | O(n) | window shrink condition off by one |
| Binary search (on index or on the answer) | monotone predicate over a range | invariant on a half-open interval [lo, hi) with predicate false left of lo and true from hi; the interval shrinks every step | O(log n) evaluations | non-monotone predicate; infinite loop when mid does not move |
| Divide and conquer | problem splits into independent subproblems | strong induction on size; combine step correct given correct sub-results | from recurrence, e.g. T(n) = 2T(n/2) + O(n) gives O(n log n) | unbalanced splits; deep recursion |
| Greedy | a local choice can be committed without revisiting | exchange argument: any optimal solution can be transformed into one that makes the greedy choice without getting worse; or a matroid structure | often O(n log n) from sorting | plausible but wrong rule; prove or test against exhaustive search |
| Dynamic programming | overlapping subproblems and optimal substructure | define state, recurrence, base cases and evaluation order; prove the recurrence by induction | states times transitions | state too large; missing base case; wrong evaluation order |
| Graph search (BFS, DFS, Dijkstra, topological sort) | relationships, reachability, dependencies, shortest paths | BFS: frontier processed in non-decreasing distance; Dijkstra: once popped, a node's distance is final when weights are non-negative | O(V + E), Dijkstra O((V + E) log V) with a binary heap | negative weights with Dijkstra; unhandled cycles |
| Hashing-based | dedupe, grouping, joins, counting | correctness from equality semantics; cost depends on the hash | O(n) expected | adversarial keys; mutable keys |
| Sorting-based | grouping, nearest pairs, scheduling, dedupe with order | correctness from the sorted-order invariant; stability where ties matter | O(n log n) | unstable sort breaking tie rules |
| Randomised | random pivots, sampling, hashing, sketches | expected bound over the algorithm's random choices; error probability bounds for approximate structures | stated as expected or with probability | seeded randomness used in security contexts |

### Recurrences quick table
For T(n) = a T(n / b) + f(n), compare f(n) with n^(log_b a):
- f smaller by a polynomial factor: T(n) = Theta(n^(log_b a)).
- f equal up to constant: T(n) = Theta(n^(log_b a) log n). Example: merge sort, a = 2, b = 2, f = n gives n log n.
- f larger by a polynomial factor (and regular): T(n) = Theta(f(n)).
Binary search: a = 1, b = 2, f = 1 gives log n.

## 2. Worked invariant: binary search for the first true

Specification: given a monotone predicate p over integers in [lo, hi) (false then true), return the smallest i with p(i) true, or hi if none.

```python
from typing import Callable


def first_true(lo: int, hi: int, p: Callable[[int], bool]) -> int:
    # Invariant: every i < lo has p(i) False; every i >= hi has p(i) True (or i == original hi).
    while lo < hi:
        mid = lo + (hi - lo) // 2  # mid is in [lo, hi), so the interval always shrinks
        if p(mid):
            hi = mid
        else:
            lo = mid + 1
    return lo


import bisect
import random

rng = random.Random(1)
for _ in range(3000):
    xs = sorted(rng.randint(0, 20) for _ in range(rng.randint(0, 25)))
    t = rng.randint(-2, 22)
    assert first_true(0, len(xs), lambda i: xs[i] >= t) == bisect.bisect_left(xs, t)
print("first_true agrees with bisect_left")
```

Termination: hi - lo decreases every iteration because mid < hi and mid + 1 > lo. On exit lo == hi, and the invariant gives the answer. The same pattern solves "binary search on the answer" problems (smallest capacity, minimum time) whenever feasibility is monotone.

## 3. Worked exchange argument: interval scheduling

Goal: choose the maximum number of non-overlapping intervals. Greedy rule: sort by end time; take each interval that starts at or after the end of the last taken.

Argument: let g1 be the first greedy choice (earliest end). Take any optimal solution O with first interval o1. Since g1 ends no later than o1, replacing o1 by g1 keeps O valid and the same size. Repeat on the remaining intervals that start at or after g1's end; by induction greedy matches the optimal count.

```python
from itertools import combinations


def greedy_schedule(iv: list[tuple[int, int]]) -> int:
    count, last_end = 0, float("-inf")
    for start, end in sorted(iv, key=lambda x: x[1]):
        if start >= last_end:
            count, last_end = count + 1, end
    return count


def brute(iv: list[tuple[int, int]]) -> int:
    best = 0
    for r in range(len(iv) + 1):
        for subset in combinations(sorted(iv), r):
            if all(a[1] <= b[0] for a, b in zip(subset, subset[1:])):
                best = max(best, r)
    return best


import random

rng = random.Random(3)
for _ in range(400):
    iv = []
    for _ in range(rng.randint(0, 8)):
        s = rng.randint(0, 10)
        iv.append((s, s + rng.randint(1, 4)))
    assert greedy_schedule(iv) == brute(iv), iv
print("greedy interval scheduling matches exhaustive search")
```

A tempting wrong rule (shortest interval first) fails such a test quickly; exhaustive search on small inputs is a cheap way to catch an unproven greedy.

## 4. Dynamic programming checklist

1. State: what a subproblem is, in as few dimensions as possible.
2. Recurrence: how a state's answer follows from smaller states; prove it by induction.
3. Base cases.
4. Order: tabulate so every dependency is computed first, or memoise top-down.
5. Answer extraction and, if needed, reconstruction of the choice path.
6. Cost: number of states times transitions per state; memory can often drop to one or two rows.

Prefer bottom-up tabulation when recursion depth could exceed the language limit.

## 5. Benchmarking protocol

1. Define the question: which variant meets the budget at which n, or where the crossover lies.
2. Fix the environment and record it: hardware, OS, runtime version, build mode (release, optimisations on), power settings, other load.
3. Generate inputs deterministically from a seed, for realistic and worst-case shapes, across a geometric range of sizes (for example 1k, 10k, 100k, 1M).
4. Warm up (JIT, caches, lazy imports) and keep results alive so the optimiser cannot remove the work.
5. Repeat each measurement and report the minimum or median with spread; the minimum estimates intrinsic cost, the median and upper percentiles describe typical and tail behaviour.
6. Check growth: the ratio of times between successive sizes should match the claimed bound (doubling n should roughly double O(n) time and slightly more than double O(n log n) time).
7. Validate that every variant returns the same result before timing it.
8. Report changes as relative differences with run-to-run noise; do not claim improvements smaller than the noise.
9. Re-measure end to end with `performance-engineering` methods; a micro-benchmark win can vanish in the full system.

```python
import random
import timeit


def dedupe_list(xs: list[int]) -> list[int]:
    out: list[int] = []
    for x in xs:
        if x not in out:  # O(n) membership: quadratic overall
            out.append(x)
    return out


def dedupe_set(xs: list[int]) -> list[int]:
    seen: set[int] = set()
    out: list[int] = []
    for x in xs:
        if x not in seen:
            seen.add(x)
            out.append(x)
    return out


rng = random.Random(0)
for n in (500, 1000, 2000):
    xs = [rng.randrange(n) for _ in range(n)]
    assert dedupe_list(xs) == dedupe_set(xs)
    t_list = min(timeit.repeat(lambda: dedupe_list(xs), number=3, repeat=5))
    t_set = min(timeit.repeat(lambda: dedupe_set(xs), number=3, repeat=5))
    print(f"n={n:5d} list={t_list:.4f}s set={t_set:.5f}s")
```

Expected pattern: the list version roughly quadruples when n doubles; the set version roughly doubles. Absolute numbers depend on the machine, so report ratios and the environment.

Benchmark traps:
- Timing includes input generation or I/O.
- One size only, so the growth rate is invisible.
- Debug builds, disabled optimisations or a cold JIT.
- Results not consumed, letting the compiler delete the work.
- Comparing variants that return different results.
- Machine noise from other processes, thermal throttling or frequency scaling.

## 6. Graph layout selection
Classify the graph before choosing a layout algorithm; the family determines what a readable drawing can show.

| Graph family | Approach | Tool examples |
|---|---|---|
| Rooted tree or hierarchy | Tidy tree (layered, parent centred over children) or radial tree for wide shallow trees | Graphviz `dot`, `twopi` |
| Directed acyclic graph, flows, dependencies | Layered (Sugiyama-style): remove cycles, assign layers, reduce crossings, assign coordinates; orthogonal or spline edge routing | `dot` |
| General undirected network | Stress majorisation or force-directed placement; scalable force-directed variants for thousands of nodes | `neato`, `fdp`, `sfdp` |
| Cycles, rings, small symmetric graphs | Circular | `circo` |
| Clustered or nested graphs | Cluster packing or treemap of clusters | `osage`, `patchwork` |

Readability review checks (state which were measured):
- Edge crossings minimised; count them when comparing layouts.
- No node-node or node-label overlap; run an overlap-removal pass after placement.
- Edge direction consistent in layered layouts (for example top to bottom).
- Stability under edits: adding or removing a node moves few others. Seed force layouts, reuse previous positions as the starting point, or pin anchor nodes.
- Labels legible at the target output size.

Large graphs: do not render everything. Filter to the question being asked (neighbourhood of a node, path between two nodes, top-k by weight), aggregate into clusters that expand on demand, or show a summary (adjacency matrix, degree distribution). As a rough guide, node-link drawings become hard to read beyond a few hundred visible nodes; measure with the actual data and viewers.
