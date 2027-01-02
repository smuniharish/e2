# FastAPI and Django

Freshness: last reviewed 2027-01 against the FastAPI release notes (0.170.9 of 2026-12-31 current, still pre-1.0), the FastAPI advanced-dependencies and lifespan docs, the Starlette threadpool documentation, and the Django 6.1 documentation and download page (6.1.4 current, 5.2 LTS, 6.2 LTS due April 2027). FastAPI is 0.x and ships several releases a week, so minor releases can change defaults; read the release notes for every bump in the lockfile.

Contents: 1. Choosing between them; 2. FastAPI dependencies and Pydantic v2; 3. FastAPI async and sync drivers; 4. FastAPI lifespan, background work and request limits; 5. Django ORM query shape; 6. Django migrations; 7. Django transactions; 8. Django security settings; 9. Django async scope; 10. Failure modes and recovery; 11. Verification; 12. Version notes; 13. Limitations.

## 1. Choosing between them

| Need | Lean towards | Reason |
|---|---|---|
| JSON API with typed contracts and generated OpenAPI | FastAPI | Signature-driven validation and schema from Pydantic models |
| Server-rendered pages, admin, auth, forms, sessions in one stack | Django | Batteries included; admin alone often settles it |
| Many relational models with complex queries and migrations | Django | Mature ORM and migration framework with autodetection |
| Mostly I/O fan-out (calls to other services, streaming) | FastAPI on ASGI with async clients | Event loop handles concurrent waits cheaply |
| Team already on Django, needs an API | Django plus an API layer (for example Django REST Framework or Django Ninja) | One ORM, one auth model, one migration history |
| Long-lived support window matters more than features | Django LTS | Published support dates; FastAPI has no LTS line |

Neither choice is about raw speed. The database, query shape and blocking calls usually dominate. Pick the framework whose defaults match the product (admin and server-rendered pages versus typed API contracts), then design the data access.

## 2. FastAPI dependencies and Pydantic v2

Dependencies are callables declared with `Depends()`; FastAPI resolves the graph per request and caches each dependency once per request unless `use_cache=False`.

```python
from collections.abc import AsyncIterator
from typing import Annotated
from fastapi import Depends, FastAPI, HTTPException
from sqlalchemy.ext.asyncio import AsyncSession

async def get_session() -> AsyncIterator[AsyncSession]:
    async with SessionLocal() as session:   # async driver, see section 3
        yield session                       # exit code runs after the response by default

SessionDep = Annotated[AsyncSession, Depends(get_session)]

@app.get("/orders/{order_id}")
async def read_order(order_id: int, session: SessionDep) -> OrderOut:
    order = await session.get(Order, order_id)
    if order is None:
        raise HTTPException(status_code=404)
    return OrderOut.model_validate(order, from_attributes=True)
```

Rules:
- Use `Annotated[...]` aliases for shared dependencies so signatures stay readable and overridable in tests with `app.dependency_overrides`.
- Dependencies with `yield` have a scope. The default (`"request"`) runs the code after `yield` once the response has been sent; `Depends(dep, scope="function")` runs it before the response. If the commit must succeed before the client sees 200, commit inside the endpoint or use `scope="function"`.
- Exceptions raised in the endpoint are thrown into the `yield` point. An `except` block that does not re-raise swallows the error; use `try/finally` for cleanup and re-raise in `except`.
- Return a response model (return annotation or `response_model=`) so fields not in the model are filtered out. Returning ORM objects without one leaks columns.
- Pydantic v2 only: current FastAPI requires `pydantic>=2.7` and has removed `pydantic.v1` support. Use `model_validate`, `model_dump`, `field_validator`, `model_validator` and `ConfigDict(from_attributes=True)`. v1 names (`parse_obj`, `.dict()`, `@validator`, `class Config`) are deprecated in Pydantic v2 and break on stricter settings.
- Use `ConfigDict(extra="forbid")` on input models when unknown fields should be rejected rather than ignored; Pydantic's default ignores them.
- `strict_content_type` is on by default since 0.132.0: JSON bodies need a JSON `Content-Type`. Old clients that send none will get errors after an upgrade; fix the client or opt out per app deliberately.

