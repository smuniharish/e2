# Flask engineering reference

Freshness: reviewed 2027-01-02 against PyPI (Flask 3.1.3 of 2026-02-18, Python >=3.9; Werkzeug 3.1.9; Flask-SQLAlchemy 3.1.1; Flask-WTF 1.3.0; Flask-Login 0.6.3; Flask-Migrate 4.1.0) and the Flask 3.1.x stable docs. Read the changelog before every Flask or Werkzeug bump; 3.1.1 and 3.1.3 were security releases.

For framework choice see [Web frameworks](./web-frameworks.md). For FastAPI and Django depth see [FastAPI and Django](./fastapi-django.md). For Quart and other async options see [Async and other frameworks](./async-and-other-frameworks.md).

## 1. Shape of a Flask service

Flask is a WSGI microframework: Werkzeug routing and request/response objects, Jinja templates, a signed-cookie session and a CLI. ORM, forms, auth, validation and migrations are extension choices the team owns, and unreviewed defaults (no CSRF, no body limit, no trusted hosts) become production behaviour.

A maintainable layout: `app/__init__.py` (factory), `app/extensions.py` (unbound extension objects), `app/config.py` (config classes, no secrets), one package per blueprint (`routes.py`, `schemas.py`, `service.py`), `tests/conftest.py`, and an unversioned `instance/` folder. Keep business logic in services that take plain arguments; views only translate HTTP, so most tests need no request context.

## 2. Application factory and blueprints

Build the app in a function so tests, CLI and workers can create isolated instances with different config, and so no module imports a global `app` (the usual source of circular imports).

```python
from flask import Flask

def create_app(config: dict | None = None) -> Flask:
    app = Flask(__name__, instance_relative_config=True)
    app.config.from_object("app.config.Base")
    app.config.from_prefixed_env()          # FLASK_SECRET_KEY -> SECRET_KEY
    if config:
        app.config.update(config)           # tests override last
    from .extensions import db, csrf, login
    db.init_app(app); csrf.init_app(app); login.init_app(app)
    from .orders.routes import bp as orders_bp
    app.register_blueprint(orders_bp, url_prefix="/orders")
    register_error_handlers(app)
    return app
```

Gunicorn can call the factory directly (`gunicorn 'app:create_app()'`); `flask --app app run` also discovers `create_app`.

Blueprints group routes, templates, static files, handlers and hooks for one area. `bp.before_request` runs only for the blueprint's routes; `bp.before_app_request` and `bp.app_errorhandler` apply app-wide. Nested blueprints prefix endpoint names (`parent.child.view`), so build links with `url_for`. Finish all setup inside the factory: Flask errors if setup methods run after the app has handled a request, since late changes would apply inconsistently across workers.

## 3. Contexts and context locals

Flask pushes an application context and a request context around each request (and an app context for `app.cli` commands). While pushed, `current_app` and `g` (app context) and `request` and `session` (request context) resolve through `contextvars`-backed proxies.

- `g` lives for one app context (normally one request): use it for per-request resources such as a lazily opened connection, never for data that must outlive the request. Extensions namespace their `g` keys.
- A new thread does not inherit the context. Passing `request` or a proxy to a thread or executor raises `Working outside of request context` or yields a stale object. Extract plain values first (`user_id = current_user.id`); if the worker needs the app, pass `current_app._get_current_object()` and push `with app.app_context():` inside it.
- "Working outside of application context" during setup means code ran at import time; move it into the factory under `with app.app_context():` or into a CLI command. In tests use `app.test_request_context(...)`, or better, pass arguments.
- Streaming generators run after the view returns; wrap them with `stream_with_context` if they read `request`.

## 4. Configuration

Layers, lowest to highest precedence: versioned defaults (`from_object`); a deployment file in the instance folder (`from_pyfile("settings.py", silent=True)` with `instance_relative_config=True`; the folder is meant to stay out of version control); the environment (`from_prefixed_env()`, prefix `FLASK_` by default, values parsed as JSON where possible, so `FLASK_MAIL_ENABLED=false` is a boolean); explicit test overrides. Put safe production values (secure cookie flags, `MAX_CONTENT_LENGTH`) in the base class and relax them only in dev/test subclasses, so a missing override fails safe.

- Secrets come from the environment or a secret manager, never the repository or logs. Fail at startup if `SECRET_KEY` is missing in production.
- `FLASK_ENV` and `app.env` were removed in 2.3; choose the environment with your own config class or variable; `--debug` only in development.
- Set `TRUSTED_HOSTS` (3.1+) so external URLs and password-reset links cannot be poisoned by a forged `Host` header.
- Validate config types and required keys at startup so a typo fails the deploy, not the first request.

