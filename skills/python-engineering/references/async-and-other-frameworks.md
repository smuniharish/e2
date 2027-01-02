# Async and other Python web frameworks: implementation notes

Freshness: versions from PyPI JSON on 2027-01-02; behaviour from each project's official docs on the same date. For selection see [Web frameworks](./web-frameworks.md); for Flask depth see [Flask](./flask.md); FastAPI and Django depth is in [FastAPI and Django](./fastapi-django.md).

Rules that apply to every async framework here:

- One blocked event loop stalls every connection in that process. Use async drivers, or move blocking and CPU-bound work to a thread or process pool or a job queue.
- In-process background tasks die with the process and are not retried. Anything that must happen (emails, payments, exports) goes to a durable queue.
- Run one process per core under a supervisor or container orchestrator, behind a reverse proxy that terminates TLS and enforces body and time limits. Trust forwarded headers only from known proxies.
- Performance claims in project docs are not your workload: measure with realistic payloads, database calls and concurrency.

## Litestar 2.25.0 (MIT)

An ASGI API framework with built-in dependency injection, OpenAPI generation, msgspec-based serialization (Pydantic, attrs and dataclasses also supported), DTOs, controllers, guards, and middleware for sessions, CSRF and rate limiting. Security backends include JWT and session auth.

- Declare dependencies with `Provide` at app, router, controller or handler level; lower layers override higher ones. Use DTOs to control which model fields are read or written, so internal fields never leak.
- Guards run before the handler and are the place for authorisation; still check object ownership inside the handler or service.
- Enable CSRF middleware when using cookie sessions; JWT in an `Authorization` header does not need it.
- Sync handlers must state whether they may block (run in a thread) rather than silently blocking the loop.
- Watch versioning: the `/latest/` docs may track a newer development line than the PyPI release; pin docs to the installed major (`docs.litestar.dev/2/`).

## Starlette 1.11.2 (BSD-3-Clause)

A lightweight ASGI toolkit or framework: routing (`Route`, `Mount`, `WebSocketRoute`), requests and responses, middleware, WebSockets, lifespan events, in-process background tasks and an httpx-based `TestClient`. FastAPI is built on it.

- Use it directly for small ASGI services, or as the base layer when building your own framework. Validation, auth policy and ORM are yours to add.
- `def` endpoints and sync background tasks run in a threadpool with a limited number of threads; long blocking calls exhaust it (see the existing registry source `starlette-threadpool`).
- Use the lifespan handler to create and close shared clients and pools; do not open them at import time.
- Middleware order matters: put trusted-host and HTTPS redirects outermost, auth before handlers.

## Quart 0.23.1 (MIT; requires Python 3.13+)

A reimplementation of the Flask API on asyncio, with WebSocket support. It depends on Flask and Werkzeug 3.x and uses Hypercorn as its server.

- Views, hooks and error handlers are `async def`; `await request.get_json()` and `await request.form` replace Flask's synchronous access.
- Flask extensions work only if they do not touch request data synchronously or assume WSGI; check each one.
- Wrap unavoidable sync code in `run_sync` so it runs in a thread.
- `app.run()` is for development only; deploy with Hypercorn or another ASGI server.
- Choose it over Flask when most work is async I/O or you need WebSockets with Flask-style code. Flask's own async views still hold one worker per request (see [Flask](./flask.md)).

## Falcon 4.4.0 (Apache-2.0)

A minimalist REST framework supporting both WSGI (`falcon.App`) and ASGI (`falcon.asgi.App`). Routes map URI templates to resource classes with `on_get`, `on_post` and similar responders.

- Resource instances and middleware are created once and shared across requests: keep per-request state in `req.context`, not on `self`, or you create cross-request data leaks in threaded servers.
- Use hooks (`@falcon.before`) and middleware for auth and validation; media handlers deserialize and serialize bodies.
- No ORM, templates or sessions are bundled; choose them explicitly.
- `falcon.testing` provides a test client for both app types.

## Sanic 25.12.1 (MIT; PyPI classifier Beta)

An async framework that ships its own production server with worker management (`sanic app:app --workers N`, or `--fast` for one per CPU), HTTP/3 support, and an optional ASGI mode under Uvicorn or Hypercorn.

- Use blueprints for structure and `app.ctx` for shared resources created in `before_server_start` listeners.
- `app.add_task()` runs in-process background work tied to the worker; use a queue for anything durable.
- Each worker is a separate process, so in-memory state is per worker.
- Releases follow a year.month scheme with long-term-support releases; read release notes before upgrading.

## Tornado 6.6.2 (Apache-2.0)

An asynchronous networking library and web framework. It is not based on WSGI and normally runs with one thread per process, which makes it suitable for long polling, WebSockets and many long-lived connections.

