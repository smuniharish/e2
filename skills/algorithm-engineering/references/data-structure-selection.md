# Data-structure selection and amortised analysis

Choose a data structure by listing the operations the code performs, weighting them by frequency, and picking the structure whose bounds for the hot operations fit the budget. This file gives the operation-cost tables, language equivalents, amortised-analysis methods and hostile-input notes.

## 1. Operation-driven selection procedure

1. List every operation on the collection: insert, delete, lookup by key, lookup by position, iterate in order, range query, min/max, predecessor/successor, merge, split.
2. Estimate frequency of each per request or per batch, and the maximum n.
3. Mark which operations sit on a latency-critical path.
4. Look up the bounds below; eliminate structures whose hot-path bound exceeds the budget at the planning-horizon n.
5. Among survivors, prefer the one with contiguous memory, a standard-library implementation and the simplest invariant.
6. Record the choice with the bound of each hot operation and the assumption (for example "keys are not attacker-controlled" or "hash is keyed").

## 2. Operation costs

Bounds are worst case unless marked: (a) amortised, (e) expected under a good hash or random choices.

| Structure | Access by index | Search by key/value | Insert | Delete | Ordered iteration | Min/max | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Dynamic array | O(1) | O(n) | O(1)(a) at end, O(n) elsewhere | O(1) at end, O(n) elsewhere | only if kept sorted | O(n) | best cache locality |
| Sorted array | O(1) | O(log n) binary search | O(n) | O(n) | O(n) | O(1) | ideal for read-mostly data |
| Linked list | O(n) | O(n) | O(1) at a known node | O(1) at a known node | insertion order | O(n) | poor locality; rarely the right answer |
| Deque / ring buffer | O(1) | O(n) | O(1)(a) at both ends | O(1) at both ends | insertion order | O(n) | queues, sliding windows |
| Hash map / set | - | O(1)(e), O(n) worst | O(1)(e)(a) | O(1)(e) | no order (or insertion order in some languages) | O(n) | needs good hash and equality |
| Balanced BST / B-tree | O(log n) with order statistics | O(log n) | O(log n) | O(log n) | O(n) sorted | O(log n) | range queries, predecessor/successor |
| Binary heap | - | O(n) | O(log n) | O(log n) for top | no | O(1) peek | priority queues, top k |
| Disjoint-set (union-find) | - | find ~ O(alpha(n))(a) | union ~ O(alpha(n))(a) | not supported | no | no | connectivity; alpha grows extremely slowly |
| Trie | - | O(length of key) | O(length) | O(length) | lexicographic | - | prefix queries; memory heavy |
| Bloom filter | - | O(k) hashes, false positives possible | O(k) | not supported (plain) | no | no | approximate membership with tunable error |

Rules of thumb:
- If n is small (tens to low hundreds) a scan over a contiguous array is often faster than any clever structure; measure.
- Prefer a sorted array plus binary search over a tree when the data is built once and queried many times.
- Prefer a heap over a tree when only the extreme element is needed.
- Graph representation: adjacency lists for sparse graphs (O(V + E) memory), adjacency matrix only when dense or when O(1) edge tests dominate.

## 3. Language equivalents

Freshness: standard-library contents and guarantees change between releases; last reviewed 2026-12.

| Need | Python | TypeScript / JavaScript | Rust | Java | Go |
| --- | --- | --- | --- | --- | --- |
| Dynamic array | list | Array | Vec | ArrayList | slice |
| Hash map / set | dict, set | Map, Set | HashMap, HashSet | HashMap, HashSet | map |
| Ordered map | none built in; sorted list plus bisect, or a maintained third-party sorted container | none built in | BTreeMap, BTreeSet | TreeMap, TreeSet | none built in |
| Heap | heapq (min-heap on a list; max-heap functions were added in 3.14) | none built in | BinaryHeap (max-heap) | PriorityQueue (min-heap) | container/heap interface |
| Deque | collections.deque | none built in (array shift is O(n)) | VecDeque | ArrayDeque | none built in; ring buffer or container/list |