## 3. FastAPI async and sync drivers

FastAPI runs `async def` endpoints on the event loop and `def` endpoints (and `def` dependencies) in a worker threadpool. The mistake that causes most production stalls is a blocking call inside `async def`.

| Endpoint | Driver | Effect |
|---|---|---|
| `async def` | async driver (asyncpg, psycopg async, SQLAlchemy `AsyncSession`, httpx `AsyncClient`) | Correct; waits yield to the loop |
| `def` | sync driver (psycopg sync, SQLAlchemy `Session`, requests) | Correct; runs in the threadpool |
| `async def` | sync driver | Wrong; each call blocks the whole event loop for every request in that worker |
| `def` | async driver | Wrong; no loop to await on in the thread |

Threadpool limits: Starlette uses anyio's default limiter, 40 tokens per process, shared by sync endpoints, sync dependencies, sync background tasks, `FileResponse` and `UploadFile` operations. Forty slow sync DB calls exhaust it and every other sync path queues. Options:
- Keep sync code in `def` endpoints and size the database pool and the limiter together (`anyio.to_thread.current_default_thread_limiter().total_tokens`, set at startup). A limiter larger than the DB pool only moves the queue into the pool.
- Since 0.163.0, `Depends(get_session, max_concurrency=N)` caps how many requests hold that dependency at once; waiting requests do not occupy a worker thread. Set N to the pool size so excess requests queue cheaply in FastAPI rather than holding threadpool tokens while blocked on the pool. The limit belongs to the `Depends()` object: reuse one `Annotated` alias to share it across routes, because a fresh `Depends(..., max_concurrency=N)` per route gives each route its own N.
- Move a hot path to an async driver end to end, including the ORM session.
- For one blocking call inside async code, `await anyio.to_thread.run_sync(fn)` (or `starlette.concurrency.run_in_threadpool`). It still consumes a limiter token.
- CPU-heavy work belongs in a process pool or a job queue, not in either pool (see concurrency-performance-security.md).

## 4. FastAPI lifespan, background work and request limits

Startup and shutdown resources (connection pools, HTTP clients, model weights) belong to the lifespan, not module import.

```python
from contextlib import asynccontextmanager

@asynccontextmanager
async def lifespan(app: FastAPI):
    app.state.http = httpx.AsyncClient(timeout=5.0)
    yield
    await app.state.http.aclose()

app = FastAPI(lifespan=lifespan)
```

Since 0.166.0, dependencies can also use `Depends(dep, scope="lifespan")`: created once per worker process at startup and cleaned up at shutdown, and the docs now recommend them over a hand-written lifespan. A lifespan dependency can depend only on other lifespan dependencies, never on request data. Mounted sub-applications have their own lifespan. Each worker process (for example each Uvicorn or Gunicorn worker) runs its own lifespan, so "once" means once per process.

`BackgroundTasks` (from Starlette) runs after the response in the same process:
- Fine for small, loss-tolerant work such as a notification email or cache warm.
- Not durable. A crash, deploy or scale-in drops queued tasks; there is no retry.
- Sync tasks consume threadpool tokens; async tasks run on the event loop and can stall it if they block.
- For payments, exports, retries or work longer than seconds, use a real queue (Celery, RQ, Arq, a cloud queue) with idempotent consumers.

Request limits: since 0.164.0 `max_body_size` can be set on the app, router, `include_router` or a path operation (413 when exceeded; unlimited when unset). Since 0.165.0 form parsing has `form_limits` (defaults of 1000 fields, 1000 files and 1 MiB per part; 400 when exceeded). Set an explicit body limit on upload and JSON endpoints and keep the proxy limit consistent with it.

## 5. Django ORM query shape

QuerySets are lazy. Accessing a relation inside a loop issues one query per row (N+1).

