# Python web frameworks: classification and selection

Freshness: versions from PyPI JSON and official docs on 2027-01-02. Recheck before relying on them. There is no universal winner: the right choice follows the product's shape, the team's existing stack and the operational model. Depth lives in [Flask](./flask.md), [FastAPI and Django](./fastapi-django.md) and [Async and other frameworks](./async-and-other-frameworks.md).

## 1. Classification

| Framework | Kind | Interface | Builds on | Latest (PyPI) | Licence |
|---|---|---|---|---|---|
| Django | full-stack framework | WSGI+ASGI | - | 6.1.4 (2026-12-02) | BSD-3-Clause |
| Flask | microframework | WSGI | Werkzeug, Jinja | 3.1.3 (2026-02-19 upload) | BSD-3-Clause |
| FastAPI | API framework | ASGI | Starlette, Pydantic | 0.170.9 (2026-12-31) | MIT |
| Litestar | API framework | ASGI | own core, msgspec | 2.25.0 (2026-10-18) | MIT |
| Starlette | ASGI toolkit/framework | ASGI | - | 1.11.2 (2026-12-19) | BSD-3-Clause |
| Quart | microframework (async Flask API) | ASGI | Flask, Werkzeug, Hypercorn | 0.23.1 (2026-08-29) | MIT |
| Falcon | API framework (minimalist) | WSGI+ASGI | - | 4.4.0 (2026-09-30) | Apache-2.0 |
| Sanic | API framework (async, own server) | own server; ASGI mode | - | 25.12.1 (2026-05-31) | MIT |
| Tornado | async networking library + framework | own server (WSGI not a focus) | - | 6.6.2 (2026-12-02) | Apache-2.0 |
| Pyramid | microframework that scales up ("start small, finish big") | WSGI | WebOb | 2.1 (2026-03-11) | Repoze BSD-derived |
| Bottle | microframework (single file) | WSGI | stdlib only | 0.13.5 (2026-11-28) | MIT |
| CherryPy | microframework (object-oriented, own server) | own server + WSGI | Cheroot | 18.10.0 (2024-06-14) | BSD |
| aiohttp | async networking library (HTTP client and server) | own server | asyncio | 3.14.5 (2026-10-11) | Apache-2.0 AND MIT |
| Django REST Framework | framework extension (Django) | via Django | Django | 3.18.3 (2026-10-06) | BSD-3-Clause |
| Django Ninja | framework extension (Django) | via Django | Django, Pydantic v2 | 1.8.0 (2026-11-08) | MIT |
| Connexion | spec-first framework | ASGI (v3) | Starlette; optional Flask via `FlaskApp` | 3.4.0 (2026-12-09) | Apache-2.0 |

Notes: dates are PyPI upload timestamps (UTC). Sanic, Bottle and Quart declare "Development Status :: 4 - Beta" on PyPI even though they are widely deployed; CherryPy has had no PyPI release since 2024-06, so confirm activity before starting new work on it.

## 2. Selection matrix

Legend: "ext" = via a third-party extension; "-" = not provided, bring your own.

| | Primary purpose | Sync/async | Routing | Validation | Serialization | DI |
|---|---|---|---|---|---|---|
| Django | Server-rendered apps with admin, ORM, auth | sync; async views and partial async ORM | URLconf | forms, model validation | templates; JSON by hand or DRF/Ninja | - |
| Flask | Small-to-medium web apps and APIs, free stack choice | sync; async views run per-request loop | decorators, blueprints | ext (pydantic, marshmallow, WTForms) | `jsonify`/dict returns | - (app/request context) |
| FastAPI | Typed JSON APIs with OpenAPI | async-first; `def` in threadpool | decorators, routers | Pydantic v2 from signatures | Pydantic | `Depends` |
| Litestar | Typed APIs, larger structured apps | async-first; sync handlers opt into thread | decorators, controllers, routers | msgspec, Pydantic, attrs, dataclasses | msgspec; DTOs | built-in `Provide` |
| Starlette | Base for ASGI services and frameworks | async | `Route`/`Mount` lists | - | JSONResponse | - |
| Quart | Async apps with Flask API, WebSockets | async; sync via `run_sync` | Flask-style | ext | Flask-style | - |
| Falcon | Lean REST APIs, high control | WSGI sync or ASGI async app classes | resource classes | ext (media handlers, jsonschema) | media handlers | - (hooks, middleware) |
| Sanic | Async apps with its own multi-worker server | async | decorators, blueprints | ext | `json()` | ext |
| Tornado | Long-lived connections, custom protocols | single-threaded event loop | handler classes | - | manual | - |
| Pyramid | Apps that grow from small to large; traversal | sync | URL dispatch or traversal | ext (colander, etc.) | renderers | configurator, registries |
| Bottle | Tiny services, scripts, embedded UIs | sync | decorators | - | dict to JSON | plugins |
| CherryPy | OO apps with built-in threaded server | sync | object tree / dispatchers | - | tools | tools/plugins |
| aiohttp | Async HTTP client and server in one library | async | `RouteTableDef`, router | - | `json_response` | - (app keys, signals) |
| DRF | REST APIs on Django models | sync (async via third-party) | routers, viewsets | serializers | serializers, renderers | - |
| Django Ninja | Typed APIs on Django | sync and async views | decorators, routers | Pydantic v2 schemas | Pydantic | - (auth, params) |
| Connexion | Contract-first APIs from OpenAPI spec | async (`AsyncApp`) or Flask (`FlaskApp`) | from spec `operationId` | JSON Schema from spec | spec-driven | - |