- Only `IOLoop.add_callback` is safe to call from other threads; every other Tornado call belongs on the loop thread.
- Run one process per CPU (Tornado's multi-process start, or a supervisor) behind a proxy; set `xheaders=True` only behind a trusted proxy.
- Use signed cookies with a strong `cookie_secret`; override `get_current_user` for authentication and use `@tornado.web.authenticated`.
- CSRF: 6.6 added a `cross_origin_protection` setting based on `Sec-Fetch-Site`; the docs say `xsrf_cookies` will start emitting deprecation warnings in 6.7. Check the security guide for the installed version.
- Check the `Origin` header in WebSocket handlers (`check_origin`).

## Pyramid 2.1 (Repoze BSD-derived licence)

A WSGI framework that starts small and scales to large apps, with URL dispatch or resource traversal, renderers, tweens (Pyramid's middleware) and an extensible configurator.

- Authentication and authorisation go through a single security policy object; views declare `permission=`, and ACLs on resources (common with traversal) grant them. Set a default permission so new views are not accidentally public.
- CSRF: use `SessionCSRFStoragePolicy` (or cookie storage) and enable default CSRF checks for unsafe methods.
- Use a session factory with secure cookie settings; the default signed-cookie session is not encrypted.
- Deploy under a WSGI server such as Waitress or Gunicorn.

## Bottle 0.13.5 (MIT; PyPI classifier Beta)

A single-file WSGI microframework with no dependencies outside the standard library: routing, templates, form and cookie helpers, plugins.

- The built-in server is a single-threaded `wsgiref` server for development. Pass `server='gunicorn'` or `'cheroot'`, or run the WSGI app under a real server, in production.
- Fits small internal tools, embedded admin pages and prototypes. Large apps soon need structure, validation and auth that Bottle leaves to you.
- `debug=True` exposes tracebacks; keep it off in production.

## CherryPy 18.10.0 (BSD; last PyPI release 2024-06-14)

An object-oriented framework: exposed methods on a tree of Python objects become URLs. It ships a threaded HTTP server (Cheroot) and can also be mounted as a WSGI app.

- Configure through config dicts or files per path; "tools" add behaviour such as sessions, static files and auth hooks.
- Use HTTPS, secure session settings and a proxy in front as with any framework.
- The last release is from mid-2024; confirm the project is still maintained and that security fixes land before starting new work on it.

## aiohttp 3.14.5 (Apache-2.0 AND MIT)

An asynchronous HTTP client and server library for asyncio, with client and server WebSockets, middlewares, signals and pluggable routing. It is a library rather than a batteries-included framework.

- Reuse one `ClientSession` per application (create it in a cleanup context or startup signal and close it on shutdown); a session per request leaks connections and is slow. Always set client timeouts.
- Store shared resources with typed app keys; do not use module globals.
- Deploy with `web.run_app` behind nginx under a supervisor, or with Gunicorn using `aiohttp.GunicornWebWorker`.
- Validation, auth and CSRF are third-party or your own; review them as part of the app.

## Django REST Framework 3.18.3 (BSD-3-Clause)

A Django extension for REST APIs: serializers for ORM and non-ORM data, class-based views, viewsets and routers, authentication and permission classes, throttling, pagination and a browsable API. This release supports Django 5.2, 6.0 and 6.1 and Python 3.10 and later (PyPI classifiers list 3.10 to 3.15).

- Set global defaults for `DEFAULT_AUTHENTICATION_CLASSES` and `DEFAULT_PERMISSION_CLASSES`; make "authenticated" the default, not `AllowAny`.
- Enforce object-level permissions with `has_object_permission` and by scoping `get_queryset()` to the current user; list endpoints do not call object permissions.
- Use explicit `fields` on `ModelSerializer` (never `__all__` on models with sensitive columns) and `read_only_fields` for server-owned values.
- `SessionAuthentication` enforces CSRF; token auth does not need it. Fix N+1 with `select_related`/`prefetch_related` in `get_queryset()`.
- Core DRF is synchronous; async needs were not verified here.

## Django Ninja 1.8.0 (MIT)

A Django extension for typed APIs using Pydantic v2 schemas and type hints, with OpenAPI generation and sync or async views, integrated with the Django ORM.

- Define request and response `Schema` classes; set `response=` so output is filtered to declared fields.
- Pass `auth=` at API, router or operation level; authorisation on objects remains your code.
- Async views must use Django's async ORM methods or `sync_to_async`; see the async limits in [FastAPI and Django](./fastapi-django.md).
- Choose it over DRF when the team prefers Pydantic types and does not need DRF's browsable API or ecosystem.

## Connexion 3.4.0 (Apache-2.0)

A spec-first framework: an OpenAPI document defines routes, parameters and security, and Connexion maps each `operationId` to a Python function and validates requests (and optionally responses) against the spec.

- Version 3 is built on ASGI. `AsyncApp` is the recommended choice for new projects; `FlaskApp` keeps the Flask ecosystem and eases migration from 2.x; `ConnexionMiddleware` wraps an existing ASGI or WSGI app.
- Run it with an ASGI server (for example Uvicorn) even for `FlaskApp`; v3 changed this from 2.x, so migrations need deployment changes.
- Security handlers are attached per OpenAPI security scheme; they authenticate but do not replace object-level authorisation.
- Keep the spec as the reviewed contract: changes to it change validation behaviour.

## Limitations

- Notes are condensed from official docs and PyPI metadata read on 2027-01-02; they do not cover every option or plugin.
- DRF and Django Ninja async depth, Sanic ASGI WebSocket details and Falcon WebSocket support were only partly verified.
- No benchmarks were run or quoted.