| Relation | Use | SQL effect |
|---|---|---|
| ForeignKey, OneToOne (forward) | `select_related("author")` | JOIN in the same query |
| Reverse FK, ManyToMany | `prefetch_related("tags")` | One extra query per relation, joined in Python |
| Filtered or ordered prefetch | `Prefetch("items", queryset=Item.objects.filter(active=True))` | Controls the prefetched set |
| Only some columns | `only()`, `values()`, `values_list()` | Narrower rows; deferred fields cost a query each if touched later |
| Counts and sums | `annotate(Count(...))`, `aggregate()` | Done in SQL rather than Python |
| Existence | `.exists()` | `LIMIT 1` style check |

Other rules:
- Bulk writes: `bulk_create`, `bulk_update` and `QuerySet.update()` skip `save()` and signals; check the model does not depend on them.
- `iterator(chunk_size=...)` streams large result sets instead of caching them on the QuerySet.
- Race-free counters: `F("stock") - 1` inside `update()`, or `select_for_update()` inside `atomic()`.
- Assert query counts in tests (section 11) so N+1 regressions fail CI rather than production.

## 6. Django migrations

Migrations are code; review them like code and treat the database as shared with the previous release during a rolling deploy.

Safe change patterns (expand, migrate, contract):

| Change | Safe sequence |
|---|---|
| Add a required column | Add nullable (or with a database default), deploy, backfill in batches, then add `NOT NULL` |
| Rename a column | Add new, dual-write, backfill, switch reads, drop old in a later release |
| Drop a column | Stop reading and writing in code first, deploy, then drop |
| Large index on PostgreSQL | `AddIndexConcurrently` in a migration with `atomic = False` |
| Data backfill | `RunPython` with a reverse function, batched, in its own migration |

Backend behaviour matters. PostgreSQL wraps schema changes in a transaction, so a failed migration rolls back. MySQL does not support transactional DDL: a failed migration leaves partial changes that you must undo by hand. On MySQL and Oracle, `RunPython` runs in a transaction by default; mixing schema changes and data changes in one migration there can fail. Use `SeparateDatabaseAndState` when the database change is applied by other means (for example a concurrent index or an existing table) and only the model state needs updating; otherwise the autodetector drifts from reality.

Check with `manage.py makemigrations --check --dry-run` in CI (no missing migrations) and `manage.py sqlmigrate app 00NN` to read the SQL and its locks before production.

Approval: a production migration that locks or rewrites a large table, drops or renames columns, or runs a data backfill needs the database or service owner's sign-off, a rehearsal on a production-sized copy and a written rollback or fix-forward plan. Dropped columns and overwritten values cannot be restored by a reverse migration; confirm a tested backup first.

## 7. Django transactions

Django runs in autocommit by default. Group writes that must succeed together in `transaction.atomic()`.

```python
from django.db import transaction
from django.db.models import F
def place_order(cart):
    with transaction.atomic():
        order = Order.objects.create(customer=cart.customer)
        Stock.objects.filter(sku__in=cart.skus).update(qty=F("qty") - 1)
        transaction.on_commit(lambda: send_receipt.enqueue(order.pk))  # only after commit
    return order
```

Rules:
- Side effects outside the database (email, queue publish, cache invalidation) go in `transaction.on_commit()`; otherwise they fire for rolled-back work.
- Nested `atomic()` creates savepoints. Catching an `IntegrityError` inside an outer `atomic()` without its own inner `atomic()` leaves the transaction broken.
- `ATOMIC_REQUESTS = True` wraps each view in a transaction. Simple, but it holds a transaction for the whole view, including slow external calls; prefer explicit `atomic()` for anything that calls other services.
- Commit, rollback and autocommit changes are blocked inside `atomic()`; do not manage transactions by hand there.

## 8. Django security settings

Run `manage.py check --deploy` against the production settings module in CI. Checklist:

| Setting or component | Production value |
|---|---|
| `DEBUG` | `False` |
| `SECRET_KEY` | Long random value from the environment or a secret store; never committed; not shared with other environments |
| `ALLOWED_HOSTS` | Explicit host names |
| `SECURE_PROXY_SSL_HEADER` | Set only when the proxy always sets the header and strips client copies |
| `SECURE_SSL_REDIRECT`, `SECURE_HSTS_SECONDS` | Enabled once HTTPS is confirmed everywhere; add HSTS include-subdomains/preload deliberately |
| `SESSION_COOKIE_SECURE`, `CSRF_COOKIE_SECURE` | `True` |
| `CSRF_TRUSTED_ORIGINS` | Explicit origins with scheme |
| Middleware | `SecurityMiddleware` first, then sessions, `CsrfViewMiddleware`, auth, `XFrameOptionsMiddleware` |
| CSP | Since Django 6.0, `ContentSecurityPolicyMiddleware` with `SECURE_CSP` or `SECURE_CSP_REPORT_ONLY`; start report-only |
| `CONN_MAX_AGE` | Persistent connections where connection setup is expensive; size against the database's connection limit and the worker count |

Also: avoid `csrf_exempt` on cookie-authenticated views, keep raw SQL parameterised (`cursor.execute(sql, params)`, never f-strings), and treat `extra()` and `RawSQL` as review points.

## 9. Django async scope

Django supports `async def` views, async middleware and async ORM methods (`aget`, `acreate`, `async for` over QuerySets), plus async APIs for cache, auth, sessions and signals. Limits to plan around:
- Full async benefit only under ASGI. Under WSGI, async views run in a one-off event loop per request.
- Any synchronous middleware in the stack forces a switch into a thread per request; with `django.request` logging at DEBUG you can see the "adapted" middleware messages.
- Transactions are not supported with async queries; using one raises `SynchronousOnlyOperation`. Put transactional work in a sync function and call it with `sync_to_async`.
- Calling a sync-only API (the sync ORM is the main one) from a thread with a running event loop raises `SynchronousOnlyOperation`, even when called indirectly. `DJANGO_ALLOW_ASYNC_UNSAFE` disables the guard; use it only in notebooks or REPLs, never in a server.
- `sync_to_async` defaults to `thread_sensitive=True`, which serialises those calls on one thread per request context. Heavy use turns an async view back into sequential work.

Use async views for I/O fan-out and streaming; keep CRUD views that are mostly ORM work synchronous.

Background work: Django 6.0 added a Tasks framework (`django.tasks`) for defining and enqueuing tasks. It does not run tasks; the built-in backends are for development and testing, and the default `ImmediateBackend` runs work inline. Production needs a third-party backend and worker.

## 10. Failure modes and recovery

| Symptom | Likely cause | Recovery |
|---|---|---|
| FastAPI p99 jumps under load, CPU low | Sync driver or `time.sleep` inside `async def` | Move the endpoint to `def` or switch to an async driver; profile with `py-spy dump` to find the blocking frame |
| Sync endpoints queue while CPU and DB are idle | Threadpool limiter (40) exhausted | Shorten blocking calls, align limiter and pool size, or move hot paths to async |
| Client gets 200 but the row is missing | Commit in a `yield` dependency that runs after the response and fails | Commit in the endpoint or use `scope="function"`; log cleanup failures |
| 422s or 415-style errors after a FastAPI upgrade | Stricter defaults (Content-Type, body or form limits) | Read the release notes; fix clients or set the option explicitly |
| Tasks lost on deploy | `BackgroundTasks` used for durable work | Move to a queue with retries and idempotent handlers |
| Page makes hundreds of queries | N+1 on relations in templates or serializers | `select_related` / `prefetch_related`; add a query-count test |
| Migration hangs in production | Lock on a large table (index or `NOT NULL` add) | Cancel, then redo with a concurrent index or expand-migrate-contract |
| Half-applied migration on MySQL | No transactional DDL | Revert the partial changes by hand, fix, and split schema and data migrations |
| Email sent for an order that rolled back | Side effect inside `atomic()` | Move to `on_commit()` |
| `SynchronousOnlyOperation` in an async view | Sync ORM or transaction in async context | Wrap in `sync_to_async`, or make the view sync |

## 11. Verification