## 5. Extensions

Follow the `init_app` pattern: create the extension object without an app at module level, bind it in the factory. The extension keeps no per-app state on itself; it stores state in `app.extensions["name"]` and finds the active app through `current_app`, so one object serves many app instances (tests, multi-tenant setups).

Before adopting an extension check its last release, supported Flask version, and support for `SECRET_KEY_FALLBACKS` and async views. Some widely used extensions release rarely (PyPI latest: Flask-Login 0.6.3 of 2023-10, Flask-Talisman 1.1.0 of 2023-08); an unmaintained extension in the auth path is a security decision.

## 6. Request lifecycle

Per request: `before_request` functions (app, then owning blueprint) -> view -> response conversion -> `after_request` functions -> response sent -> `teardown_request` -> `teardown_appcontext`.

- `before_request` returning a value skips remaining hooks and the view; use it for coarse gates (maintenance mode, API key presence), not object-level authorisation.
- `after_request` must return a response and does not run when an exception escapes: headers, not cleanup.
- Teardown functions always run, receive the exception, and hold cleanup (close connections, release locks); never raise from them.

## 7. Errors

Use one error shape for the whole API, for example `{"error": {"code": "...", "message": "...", "request_id": "..."}}`.

```python
from flask import json
from werkzeug.exceptions import HTTPException

class DomainError(Exception):
    status = 400; code = "bad_request"

def register_error_handlers(app):
    @app.errorhandler(HTTPException)
    def http_error(e):
        resp = e.get_response()              # keeps headers such as Allow on 405
        resp.data = json.dumps({"error": {"code": e.name.lower().replace(" ", "_"),
                                          "message": e.description}})
        resp.content_type = "application/json"
        return resp
    @app.errorhandler(DomainError)
    def domain_error(e):
        return {"error": {"code": e.code, "message": str(e)}}, e.status
    @app.errorhandler(500)
    def internal(e):
        app.logger.error("unhandled", exc_info=e.original_exception)
        return {"error": {"code": "internal", "message": "Internal error"}}, 500
```

- The `HTTPException` handler also catches routing 404/405 your code never raised; `get_response()` preserves status and headers.
- The 500 handler receives an `InternalServerError` with the cause in `original_exception`: log it, return a generic message, never a traceback or SQL.
- In debug mode the interactive debugger replaces the 500 handler; it allows code execution, so it must never be reachable outside a developer machine.

## 8. Proxies and WSGI middleware

Behind nginx, a load balancer or a platform router, `request.remote_addr`, scheme and host describe the proxy, not the client. Wrap the WSGI app with Werkzeug `ProxyFix`, setting each count to the number of proxies that actually set that header:

```python
from werkzeug.middleware.proxy_fix import ProxyFix
app.wsgi_app = ProxyFix(app.wsgi_app, x_for=1, x_proto=1, x_host=1, x_prefix=0)
```

Too high a count lets clients spoof their IP (defeating rate limits and audit logs) or scheme; too low yields proxy addresses and `http` redirect URLs. Do not add ProxyFix without a proxy, and confirm the outermost proxy overwrites client-supplied `X-Forwarded-*` values. Other WSGI middleware wraps `app.wsgi_app` the same way so `app` stays the Flask object.

## 9. Authentication, sessions and authorisation

The default session is a signed, not encrypted, cookie: readable by the user, not alterable. Store identifiers only. For server-side revocation keep sessions in Redis or a database, or compare a per-user session version on each request.

- Cookie flags: `SESSION_COOKIE_SECURE`, `SESSION_COOKIE_HTTPONLY`, `SESSION_COOKIE_SAMESITE="Lax"` (or `"Strict"`), bounded `PERMANENT_SESSION_LIFETIME`; `SESSION_COOKIE_PARTITIONED` (3.1+) only for embedded use.
- Login: verify with a slow hash (argon2/bcrypt via a maintained library, or Werkzeug `check_password_hash`), then `session.clear()` before setting the user id (prevents fixation).
- Key rotation: `SECRET_KEY_FALLBACKS` (added 3.1; 3.1.1 fixed signing-key order, so require >=3.1.1) lists old keys accepted for unsigning. Set the new key, move the old one to fallbacks, drop it after the maximum session lifetime. Extensions signing their own tokens may ignore fallbacks.
- Flask-Login supplies `login_user`, `current_user`, `@login_required` and a `user_loader` (return `None` for unknown ids). It does not authorise. Validate any `next` redirect target against your own host.
- Token APIs: verify signature, issuer, audience, expiry and an algorithm allow-list with a maintained JWT/OIDC library, or check opaque tokens against a store. Do not also accept the cookie session on that endpoint unless CSRF is enforced.
- Authorise on the server for every request: check ownership or role in the service (`order.owner_id == current_user.id`); return 404 when existence is sensitive. `@login_required` answers "is someone logged in", not "may this user touch this object".

