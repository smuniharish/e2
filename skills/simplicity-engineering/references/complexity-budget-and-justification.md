# Complexity budget and justification

Use this file to compare options by total complexity, to challenge each proposed mechanism with specific questions, and to remove accidental complexity safely. The scoring sheet is a thinking aid, not a formula: record the reasoning, not just the numbers.

## 1. Total-complexity scoring sheet

Score each option 0 (none) to 3 (high) on every dimension. Add a short note for any score of 2 or 3. Compare options side by side; a lower total is a hint, not a verdict, and any option that fails a mandatory requirement is out regardless of score.

| Dimension | What to count | 0 | 3 |
| --- | --- | --- | --- |
| Code | new modules, indirection layers, generated code, lines a maintainer must understand | reuses existing code | new subsystem |
| Runtime components | processes, services, stores, brokers, schedulers | none added | several stateful components |
| Operations | deployments, alerts, runbooks, backups, scaling rules, on-call knowledge | no new procedures | new on-call rotation or specialist skills |
| Failure modes | new partial failures, consistency anomalies, timeouts, retries | none | distributed consistency issues |
| Security surface | new endpoints, credentials, permissions, data copies, dependencies | none | new internet-facing component or sensitive data copy |
| Configuration space | options, feature flags, environment-specific behaviour | none | many interacting options |
| Cognitive load | concepts a new team member must learn before changing it safely | familiar patterns | novel framework or paradigm |
| Migration and lifecycle | upgrade cadence, data migration, deprecation burden, licence and support | none | major version churn or bespoke migration |
| Testability | ease of running realistic tests locally and in CI | unit tests suffice | requires complex environments |

Example comparison for "notify users when an order ships":

| Dimension | A: call email service in request with timeout and outbox table | B: new event bus plus notification microservice |
| --- | --- | --- |
| Code | 1 | 2 |
| Runtime components | 0 (existing database) | 3 (broker, new service, its store) |
| Operations | 1 (outbox relay job) | 3 |
| Failure modes | 1 (relay retries) | 2 (ordering, duplicates, broker outage) |
| Security surface | 0 | 2 |
| Configuration space | 0 | 2 |
| Cognitive load | 1 | 2 |
| Migration and lifecycle | 0 | 2 |
| Testability | 0 | 2 |
| Total | 4 | 20 |

Decision: A, with revisit trigger "a third consumer of shipping events appears, or relay lag exceeds 60 s at p95 for a week".

## 2. Justification questions by mechanism

Answer each in one or two sentences. "We might need it" is not an answer; name the requirement, the measurement or the second real case.

- **Abstraction layer, interface or factory:** How many implementations exist today? Which concrete change would the layer make cheaper, and how likely is that change? Is the layer deep (hides real complexity) or a pass-through?
- **New service:** Which requirement needs independent deployment, scaling, ownership or failure isolation? What is the cost of the network boundary (latency, partial failure, versioning)?
- **Cache:** What measured latency or cost problem does it solve? What is the invalidation rule and the staleness tolerance? What happens when the cache is cold or down?
- **Queue or background worker:** Is the work slow, bursty or failure-prone? How are retries, poison messages, ordering and duplicates handled? Who watches the backlog?
- **Dependency:** How much risky code does it replace? Is it maintained, licensed acceptably and small enough to audit? What does it pull in transitively?
- **Configuration option or feature flag:** Who will change it, when, and why can it not be a code change? When will it be removed?
- **Plugin or extension point:** Who outside the team will extend it, and is there a committed consumer? What compatibility promise does it create?
- **Agent loop or autonomous step:** Why can a fixed workflow or single call not do the job? What are the tools, stopping conditions, budgets and human checkpoints?
- **Custom framework or code generator:** Is there an existing, maintained option? Who will maintain this one after its author moves on?

## 3. Signals of accidental complexity in existing code