| | ORM | Authn/z | Middleware | Background work | WebSockets | Testing | Deployment |
|---|---|---|---|---|---|---|---|
| Django | built-in ORM + migrations | built-in auth, permissions | middleware stack | `django.tasks` (6.0+, needs a third-party backend) or Celery | ext (not in core) | test client, `TestCase` | WSGI or ASGI server |
| Flask | ext (Flask-SQLAlchemy) | ext (Flask-Login), manual | WSGI middleware, hooks | queue (Celery/RQ) | ext only | `test_client`, CLI runner | Gunicorn/Waitress/uWSGI |
| FastAPI | bring your own | security utilities | Starlette middleware | `BackgroundTasks` (in-process) or queue | yes | `TestClient` (httpx) | Uvicorn, Hypercorn, etc. |
| Litestar | SQLAlchemy integration (docs) | guards, security backends (JWT, session) | built-in incl. CSRF, rate limit | background tasks, events | yes | `TestClient` | ASGI server |
| Starlette | - | `AuthenticationMiddleware` | ASGI middleware | `BackgroundTask` (in-process) | yes | `TestClient` (httpx) | ASGI server |
| Quart | ext | ext | ASGI + hooks | queue (check in-process helpers in docs) | yes | `test_client` | Hypercorn or other ASGI |
| Falcon | bring your own | hooks, middleware | middleware | queue | listed in docs (verify) | `falcon.testing` | any WSGI or ASGI server |
| Sanic | bring your own | ext / decorators | request/response middleware | `add_task` in-process or queue | yes | ext (sanic-testing) | `sanic` CLI workers or ASGI |
| Tornado | bring your own | `current_user`, signed cookies | `prepare`/`on_finish` | IOLoop callbacks, executor | yes | `AsyncHTTPTestCase` | own server, multi-process |
| Pyramid | ext (SQLAlchemy cookiecutter) | security policy, ACLs | tweens, WSGI middleware | queue | - | `pyramid.testing`, WebTest | WSGI server |
| Bottle | - | - | plugins, WSGI | queue | - | WebTest or WSGI client | Gunicorn/Cheroot |
| CherryPy | - | tools | tools, hooks | plugins | - | `cherrypy.test` helper | own server or WSGI |
| aiohttp | bring your own | ext | middlewares | asyncio tasks tied to app lifecycle, or queue | yes, client and server | test utilities / pytest plugin | `web.run_app`, Gunicorn `GunicornWebWorker`, nginx |
| DRF | Django ORM | authentication and permission classes, throttling | Django | Django | - | `APITestCase` | as Django |
| Django Ninja | Django ORM | auth classes | Django | Django | - | `TestClient` | as Django |
| Connexion | bring your own | security handlers per OpenAPI scheme | ASGI middleware stack | bring your own | - | ASGI test client | ASGI server (v3 requires running the Connexion app) |

Performance, security and maintenance across all rows: no framework's speed matters until you measure your workload; database access, blocking calls and serialization dominate. Security depends on defaults you keep on (CSRF, cookie flags, host validation, body limits) and on maintenance: prefer frameworks with a release in the last year and a published security process. Maintenance evidence per framework is in the [Python web-framework registry](../../../languages/ecosystems/python-web-frameworks.json) and [Async and other frameworks](./async-and-other-frameworks.md).

## 3. Decision guide by requirement

| Requirement | Shortlist | Why / watch out |
|---|---|---|
| Admin, auth, forms, server-rendered pages, relational data | Django | Batteries included; see [FastAPI and Django](./fastapi-django.md) |
| REST API on an existing Django codebase | DRF or Django Ninja | DRF: mature, serializers, browsable API; Ninja: Pydantic types and OpenAPI. Both share Django auth and ORM |
| New typed JSON API with OpenAPI | FastAPI, Litestar, Django Ninja | FastAPI is 0.x with frequent releases; Litestar has more built-ins (DTOs, guards, CSRF middleware) |
| API contract owned by an OpenAPI document | Connexion | Routing and validation come from the spec; v3 is ASGI and changed request objects |
| Small app or API, team knows Flask | Flask | Pick extensions deliberately; see [Flask](./flask.md) |
| Flask-style code but mostly async I/O or WebSockets | Quart | Flask extensions may not work unchanged |
| Minimal ASGI service, or building your own framework | Starlette | You assemble validation, auth and ORM |
| Lean, explicit REST API with few dependencies | Falcon | Resource classes; WSGI or ASGI |
| Async HTTP client and server in one library, internal services | aiohttp | Not a full framework; no validation layer |
| Many long-lived connections, custom protocols | Tornado, aiohttp | Single event loop: never block it |
| Self-contained async server with multi-worker management | Sanic | Beta classifier; review the release notes per upgrade |
| Tiny internal tool, single-file deploy, no dependencies | Bottle | Not for large apps; use a real WSGI server |
| Large app needing traversal or pluggable configuration | Pyramid | Smaller ecosystem; check extension maintenance |
| Legacy CherryPy app | CherryPy | No release since 2024-06; plan maintenance or migration |

Tie-breakers, in order: what the team already runs and can operate; the long-term support story (Django LTS versus 0.x release trains); the ecosystem for the hardest requirement (auth provider, ORM, admin); then measured performance on a representative workload.

## 4. Limitations

- The matrix summarises official docs read on 2027-01-02; cells marked "ext" or "-" mean the core framework does not ship it, not that no solution exists.
- Licence values come from PyPI metadata (licence expression or classifiers); confirm against the repository LICENSE file before distribution.
- No benchmark numbers are given; vendor or community benchmarks rarely match production workloads.
