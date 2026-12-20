# Dockerfile patterns and runtime behaviour

Implementation detail for building and running containers correctly.

Freshness: verify BuildKit, buildx and base image details against current Docker/BuildKit documentation; last reviewed 2026-12.

## 1. Signal handling and PID 1
How a stop works: the runtime sends the stop signal (SIGTERM unless `STOPSIGNAL` says otherwise) to PID 1, waits for the timeout (Docker default 10 s; Kubernetes `terminationGracePeriodSeconds`, default 30 s), then sends SIGKILL.

| Entrypoint form | PID 1 | Receives SIGTERM? | Result |
|---|---|---|---|
| `ENTRYPOINT ["/server"]` | `/server` | Yes | Graceful if the app handles SIGTERM |
| `ENTRYPOINT /server` (shell form) | `/bin/sh -c` | Shell gets it; most shells do not forward | Killed after timeout (exit 137) |
| Script `#!/bin/sh ... /server` (no exec) | shell | Same problem | Killed after timeout |
| Script ending `exec /server "$@"` | `/server` | Yes | Graceful |
| `ENTRYPOINT ["tini", "--", "/server"]` | tini | Forwarded to child; zombies reaped | Graceful, safe for forking apps |

Because PID 1 gets no default signal dispositions, an app must install a SIGTERM handler explicitly, even if it would die on SIGTERM as a normal process. Typical handler behaviour:
1. Mark not ready (fail readiness) and stop accepting new connections.
2. Wait for in-flight requests with a deadline shorter than the grace period.
3. Flush telemetry and close pools.
4. Exit 0.

Exit codes: 128 + signal number. 137 = SIGKILL (OOM kill or timeout), 143 = SIGTERM, 130 = SIGINT.

Test it:
```shell
docker run -d --name t registry.example.com/orders:<sha>
time docker stop t                 # should finish in a few seconds, not the full timeout
docker inspect t --format '{{.State.ExitCode}}'   # expect 0 or 143, not 137
```

## 2. Layer ordering and caching
Order from stable to volatile:
1. `FROM` (digest-pinned)
2. OS packages (`apt-get update && apt-get install -y --no-install-recommends ... && rm -rf /var/lib/apt/lists/*` in one `RUN`)
3. Dependency manifests and lockfiles only (`package.json` + lockfile, `go.mod`/`go.sum`, `requirements.lock`, `Cargo.toml`/`Cargo.lock`)
4. Dependency install with cache mounts
5. Source copy and build
6. Metadata (`LABEL`, `EXPOSE`, `USER`, `ENTRYPOINT`)

Cache mount targets by ecosystem (BuildKit `RUN --mount=type=cache,target=...`):
| Ecosystem | Target |
|---|---|
| pip | `/root/.cache/pip` |
| npm | `/root/.npm` |
| Go modules / build | `/go/pkg/mod`, `/root/.cache/go-build` |
| Cargo | `/usr/local/cargo/registry` plus the project `target` directory (copy artefacts out in the same `RUN`, since cache mounts are not part of the image) |
| Maven | `/root/.m2` |
| apt | `/var/cache/apt` and `/var/lib/apt` with `sharing=locked` |

In CI, persist BuildKit cache across runners with `--cache-to`/`--cache-from` (registry or CI cache backends); verify the backend your CI supports.

## 3. Image size analysis
```shell
docker image ls registry.example.com/orders
docker image history --no-trunc registry.example.com/orders:<sha>
```
Common wins, roughly in order of impact: multi-stage build; distroless/slim base; removing package manager caches in the same layer that created them; excluding test data and docs via `.dockerignore`; avoiding `chown -R` on large trees in a separate layer (use `COPY --chown` instead, which does not duplicate the files); stripping debug symbols where crash analysis does not need them.

Deleting files in a later layer does not shrink the image; earlier layers still contain them.

