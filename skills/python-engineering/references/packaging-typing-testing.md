# Packaging, typing and testing

Freshness: verify against current Python packaging, mypy, pyright and pytest documentation; last reviewed 2026-12.

## 1. Project layout

```text
orders/
  pyproject.toml
  README.md
  src/
    orders/
      __init__.py
      py.typed          # marks the package as typed for downstream checkers
      cli.py
      domain.py
      adapters/
        http.py
        db.py
  tests/
    conftest.py
    test_domain.py
    test_http.py
```

- `src/` layout forces tests to import the installed package, catching missing files in the wheel.
- Keep `__init__.py` light (no heavy imports or side effects at import time).
- Entry points live in `[project.scripts]`; `main()` parses arguments and configures logging, then calls library code.
- `py.typed` is needed only for distributed libraries whose types consumers should check.

## 2. Environments and lockfiles

| Task | pip + venv + pip-tools | uv | Poetry |
|---|---|---|---|
| Create environment | `python -m venv .venv` | `uv venv` (or implicit) | implicit |
| Add dependency | edit `pyproject.toml`, then re-run the pip-compile lock command | `uv add httpx` | `poetry add httpx` |
| Lock | `pip-compile --generate-hashes -o requirements.txt pyproject.toml` | `uv lock` | `poetry lock` |
| Install from lock | `pip-sync requirements.txt` or `pip install --require-hashes -r requirements.txt` | `uv sync` | `poetry install` |
| Run a command | activate, then run | `uv run pytest` | `poetry run pytest` |

Rules:
- Libraries declare compatible ranges (`httpx>=0.27,<1`) in `[project.dependencies]`; applications deploy from a lock with exact versions and hashes.
- Do not commit the virtual environment; commit the lockfile.
- Pin the interpreter version used in CI and production images; test the lowest and highest supported Python versions.
- Development-only dependencies belong in optional dependencies or dependency groups (`[dependency-groups]`, a newer standard; confirm your tool supports it).

## 3. Typing patterns

```python
from collections.abc import Iterable
from typing import Literal, Protocol, TypedDict, TypeVar, assert_never


class OrderRow(TypedDict):
    id: str
    status: Literal["open", "paid", "cancelled"]
    total_cents: int


class Clock(Protocol):
    def now_epoch(self) -> float: ...


T = TypeVar("T")


def first_or_default(items: Iterable[T], default: T) -> T:
    for item in items:
        return item
    return default


def describe(status: Literal["open", "paid", "cancelled"]) -> str:
    if status == "open":
        return "awaiting payment"
    if status == "paid":
        return "complete"
    if status == "cancelled":
        return "cancelled"
    assert_never(status)   # type checker errors if a new literal is not handled
```

Guidelines:
- Accept abstract types (`Iterable`, `Sequence`, `Mapping`) in parameters; return concrete types.
- Use `X | None` (3.10+) and narrow with `if x is None: ...` before use.
- `assert_never` is in `typing` from 3.11 (use `typing_extensions` on older versions). Python 3.12 also offers inline type-parameter syntax for generic functions (`def first[T]` followed by the parameter list); use it only if every supported version has it.
- `cast()` and `# type: ignore[code]` are escape hatches; leave a comment with the reason.
- `Any` disables checking; prefer `object` when you accept anything but do nothing type-specific.
- Runtime validation of external data is separate from static typing: parse JSON into dataclasses/models at the boundary.

mypy configuration ratchet for legacy code:
```toml
[tool.mypy]
python_version = "3.11"
warn_unused_ignores = true
disallow_untyped_defs = false

[[tool.mypy.overrides]]
module = ["orders.domain", "orders.adapters.*"]
strict = true
```

## 4. pytest patterns