Observed guarantees worth checking for the installed version:
- Python's built-in sort is stable and the documented key-function form calls the key once per element.
- Python dicts preserve insertion order; that is iteration order, not sorted order.
- Rust's default HashMap uses a randomly seeded hash chosen for resistance to hash-flooding; faster non-keyed hashers give up that protection.
- JavaScript Map and Set iterate in insertion order; Array.prototype.shift is linear in typical engines.

## 4. Amortised analysis

Amortised cost bounds the total cost of any sequence of m operations, divided by m, even though individual operations can be expensive. Three equivalent methods:

### Aggregate method
Count total work over a worst-case sequence. Dynamic array with doubling: n appends cause copies at sizes 1, 2, 4, ..., up to n, totalling under 2n element copies, plus n writes. Total under 3n, so each append is O(1) amortised.

### Accounting (banker's) method
Charge each operation a fixed fee larger than its actual cost; the surplus is stored as credit on data elements and pays for later expensive operations. Charge each append 3 units: 1 to write the element, 2 saved. When the array doubles from size k to 2k, the k/2 elements appended since the last resize hold k credits, enough to copy all k elements. Credit never goes negative, so the charge is a valid amortised bound.

### Potential method
Define a potential function Phi on the data structure state, with Phi(initial) = 0 and Phi >= 0 always. Amortised cost = actual cost + change in Phi. For the dynamic array take Phi = 2 * size - capacity (when at least half full). A normal append costs 1 and raises Phi by 2: amortised 3. A resizing append when size = capacity = k costs k + 1; Phi goes from k to 2 (size k+1, capacity 2k): amortised k + 1 + 2 - k = 3.

Use the same method for: union-find with path compression, splay trees, the two-stack queue (each element moved at most once from the input stack to the output stack, so O(1) amortised per operation), and incremental rehashing.

Pitfalls:
- Amortised is not worst case: a single append can still copy n elements. If a hard per-operation latency bound exists, preallocate capacity or use a structure with worst-case bounds.
- Shrinking at the same threshold as growing (halve when half full) can thrash; shrink at one quarter full.
- Amortised bounds assume the sequence starts from the empty or a known state; persistent or shared structures can break the argument.

## 5. Hostile-input notes

- Hash maps keyed by attacker-chosen strings: use a keyed, randomised hash (default in several runtimes) or cap the number of keys per request. Python randomises string hashing by default; integer hashes are not randomised.
- Sorting with a deterministic pivot can degrade to quadratic; standard-library sorts in mainstream languages use algorithms with good worst cases, which is one more reason to prefer them.
- Regular expressions with nested quantifiers on untrusted text can backtrack exponentially; prefer linear-time engines, possessive or atomic constructs, input length caps and timeouts.
- Recursive parsers on nested input need a depth limit.
- Deduplication via list membership (x in list) is O(n) per test; build a set.

## 6. Worked check: two-stack queue

```python
class TwoStackQueue:
    """FIFO queue from two stacks; each element is moved at most once."""

    def __init__(self) -> None:
        self._in: list[int] = []
        self._out: list[int] = []

    def push(self, x: int) -> None:
        self._in.append(x)

    def pop(self) -> int:
        if not self._out:
            while self._in:
                self._out.append(self._in.pop())
        if not self._out:
            raise IndexError("pop from empty queue")
        return self._out.pop()


from collections import deque
import random

rng = random.Random(7)
q, ref = TwoStackQueue(), deque()
for _ in range(10_000):
    if ref and rng.random() < 0.45:
        assert q.pop() == ref.popleft()
    else:
        v = rng.randint(0, 99)
        q.push(v)
        ref.append(v)
print("two-stack queue matches deque on 10000 random operations")
```

The amortised argument: every element is pushed onto the input stack once, moved once, and popped from the output stack once, so total work over m operations is at most 3m.

## 7. Selection checklist

- Hot operations and their frequencies are listed.
- The chosen structure's bound for each hot operation is written down, with its case (worst, expected, amortised).
- Expected-case structures facing untrusted input have keyed hashing or caps.
- Standard-library implementations are used unless a measured need justifies a custom one.
- Memory per element and peak memory are estimated for the planning-horizon n.
