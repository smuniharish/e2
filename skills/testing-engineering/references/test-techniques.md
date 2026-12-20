# Test techniques with examples

Tool names and flags below are illustrative; verify them against the installed version before relying on them.

## 1. Test doubles in practice
Prefer, in order: real object (if fast and deterministic) > fake > stub > mock. Mocks couple tests to call sequences, so refactoring breaks them even when behaviour is unchanged.

```python
class InMemoryOrders:                      # fake
    def __init__(self): self._rows = {}
    def save(self, order): self._rows[order.id] = order
    def get(self, order_id): return self._rows.get(order_id)

def test_place_order_persists_and_reserves_stock():
    orders, stock = InMemoryOrders(), FakeStock({"sku-1": 5})
    service = OrderService(orders, stock)
    order = service.place("sku-1", qty=2)
    assert orders.get(order.id).status == "PLACED"   # state, not calls
    assert stock.available("sku-1") == 3
```

Keep fakes honest with a shared contract test run against both the fake and the real implementation:

```python
import pytest

@pytest.fixture(params=["fake", "postgres"])
def orders(request, pg_engine):
    return InMemoryOrders() if request.param == "fake" else PgOrders(pg_engine)

def test_get_missing_returns_none(orders):
    assert orders.get("nope") is None
```

Mock only where the interaction is the observable outcome and there is no state to inspect:

```python
from unittest.mock import Mock

def test_password_reset_sends_exactly_one_email():
    mailer = Mock()
    reset_password("a@example.com", mailer=mailer)
    mailer.send.assert_called_once()
    assert "reset" in mailer.send.call_args.kwargs["subject"].lower()
```

Rules of thumb:
- Do not mock types you do not own (HTTP clients, ORMs, cloud SDKs). Wrap them behind your own interface; test the wrapper with an integration test.
- A test needing more than two or three doubles usually signals a design with too many collaborators.
- Never add test-only methods to production classes to make mocking easier; use a seam.

## 2. TDD details
- One behaviour per test, named for the behaviour (`rejects_expired_token`), concrete values, no logic in the test.
- Watch it fail. A test that passes immediately either tests existing behaviour or is broken.
- The failure must be for the expected reason (assertion on behaviour), not an import error or typo.
- Minimum code: hard-coding is acceptable at first; the next test forces generalisation.
- Refactor only at green; run all tests after each refactoring step.
- Bug fix: write the test reproducing the bug first, see it fail, then fix.
- When TDD is awkward: exploratory spikes (throw the spike away, then test-drive), UI layout, and generated code. Say so explicitly instead of retrofitting tests that were never seen failing.

## 3. Property-based testing
Useful properties:
| Property | Example |
|---|---|
| Round trip | `decode(encode(x)) == x`; `parse(format(d)) == d` |
| Invariant | sorted output is ordered and a permutation of input |
| Idempotence | `normalise(normalise(x)) == normalise(x)` |
| Oracle / reference model | optimised implementation equals simple slow one |
| Metamorphic | adding a filter never increases result count |
| Stateful model | sequence of random operations on system matches an in-memory model |

TypeScript with fast-check:
```ts
import fc from "fast-check";
test("merge of sorted arrays is sorted", () => {
  fc.assert(fc.property(
    fc.array(fc.integer()), fc.array(fc.integer()),
    (a, b) => {
      const out = merge([...a].sort((x, y) => x - y), [...b].sort((x, y) => x - y));
      return out.every((v, i) => i === 0 || out[i - 1] <= v) && out.length === a.length + b.length;
    }));
});
```
Tips: constrain generators to valid domain values rather than filtering most inputs away; persist failing seeds/examples; add each shrunk counterexample as a normal regression test.

## 4. Fuzzing
Use for parsers, decoders, deserialisers, protocol handlers, file-format readers and anything handling untrusted bytes. Coverage-guided fuzzers mutate inputs to reach new code paths; combine with sanitizers (address, undefined behaviour) in native code.