```python
# tests/conftest.py
import pytest

from orders.domain import Money, OrderService


class FakeGateway:
    def __init__(self) -> None:
        self.charges: list[tuple[str, Money, str]] = []

    def charge(self, customer_id: str, amount: Money, idempotency_key: str) -> str:
        self.charges.append((customer_id, amount, idempotency_key))
        return f"ch_{len(self.charges)}"


@pytest.fixture
def gateway() -> FakeGateway:
    return FakeGateway()


@pytest.fixture
def service(gateway: FakeGateway) -> OrderService:
    return OrderService(gateway=gateway)
```

```python
# tests/test_domain.py
from decimal import Decimal
from pathlib import Path

import pytest

from orders.domain import parse_amount
from orders.export import export_orders


@pytest.mark.parametrize(
    ("raw", "expected"),
    [("10.00", Decimal("10.00")), ("0.01", Decimal("0.01")), (" 5 ", Decimal("5"))],
)
def test_parse_amount_accepts_valid_values(raw: str, expected: Decimal) -> None:
    assert parse_amount(raw) == expected


@pytest.mark.parametrize("raw", ["", "abc", "-1", "NaN"])
def test_parse_amount_rejects_invalid_values(raw: str) -> None:
    with pytest.raises(ValueError):
        parse_amount(raw)


def test_settings_read_from_environment(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("DATABASE_URL", "postgresql://localhost/test")
    monkeypatch.delenv("REQUEST_TIMEOUT_S", raising=False)
    from orders.settings import Settings
    settings = Settings.from_env()
    assert settings.request_timeout_s == 5.0


def test_export_writes_file(tmp_path: Path) -> None:
    target = tmp_path / "out.csv"
    export_orders([], target)
    assert target.read_text() == "id,status,total_cents\n"
```

Property-based testing with hypothesis:
```python
from hypothesis import given, strategies as st

from orders.codec import decode, encode


@given(st.text())
def test_encode_decode_round_trip(value: str) -> None:
    assert decode(encode(value)) == value


@given(st.lists(st.integers()))
def test_sorting_is_idempotent(xs: list[int]) -> None:
    assert sorted(sorted(xs)) == sorted(xs)
```

Testing guidance:
- Prefer fakes implementing a `Protocol` over deep `unittest.mock` patching; patch where a name is *looked up* (`orders.service.httpx`), not where it is defined.
- Use `pytest.raises(..., match=...)` to assert the right error.
- Async tests need a plugin (for example pytest-asyncio or anyio's pytest plugin); follow the project's choice.
- Mark slow and integration tests (`@pytest.mark.integration`) and register markers in configuration.
- Keep tests hermetic: no network, fixed time via an injected clock, temporary directories via `tmp_path`.

## 5. Settings and logging

```python
import os
from dataclasses import dataclass


@dataclass(frozen=True, slots=True)
class Settings:
    database_url: str
    request_timeout_s: float = 5.0
    log_level: str = "INFO"

    @classmethod
    def from_env(cls) -> "Settings":
        try:
            database_url = os.environ["DATABASE_URL"]
        except KeyError as exc:
            raise RuntimeError("missing required setting DATABASE_URL") from exc
        timeout = float(os.environ.get("REQUEST_TIMEOUT_S", "5"))
        if not 0 < timeout <= 60:
            raise RuntimeError("REQUEST_TIMEOUT_S must be in (0, 60]")
        return cls(
            database_url=database_url,
            request_timeout_s=timeout,
            log_level=os.environ.get("LOG_LEVEL", "INFO").upper(),
        )
```
Settings libraries (for example pydantic-settings) provide the same pattern with less code.

Logging rules:
- Libraries: `logger = logging.getLogger(__name__)`; never call `basicConfig` or add handlers other than `NullHandler`.
- Applications: configure once in the entry point (`logging.basicConfig(level=..., format=...)` or `logging.config.dictConfig`); emit JSON in services via a formatter.
- Use lazy formatting: `logger.info("charged order %s", order_id)`, not f-strings, so arguments are formatted only when emitted.
- `logger.exception("...")` inside `except` records the traceback.
- Never log secrets, tokens or full personal data.