## 10. CSRF

Every state-changing endpoint authenticated by cookies needs CSRF protection; Flask provides none. Flask-WTF's `CSRFProtect()` (bound with `csrf.init_app(app)`) enforces it app-wide. Render `{{ csrf_token() }}` in forms; for fetch/XHR read it from a meta tag and send `X-CSRFToken`. Exempt (`@csrf.exempt` or per blueprint) only endpoints without cookie auth, such as bearer-token APIs or signed webhooks, and record why. `SameSite=Lax` reduces but does not replace tokens (same-site subdomains, GET handlers with side effects).

## 11. Input validation

Flask exposes raw `request.args`, `request.form` and `request.get_json()`. Validate at the boundary into typed objects and pass only those inward.

```python
class CreateOrder(BaseModel):            # pydantic v2
    sku: str = Field(min_length=1, max_length=64)
    quantity: int = Field(gt=0, le=1000)

@bp.post("/")
def create():
    try:
        data = CreateOrder.model_validate(request.get_json())
    except ValidationError as e:
        return {"error": {"code": "invalid", "details": e.errors(include_input=False)}}, 422
    return service.create_order(current_user.id, data), 201
```

marshmallow (often via webargs or flask-smorest, which also emit OpenAPI) is the common alternative; pick one per service. For uploads use `secure_filename` plus a server-generated name, check type by content, and store outside the static folder.

## 12. Database

Flask-SQLAlchemy 3.x: `db = SQLAlchemy(model_class=Base)`, `db.init_app(app)`. `db.session` is scoped to the app context and cleaned up when it ends, so each request or CLI command gets its own session; outside those, push `app.app_context()`. Use SQLAlchemy 2.x style (`db.session.execute(db.select(Order).where(...)).scalars()`, `db.get_or_404`).

- One unit of work per request: commit once in the service, roll back on error, no commits inside loops.
- Migrations: Flask-Migrate wraps Alembic (`flask db migrate` / `upgrade`). Review every autogenerated script (it misses renames and data changes); run `upgrade` once per deploy, not at import or per worker.
- N+1: lazy relationships touched in loops, serializers or templates cost one query per row. Use `selectinload`/`joinedload`, or `lazy="raise"` so accidental lazy loads fail in tests; assert query counts on hot endpoints.
- Pool options (`pool_pre_ping`, `pool_recycle`, size) go in `SQLALCHEMY_ENGINE_OPTIONS`; workers x threads x pool size must fit the database connection limit. Without the extension, use `scoped_session` and call `remove()` in `teardown_appcontext`.

## 13. Async views

With `pip install "flask[async]"`, views, error handlers and hooks can be `async def` (since 2.0). Flask stays WSGI: per async view it starts an event loop in a thread, runs the coroutine to completion and returns. So each request still holds one worker (capacity does not rise; the gain is concurrency inside one request, such as `asyncio.gather` over outbound calls); tasks from `asyncio.create_task` are cancelled when the view returns; the per-request loop costs more than async-first frameworks; older extension decorators may not await async views (authors need `app.ensure_sync`); only asyncio is supported.

Choose Quart (the ASGI reimplementation of the Flask API) or another ASGI framework when most handlers are I/O-bound async, when you need WebSockets or long-lived streams, or when many slow connections must not each hold a worker. Gevent workers suit existing sync Flask code, but gevent monkey-patches the standard library, so verify each driver.

## 14. Background work

Do not start threads from a view for work that must complete: they die with the worker, have no retry and multiply across workers. Use a task queue (Celery, RQ, Dramatiq) or a database outbox. The Flask Celery pattern builds the Celery app in the factory with a task class that pushes `app.app_context()` around each task. Pass ids, not ORM objects; make tasks idempotent; enqueue after commit or via an outbox row in the same transaction.

## 15. Testing

```python
@pytest.fixture
def app():
    app = create_app({"TESTING": True, "SQLALCHEMY_DATABASE_URI": "sqlite://",
                      "WTF_CSRF_ENABLED": False})
    with app.app_context():
        db.create_all()
        yield app
        db.drop_all()

@pytest.fixture
def client(app):
    return app.test_client()     # and app.test_cli_runner() for a runner fixture

def test_create_rejects_zero(client):
    assert client.post("/orders/", json={"sku": "A", "quantity": 0}).status_code == 422
```