Go (native fuzzing):
```go
func FuzzParseHeader(f *testing.F) {
    f.Add([]byte("Content-Type: text/plain"))
    f.Fuzz(func(t *testing.T, data []byte) {
        h, err := ParseHeader(data)
        if err != nil { return }
        out := h.Bytes()
        h2, err := ParseHeader(out)
        if err != nil || !h.Equal(h2) { t.Fatalf("round trip failed for %q", data) }
    })
}
// run: go test -fuzz=FuzzParseHeader -fuzztime=60s
```
Rust uses `cargo fuzz` (libFuzzer); Python can use Atheris; C/C++ use libFuzzer or AFL++. Practice:
- Seed with real samples; keep the corpus in the repository or artifact store.
- Assert properties (no crash, round trip, no unbounded allocation), not just "no exception".
- Run short fuzz sessions in CI on changed parsers and long sessions on a schedule.
- Every crash becomes a minimised regression test.

## 5. Contract testing
Consumer-driven contracts: each consumer records the requests it makes and the response fields it relies on; the provider verifies all consumer contracts in its own pipeline before deploying.
1. Consumer test runs against a mock provider generated from the expectations; produces a contract file.
2. Contract is published to a broker (or shared artifact) with version and branch.
3. Provider CI fetches contracts for consumers deployed in each environment and replays them against the real provider with provider states (test data set-ups).
4. A "can I deploy" check gates release on verified compatibility.
Assert only on fields the consumer uses, with type matchers rather than exact values, so providers can evolve. Schema-based checks (OpenAPI diff, protobuf breaking-change detection) complement contracts for public APIs with unknown consumers.

## 6. Mutation testing
A mutation tool changes the code (flip `<` to `<=`, remove a call, replace a return value) and re-runs tests; a surviving mutant shows behaviour that no test checks.
- Python: mutmut or cosmic-ray; JavaScript/TypeScript: Stryker; Java: PIT; Rust: cargo-mutants.
- Run on critical modules or changed files only; full runs are slow.
- Triage survivors: add an assertion, or mark equivalent mutants (no behavioural difference) as ignored with a reason.
- Mutation score is a diagnostic for test strength, not a target to game.

## 7. Performance tests
Define before running: workload model (request mix, data volume, arrival pattern), environment parity, warm-up, duration, and pass criteria as percentiles (for example p99 latency under 300 ms at 500 requests per second with error rate under 0.1%).

k6 example:
```js
import http from "k6/http";
import { check } from "k6";
export const options = {
  scenarios: { steady: { executor: "constant-arrival-rate", rate: 500, timeUnit: "1s",
                         duration: "10m", preAllocatedVUs: 200 } },
  thresholds: { http_req_duration: ["p(99)<300"], http_req_failed: ["rate<0.001"] },
};
export default function () {
  const r = http.get(`${__ENV.BASE_URL}/api/items?limit=20`);
  check(r, { "status 200": (res) => res.status === 200 });
}
```
- Use open-model (arrival-rate) load to avoid coordinated omission hiding latency.
- Microbenchmarks need a harness that handles warm-up and dead-code elimination (JMH for the JVM, criterion for Rust, pytest-benchmark for Python).
- Compare distributions across repeated runs; a single run is an anecdote.
- Load against shared or production systems needs authorisation.

## 8. Interpreting coverage
- Line coverage shows what was executed, not what was checked. A test with no assertions still raises coverage.
- Branch coverage is more informative; uncovered branches in error handling are common blind spots.
- Use coverage to find untested risky code (diff coverage on changed lines is the most actionable view), not as a pass threshold that drives low-value tests.
- High coverage plus surviving mutants means weak assertions; low coverage in a high-risk module is a gap worth closing.

## 9. Risk-to-test mapping template
| Risk / requirement | Failure impact | Test level | Technique | Test name(s) | Status |
|---|---|---|---|---|---|
| Duplicate charge on retry | Financial loss | Integration | Idempotency key test with real DB | `test_retry_does_not_double_charge` | Passing |
| Malformed upload crashes parser | Availability | Unit | Fuzzing + regression corpus | `FuzzParseUpload` | Scheduled nightly |
| Mobile client relies on `price.currency` | Broken clients | Contract | Consumer contract | orders_mobile contract | Verified in provider CI |

Freshness: tool names, flags and minimum versions are checked against each tool's current documentation; verify against the installed toolchain; last reviewed 2026-12.