- FastAPI: test with `TestClient` (or `httpx.AsyncClient` with an ASGI transport) and `app.dependency_overrides`; use `with TestClient(app)` so the lifespan runs. Add a test that a blocking call is not on the loop for hot endpoints (for example a load test with concurrent requests, comparing latency against a single request).
- Django: `assertNumQueries` (or `CaptureQueriesContext`) around list views and serializers; `TestCase` wraps each test in a transaction, so use `TransactionTestCase` or `captureOnCommitCallbacks` to test `on_commit` behaviour.
- CI: `makemigrations --check --dry-run`, `check --deploy` with production settings, and a migration rehearsal against a production-sized copy for large tables.
- Load: run the real server (Uvicorn/Gunicorn workers) with production pool sizes; measure p50/p99, threadpool queueing and database connection counts together.

## 12. Version notes

| Item | Version context | Source |
|---|---|---|
| FastAPI | 0.170.9 current at review (0.x; no LTS). Pydantic v2 only (>=2.7) since 0.126.0; `pydantic.v1` removed in 0.128.0; Python 3.9 dropped in 0.129.0 and Python 3.10 dropped in 0.162.6 (so Python 3.11+); strict Content-Type default 0.132.0; `Depends(max_concurrency=...)` 0.163.0; `max_body_size` 0.164.0; `form_limits` 0.165.0; lifespan dependencies 0.166.0; `@contextmanager`/`@asynccontextmanager` dependencies 0.168.0; MCP support via `app.mcp()` 0.169.0; automatic `HEAD` for `GET` routes 0.170.0 | https://fastapi.tiangolo.com/release-notes/ , https://github.com/fastapi/fastapi/releases |
| FastAPI dependency scopes, concurrency limits, async model | `yield` dependency scopes; `max_concurrency`; `def` runs in the threadpool; lifespan dependencies recommended over a hand-written lifespan | https://fastapi.tiangolo.com/tutorial/dependencies/dependencies-with-yield/ , https://fastapi.tiangolo.com/advanced/advanced-dependencies/ , https://fastapi.tiangolo.com/advanced/lifespan/ , https://fastapi.tiangolo.com/async/ , https://fastapi.tiangolo.com/tutorial/background-tasks/ |
| Starlette threadpool | Default anyio limiter 40 tokens, shared | https://starlette.dev/threadpool/ |
| Django releases | 6.1 current (6.1.4; mainstream support to April 2027, security fixes to December 2027); 6.0 (6.0.11) extended support to April 2027; 5.2 LTS (5.2.20) to April 2028; 6.2 LTS due April 2027 with support to April 2030; 4.2 LTS ended April 2026. From 2028 Django moves to year-based versions released each January, each supported for three years; 6.2 is the last release under the old LTS scheme | https://www.djangoproject.com/download/ |
| Django Python support | 5.2: Python 3.10-3.14; 6.0: 3.12-3.14; 6.1: 3.12-3.15 (3.15 from 6.1.3) | https://docs.djangoproject.com/en/6.1/faq/install/ |
| Django async, transactions, tasks, CSP | Async limits; transactions unsupported in async queries; Tasks framework and CSP middleware since 6.0 | https://docs.djangoproject.com/en/6.1/topics/async/ , https://docs.djangoproject.com/en/6.1/topics/db/queries/ , https://docs.djangoproject.com/en/6.1/topics/tasks/ , https://docs.djangoproject.com/en/6.1/ref/csp/ |
| Django migrations and deployment | Backend DDL behaviour; `SeparateDatabaseAndState`; deployment checklist | https://docs.djangoproject.com/en/6.1/topics/migrations/ , https://docs.djangoproject.com/en/6.1/ref/migration-operations/ , https://docs.djangoproject.com/en/6.1/ref/contrib/postgres/operations/ , https://docs.djangoproject.com/en/6.1/howto/deployment/checklist/ , https://docs.djangoproject.com/en/6.1/topics/db/transactions/ |

## 13. Limitations

- Third-party layers (Django REST Framework, Django Ninja, SQLAlchemy, SQLModel, Celery) have their own release cycles and are not covered in depth here.
- The threadpool and lifespan details describe FastAPI on Starlette and anyio as of the versions above; a FastAPI minor release can change them.
- Lock behaviour for migrations differs by database engine and version; read the engine's DDL documentation before production changes.
- Django's support dates come from the download page roadmap and can shift; recheck before committing to an upgrade window.