- Use `json=`, `data=` (forms, files), `follow_redirects=True` with `response.history`, and `client.session_transaction()` to seed a session; `runner.invoke(args=["db", "upgrade"])` for CLI commands.
- Keep one test with CSRF enabled and authorisation tests that request another user's object. Run query and migration tests on the production engine; SQLite hides type and locking differences.

## 16. Logging

Call `logging.config.dictConfig` before creating the app (otherwise Flask adds its `default_handler` to `app.logger`). Log structured records with a request id set in `before_request`; never log passwords, tokens, cookies or unneeded personal data. Send unhandled exceptions to an error tracker.

## 17. Security headers and limits

Set headers centrally in `after_request` with `resp.headers.setdefault`, or via Flask-Talisman after checking its maintenance: CSP (start from `default-src 'self'; frame-ancestors 'none'`), `X-Content-Type-Options: nosniff`, `Referrer-Policy`, and HSTS once the host is HTTPS-only.

- Jinja autoescaping does not stop `javascript:` URLs in `href`, unquoted-attribute injection, `Markup(user_input)` or `|safe`; CSP without `'unsafe-inline'` is the backstop. Serve uploads as attachments or from another origin.
- `MAX_CONTENT_LENGTH` is unset by default: set it. `MAX_FORM_MEMORY_SIZE` (500 kB) and `MAX_FORM_PARTS` (1000) bound multipart parsing (3.1+). Set limits and timeouts at the proxy and server too.
- Rate-limit login, reset and expensive endpoints with a shared store, keyed on the real client IP after ProxyFix.

## 18. Deployment

Never serve production with `flask run` or `app.run()`. Use Gunicorn (Unix, pre-fork; default sync worker suits most apps), Waitress (pure Python, runs on Windows), uWSGI or mod_wsgi, behind a reverse proxy that terminates TLS, buffers slow clients, serves static files and enforces limits.

```
gunicorn -w 4 -b 127.0.0.1:8000 --timeout 30 --access-logfile - 'app:create_app()'
```

- Workers: the Flask Gunicorn page suggests starting near CPU cores x 2 for sync workers; load-test from there. Add `--threads` only after checking thread safety; gevent workers for many slow I/O waits.
- Each worker imports the app separately, so module globals are per process; keep shared state (rate limits, caches, sessions) in Redis or the database.
- Per deploy: migrations once, `TRUSTED_HOSTS`, ProxyFix counts, secrets from the platform, cheap liveness and separate readiness checks.

## 19. Performance

Measure first: profile representative requests and count queries. Usual wins: fix N+1 queries and indexes; cache expensive reads with explicit invalidation; stream large responses; queue slow work; tune workers and pool size together. If slow I/O holding workers is the limit, change the execution model (gevent, Quart, ASGI).

## 20. Anti-patterns

Global `app` imported everywhere; committed `SECRET_KEY`; `is_admin` trusted from the cookie; `ProxyFix(x_for=5)` "to be safe"; `except Exception: pass`; `threading.Thread(target=send_email, args=(request,))`; `async def` around sync drivers; `db.create_all()` instead of migrations.

## 21. Review checklist

- [ ] Factory-built app; no setup after first request; config layered; secrets external; startup fails without `SECRET_KEY`; `TRUSTED_HOSTS` set.
- [ ] Session cookie `Secure`/`HttpOnly`/`SameSite`, bounded lifetime; rotation via `SECRET_KEY_FALLBACKS` (Flask >=3.1.1) documented.
- [ ] CSRF on every cookie-authenticated unsafe method; exemptions justified; object-level authorisation tested with a second user.
- [ ] Inputs validated into typed objects; one JSON error shape without internals; `MAX_CONTENT_LENGTH` and proxy limits set.
- [ ] ProxyFix counts match the proxy chain; security headers and CSP present; debugger unreachable.
- [ ] N+1 checked; migrations reviewed and run once per deploy; background work queued and idempotent.
- [ ] Production WSGI server behind a proxy; worker and pool sizes measured.
- [ ] Tests cover success, validation failure, auth failure, CSRF wiring and CLI commands.

## 22. Limitations

- Verified against Flask 3.1.x docs and PyPI on 2027-01-02; extensions change on their own schedules and were checked only where cited. Worker counts are starting heuristics, not benchmarks. Flask-Admin, flask-smorest/RESTX and GraphQL layers are out of scope.
