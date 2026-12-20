# Interfaces, patterns and substitutability

## 1. Interface design rules

1. **Name the capability, not the mechanism.** `PaymentGateway.authorise()` rather than `HttpPaymentClient.postAuth()`.
2. **Make the common case simple.** Sensible defaults, few required parameters; push special cases into separate operations or option objects.
3. **Hide decisions.** No vendor types, SQL fragments, HTTP status codes or file paths in signatures of domain-facing interfaces.
4. **Specify the contract in the signature first, prose second.** Use types for units, identifiers and states (`Money`, `OrderId`, `Pending | Paid`) instead of bare primitives.
5. **Define errors as part of the interface.** For each operation list expected outcomes (not found, conflict, rejected), transient faults (timeout, unavailable) and programmer errors (violated precondition). Expected outcomes belong in return types or documented exceptions; programmer errors should fail fast.
6. **Define errors out of existence where possible.** An idempotent `ensure_deleted(id)` that succeeds when the item is already absent removes a whole error path for callers.
7. **State ownership and lifecycle.** Who closes the resource, whether returned collections are copies or views, whether the object is safe to share across threads or tasks.
8. **State performance expectations** when callers depend on them (constant-time lookup, streaming rather than loading everything, maximum page size).
9. **Keep interfaces small and role-specific.** A client that needs to read should not depend on write operations.
10. **Version deliberately.** Within a codebase, change all callers in one step; across teams, add before removing (expand, migrate, contract).

Interface review questions:

- Could a caller use this correctly without reading the implementation?
- What happens on every error path, and is that visible at the call site?
- Which likely change would force this signature to change? Can that be hidden?
- Is there a second implementation or a test seam that justifies an interface type, or would a concrete type do?

## 2. Substitutability rules

A subtype or alternative implementation can replace the original only if:

- **Preconditions** are the same or weaker (accept at least what the original accepted).
- **Postconditions** are the same or stronger (guarantee at least what the original guaranteed).
- **Invariants** of the supertype still hold after every operation.
- **History constraint:** the subtype does not allow state changes the supertype forbids (a mutable subtype of an immutable type breaks callers that cached values).
- **Errors:** no new kinds of failure that callers of the supertype are not prepared for.

Classic violations: a read-only collection that throws on `add` while the supertype promises `add` works; a square that keeps width and height equal under a rectangle interface with independent setters; a cache implementation that returns stale data where the interface promised read-your-writes.

### Contract tests run against every implementation (Python, runnable)

```python
from typing import Protocol


class KeyValueStore(Protocol):
    def put(self, key: str, value: bytes) -> None: ...
    def get(self, key: str) -> bytes | None: ...
    def delete(self, key: str) -> None: ...


class DictStore:
    def __init__(self) -> None:
        self._d: dict[str, bytes] = {}

    def put(self, key: str, value: bytes) -> None:
        self._d[key] = value

    def get(self, key: str) -> bytes | None:
        return self._d.get(key)

    def delete(self, key: str) -> None:
        self._d.pop(key, None)


class StaleCacheStore(DictStore):
    """Deliberately broken: writes are not visible until flush()."""

    def __init__(self) -> None:
        super().__init__()
        self._pending: dict[str, bytes] = {}

    def put(self, key: str, value: bytes) -> None:
        self._pending[key] = value

    def flush(self) -> None:
        self._d.update(self._pending)
        self._pending.clear()


def check_store_contract(make) -> list[str]:
    failures = []
    s = make()
    s.put("a", b"1")
    if s.get("a") != b"1":
        failures.append("read-your-writes violated")
    s.put("a", b"2")
    if s.get("a") != b"2":
        failures.append("overwrite not visible")
    s.delete("a")
    s.delete("a")  # idempotent delete must not raise
    if s.get("a") is not None:
        failures.append("delete not visible")
    return failures


assert check_store_contract(DictStore) == []
assert "read-your-writes violated" in check_store_contract(StaleCacheStore)
print("contract checks behave as expected")
```

Run the same contract suite against the in-memory fake used in tests and against the real adapter (in an integration stage). If the fake passes and the real one fails, the fake is lying and every test built on it is suspect.

## 3. Pattern selection: use and do-not-use

| Pattern | Problem it solves | Use when | Do not use when | Lighter alternative |
| --- | --- | --- | --- | --- |
| Strategy | vary an algorithm at run time | two or more real variants selected by configuration or input | only one variant exists | a function parameter |
| Adapter | make an external interface fit yours | wrapping a vendor SDK or legacy API behind your port | you control both sides | change one side |
| Facade | simplify a complex subsystem | callers repeat the same multi-step sequence | the facade would just forward one call | none |
| Factory or builder | complex or validated construction | many optional parts, invariants checked at build time | a constructor with a few parameters suffices | named constructor or keyword arguments |
| Observer or event | decouple producers from many consumers | consumers vary independently, order does not matter | a single known consumer, or ordering and error handling matter | direct call |
| Decorator | add behaviour around an interface (retry, metrics, caching) | cross-cutting behaviour composed per use | the wrapper changes the contract (for example hides errors) | explicit call in one place |
| State | behaviour depends on a lifecycle state with many transitions | transitions are complex and states have distinct behaviour | two or three states | an enum and a match statement |
| Template method | fixed algorithm with overridable steps | stable skeleton, few hooks | hooks multiply or subclasses override everything | pass functions for the steps |
| Repository | collection-like access to aggregates, hiding persistence | domain logic must be independent of storage | simple scripts or reporting queries | direct queries in a query module |
| Dependency injection container | wire large object graphs | many services with lifecycles in a large application | small programs; wiring is clearer by hand | a composition root function |
| Singleton | exactly one instance | a true process-wide resource with controlled access | for convenience; it is global state | pass the instance explicitly |
| Visitor | add operations over a stable closed type hierarchy | the hierarchy rarely changes, operations often do | types change often | pattern matching over a sum type |

Before adding a pattern, write one sentence: "Without it, we would have to ___ every time ___." If the blanks are hypothetical, do not add it.

## 4. Result and error modelling choices

| Situation | Model |
| --- | --- |
| Caller must handle several expected outcomes | sum type or tagged result (for example `Ok | NotFound | Conflict`) |
| Failure is exceptional and the caller cannot recover locally | exception or panic per language idiom, caught at a boundary that can respond |
| Partial success on a batch | per-item results plus an overall status |
| Transient infrastructure fault | typed error marked retryable; retries live in one layer only |

Never let one interface mix error styles (sometimes `None`, sometimes an exception, sometimes an error code) for the same kind of outcome.

## 5. Design review checklist

- [ ] Each module's hidden decision is stated in one sentence.
- [ ] Interfaces expose domain types, not vendor or transport types.
- [ ] Every operation's errors, ownership and concurrency are documented.
- [ ] Contract tests exist and run against every implementation, including fakes.
- [ ] Each pattern used has a recorded problem statement and at least two real uses or a required seam.
- [ ] No inheritance is used purely to share code.