## 4. Reproducibility
Inputs that change output: base image content, package versions, timestamps, file ordering, build paths, network-fetched content.
- Pin the base by digest and let a dependency bot propose digest updates.
- Use lockfiles with hashes; never run `apt-get upgrade` or install unpinned latest packages in the build.
- Set `SOURCE_DATE_EPOCH` (for example to the commit timestamp) so supported tools and BuildKit normalise timestamps; verify support in the installed BuildKit version.
- Strip build paths (`-trimpath` for Go; `--remap-path-prefix` for Rust).
- Compare two clean builds: identical digests, or diff the layers to explain the difference.

## 5. Language runtime notes
- **JVM**: modern JVMs are container-aware; size heap with `-XX:MaxRAMPercentage` (for example 70-75) instead of fixed `-Xmx` tied to host size; leave headroom for metaspace, threads and direct buffers.
- **Node.js**: Node as PID 1 does not handle SIGTERM by default; add `process.on('SIGTERM', ...)` with server close, or run under an init. `--max-old-space-size` limits only the V8 heap. Do not use `npm start` as the entrypoint (npm becomes PID 1 and may not forward signals); run `node` directly.
- **Python**: set `PYTHONUNBUFFERED=1` so logs appear immediately; WSGI/ASGI servers (gunicorn, uvicorn) handle SIGTERM with graceful worker shutdown; size worker count from the CPU limit, not host cores.
- **Go**: from Go 1.25, `GOMAXPROCS` defaults to the cgroup CPU limit on Linux (CPU requests are ignored) and tracks changes to it; older releases use the host CPU count, so set it explicitly there.
- **.NET**: container-aware by default; respect `DOTNET_` GC settings for memory limits.

## 6. Runtime limits and hardening flags
```shell
docker run --memory=512m --memory-swap=512m --cpus=1 --pids-limit=256 \
  --read-only --tmpfs /tmp:rw,size=64m \
  --cap-drop=ALL --security-opt=no-new-privileges \
  --user 10001:10001 image
```
- Equal `--memory` and `--memory-swap` disables swap for the container.
- Add specific capabilities back only with a documented reason (for example `NET_BIND_SERVICE` if a non-root process must bind below 1024; prefer a high port instead).

## 7. HEALTHCHECK
Useful for Docker Engine and Compose dependency ordering (`depends_on` with `condition: service_healthy`). Kubernetes ignores it. If used, call the app's own binary or a tiny static checker; keep `--interval`, `--timeout`, `--start-period` and `--retries` explicit:
```dockerfile
HEALTHCHECK --interval=30s --timeout=3s --start-period=20s --retries=3 \
  CMD ["/server", "healthcheck"]
```
This requires the app to implement a `healthcheck` subcommand.

## 8. Debugging a container
1. `docker logs <c>` and `docker inspect <c> --format '{{json .State}}'` for exit code, OOMKilled flag and timestamps.
2. Reproduce with the exact image digest and environment; avoid `latest`.
3. Shell-less image: `docker run --rm -it --entrypoint sh <debug-variant>` or, on Kubernetes, `kubectl debug --target`.
4. Permission errors: `docker run --rm --entrypoint id image` (if available) and check ownership of written paths.
5. Architecture: `docker image inspect image --format '{{.Architecture}}'`.

## 9. Review checklist
- [ ] `# syntax=docker/dockerfile:1` present when using BuildKit-only features.
- [ ] Builder and runtime stages named; runtime stage copies only artefacts.
- [ ] Base pinned by digest; no `latest`.
- [ ] Package installs and cache cleanup in the same `RUN`; `--no-install-recommends` for apt.
- [ ] No `ARG`/`ENV` carrying secrets; secret mounts used.
- [ ] Non-root `USER` with numeric UID (lets orchestrators verify `runAsNonRoot`).
- [ ] Exec-form `ENTRYPOINT`; scripts use `exec`.
- [ ] Logs to stdout; writable paths declared.