- Interfaces with exactly one implementation and no test-seam purpose.
- Classes whose methods only forward to another object.
- Configuration options that have had the same value in every environment for a long time.
- Feature flags that are fully rolled out or fully off for months.
- Layers named after patterns (Manager, Helper, Factory, Registry) whose removal would not change behaviour.
- Duplicate mechanisms for the same job (two HTTP clients, two logging libraries, two job schedulers).
- Services that are always deployed together and share a database.

## 4. Worked example: removing a needless factory and registry

Before: a registry and factory exist "in case we add more exporters", but there has only ever been one, and every call site asks for it by a string key.

```python
import csv
import io
from typing import Protocol


# ---------- Before ----------
class Exporter(Protocol):
    def export(self, rows: list[dict[str, str]]) -> str: ...


class CsvExporter:
    def export(self, rows: list[dict[str, str]]) -> str:
        buf = io.StringIO()
        if rows:
            w = csv.DictWriter(buf, fieldnames=list(rows[0]), lineterminator="\n")
            w.writeheader()
            w.writerows(rows)
        return buf.getvalue()


class ExporterRegistry:
    _registry: dict[str, type] = {}

    @classmethod
    def register(cls, key: str, exporter_cls: type) -> None:
        cls._registry[key] = exporter_cls

    @classmethod
    def create(cls, key: str) -> Exporter:
        try:
            return cls._registry[key]()
        except KeyError:
            raise ValueError(f"unknown exporter {key!r}") from None


ExporterRegistry.register("csv", CsvExporter)


def report_before(rows: list[dict[str, str]]) -> str:
    return ExporterRegistry.create("csv").export(rows)


# ---------- After ----------
def rows_to_csv(rows: list[dict[str, str]]) -> str:
    """Render rows as CSV with a header taken from the first row's keys."""
    buf = io.StringIO()
    if rows:
        writer = csv.DictWriter(buf, fieldnames=list(rows[0]), lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)
    return buf.getvalue()


def report(rows: list[dict[str, str]]) -> str:
    return rows_to_csv(rows)


samples = [
    [],
    [{"id": "1", "name": "Ana"}],
    [{"id": "1", "name": "Ana, Jr."}, {"id": "2", "name": 'Bo "B"'}],
]
for rows in samples:
    assert report_before(rows) == report(rows)
print("factory removal preserved output for", len(samples), "inputs")
```

Removal steps, each followed by a test run:
1. Characterise current output, including quoting edge cases (commas and quotes above).
2. Search for every use of the registry key and of the registry itself, including configuration files, reflection and string-built keys.
3. Introduce the plain function and switch call sites to it one at a time.
4. Delete the registry and the unused interface once no references remain; use `dead-code-and-lifecycle` checks if the registry was part of a published API.
5. Record the revisit trigger: "introduce a format interface when a second export format is a committed requirement".

If any step breaks a test or a consumer, revert that step alone and investigate before continuing; do not push later steps on top of a failing one.

What was removed: a mutable global registry (shared state across tests), a string-keyed lookup that could fail at runtime, an interface with one implementation, and two concepts a reader had to learn. What was kept: the behaviour, the tests and a clear seam (a function) that can be wrapped later.

## 5. When complexity is the right answer

Complexity is justified when it is the cheapest way to meet a mandatory requirement, for example:
- Redundancy and failover for a stated availability objective.
- Encryption, authentication and audit trails required by security or regulation.
- An index, cache or precomputation required to meet a measured latency budget.
- A separate deployable required for independent ownership by different teams.
- Input validation, timeouts, retries with backoff and idempotency keys for unreliable boundaries.

In these cases the simplicity work is to choose the least complex mechanism that satisfies the requirement and to keep it well-documented, not to remove it.

## 6. Review prompts

- What is the simplest thing that could meet every mandatory requirement here?
- Which part of this design would we delete first if we had to, and what would break?
- How many new concepts must the next maintainer learn?
- Which mechanisms exist for a future that has no evidence or date?
- Which revisit trigger would tell us we were wrong?
