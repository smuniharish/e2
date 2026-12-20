# Flaky tests and suite health

A flaky test passes and fails on the same code. Each flaky failure trains people to ignore red builds, which is how real failures ship. Treat flakiness as a defect with an owner.

## 1. Detecting flakiness
- Record every test result with commit, run id, duration and environment; a test with both outcomes on the same commit is flaky by definition.
- Re-run suspicious tests many times in isolation and in the full suite (for example `pytest -p no:randomly --count=50` with pytest-repeat, `go test -count=100 -run TestX`, `cargo test` in a loop). Verify plugin flags for the installed version.
- Randomise test order (pytest-randomly, `go test -shuffle=on`, Jest `--randomize` where supported) to expose hidden ordering dependencies; log the seed so failures reproduce.
- Run under load (parallel workers, CPU constrained containers) to expose timing assumptions.

## 2. Causes and fixes
| Cause | Symptom | Fix |
|---|---|---|
| Fixed sleeps for async work | Fails on slow CI machines | Wait on a condition with timeout (poll until state reached, await the event, use test hooks) |
| Shared mutable state between tests | Fails depending on order | Fresh fixtures per test; reset singletons; unique database schema or transaction rollback per test |
| Real clock / time zones / dates | Fails at midnight, month end, DST, in other locales | Inject a clock; freeze time; set explicit time zone and locale |
| Randomness without seed | Rare failures not reproducible | Seed and log the seed; make generators deterministic in tests |
| Unordered collections compared as ordered | Intermittent assertion failure | Compare as sets or sort before comparing |
| Network or third-party calls | Timeouts, rate limits | Local fake or container; contract tests for the real service |
| Port or file collisions in parallel runs | Address in use, file exists | Ephemeral ports; per-test temporary directories |
| Resource leaks (connections, threads) | Later tests fail or hang | Close in teardown; assert no leaked resources; per-test timeouts |
| Real race condition in product code | Intermittent wrong result | Fix the product, not the test; add a stress or deterministic-scheduling test |
| Test depends on container start timing | First test fails | Readiness checks (wait for log line or health endpoint), not sleeps |
| Floating-point comparison | Off-by-epsilon failures across platforms | Approximate comparison with justified tolerance |

Async waiting example:
```python
import time

def wait_until(predicate, timeout=5.0, interval=0.05):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if predicate():
            return
        time.sleep(interval)
    raise AssertionError("condition not met within timeout")

def test_job_completes(queue, worker):
    job_id = queue.submit("resize", image="a.png")
    wait_until(lambda: queue.status(job_id) == "DONE")
```

Injected clock example:
```python
from datetime import datetime, timedelta, timezone

class FixedClock:
    def __init__(self, now): self._now = now
    def now(self): return self._now
    def advance(self, delta): self._now += delta

def test_token_expires_after_ttl():
    clock = FixedClock(datetime(2024, 1, 1, tzinfo=timezone.utc))
    token = issue_token(ttl=timedelta(minutes=5), clock=clock)
    clock.advance(timedelta(minutes=5, seconds=1))
    assert not token.is_valid(clock)
```

## 3. Quarantine policy
1. When a test is confirmed flaky, move it to a quarantine group that still runs but does not block merges.
2. Open a defect with owner, evidence (failure rate, logs, seed) and a deadline.
3. Fix the cause, verify with repeated runs (for example 100 consecutive passes in parallel conditions), and return it to the blocking suite.
4. If not fixed by the deadline, decide explicitly: delete it (and record the lost coverage) or escalate. Do not let quarantine become permanent.
5. Never add blanket automatic retries. If a retry is temporarily allowed, record every retried pass as a flaky signal.

## 4. Keeping suites fast
- Measure: track total and per-test duration; the slowest few percent of tests usually dominate.
- Tier the suite: fast tier (unit and fast integration) on every change; slower integration, end-to-end and performance tiers on merge or schedule.
- Parallelise with isolation (per-worker databases or schemas, unique resource names).
- Reuse expensive containers per session and isolate tests via transactions or truncation, rather than starting a container per test.
- Push checks down: replace an end-to-end test with a contract plus component test when it catches the same defect.
- Run only affected tests in pre-merge where the build system supports dependency-aware test selection, but run the full suite before release.

## 5. Test data management
- Build data with factories/builders giving valid defaults and explicit overrides for the fields the test cares about.
- Never copy production personal data into fixtures; generate synthetic data or use properly anonymised sets with approval.
- Keep golden/approval files small, normalised and reviewed; a large unreadable snapshot is approved without being read.
- Version test data alongside the schema; migrations should update fixtures in the same change.

## 6. Suite health metrics
| Metric | Why |
|---|---|
| Flaky failure rate (flaky failures / total runs) | Trust in red builds |
| Fast-tier duration (p50, p95) | Whether developers run it |
| Escaped defects by level that should have caught them | Where the strategy is weak |
| Time from red build to fix | Whether failures are acted on |
| Quarantined test count and age | Whether quarantine is a graveyard |

Freshness: tool names, flags and minimum versions are checked against each tool's current documentation; verify against the installed toolchain; last reviewed 2026-12.
