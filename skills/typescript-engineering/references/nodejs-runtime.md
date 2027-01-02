# Node.js runtime

Implementation detail for server-side TypeScript and JavaScript on Node.js: the event loop, async patterns, streams and backpressure, worker threads, module systems, release lines, the permission model and production diagnostics. Freshness: written against Node.js 26 (latest LTS 26.15.1 "Lithium") with notes for 22 and 24, checked 2027-01-02; last reviewed 2027-01. The release schedule changes from Node.js 27 onward, so re-check section 7 before planning upgrades.

Contents: 1. Decision guidance | 2. Event loop | 3. Async patterns | 4. Streams and backpressure | 5. Worker threads and processes | 6. Module systems and TypeScript | 7. Release lines and upgrades | 8. Security and the permission model | 9. Diagnostics | 10. Failure modes and recovery | 11. Verification | 12. Version notes | 13. Limitations | 14. Review checklist

## 1. Decision guidance

| Question | Prefer | Avoid or justify |
|---|---|---|
| Runtime version for production | An Active or Maintenance LTS line with more than six months to end of life | Current, Alpha or odd-numbered lines up to 25 |
| CPU-heavy work (image resize, parsing, hashing large inputs) | A worker-thread pool, or partitioning into short chunks | Running it on the main thread inside a request handler |
| I/O concurrency | Native async I/O with bounded concurrency | Worker threads for network or file I/O |
| Moving large data | Streams composed with `pipeline` | Buffering whole files or responses in memory |
| New package module format | ESM, with `require(esm)` covering CommonJS consumers where the graph has no top-level await | Dual-publishing without a reason |
| Running TypeScript directly | Built-in type stripping for erasable syntax, type checking in CI | Expecting the runtime to type-check or honour `tsconfig` paths |
| Restricting what a process can touch | Permission model as a guard rail, plus OS/container isolation | Treating `--permission` as a sandbox for untrusted code |
| Request-scoped context (trace ids, tenant) | `AsyncLocalStorage` | Module-level mutable variables |

## 2. Event loop

One thread runs all JavaScript. The loop moves through phases (timers, pending callbacks, poll for I/O, check for `setImmediate`, close callbacks). Between callbacks, Node drains the `process.nextTick` queue and then the promise microtask queue.

- Any synchronous work longer than a few milliseconds delays every other request on the process. Typical culprits: `JSON.parse`/`JSON.stringify` on large payloads, synchronous `fs` or `crypto` calls, regular expressions with catastrophic backtracking on user input, and large array sorts.
- Recursive `process.nextTick` (or an unbounded promise chain that never yields) starves I/O, because the loop never reaches the poll phase.
- Partition long loops with `await setImmediate()` from `node:timers/promises` between chunks, or offload them (section 5).
- Measure instead of guessing: `perf_hooks.monitorEventLoopDelay()` gives a histogram of loop delay to export as a metric and alert on its high percentiles.

```ts
// Incorrect: one request with a large body blocks every other request
app.post('/import', (req, res) => {
  const rows = JSON.parse(req.body.toString())   // may take hundreds of ms
  res.json(summarise(rows))
})

// Correct: stream-parse, or hand the work to a worker pool and keep the loop free
app.post('/import', async (req, res) => {
  res.json(await pool.run({ kind: 'summarise', body: req.body }))
})
```

## 3. Async patterns

```ts
// Bounded concurrency with cancellation and a per-call deadline
export async function fetchAll(urls: readonly string[], signal: AbortSignal, limit = 8) {
  const results: Response[] = []
  let next = 0
  async function worker() {
    while (next < urls.length) {
      signal.throwIfAborted()
      const i = next++
      results[i] = await fetch(urls[i]!, { signal: AbortSignal.any([signal, AbortSignal.timeout(5_000)]) })
    }
  }
  await Promise.all(Array.from({ length: Math.min(limit, urls.length) }, worker))
  return results
}
```
On the first failure `Promise.all` rejects but the other workers keep fetching; abort a shared controller in a `catch` (as the `mapLimit` pattern in the compiler and type patterns reference does) when remaining work must stop.

- `Promise.all` for independent work that must all succeed; `Promise.allSettled` when partial results are acceptable and each failure is handled.
- Bound concurrency against downstream limits (database pool size, API rate limits); unbounded `Promise.all(items.map(...))` over thousands of items exhausts sockets and memory.
- Pass an `AbortSignal` through every layer and give each outbound call a timeout; a request whose client has gone away should stop its downstream work.
- Unhandled promise rejections terminate the process by default. Fix the missing `await` or `catch`; do not install a global handler that swallows them.
- Do not mix callbacks and promises in one API; use `node:util` `promisify` or the `node:fs/promises`-style APIs.
- Use `AsyncLocalStorage.run()` to carry request context across awaits instead of threading it through every function or storing it globally.

## 4. Streams and backpressure

Backpressure is the signal from a slower consumer to a faster producer. `writable.write()` returns `false` when the internal buffer passes `highWaterMark`; the producer must stop until `'drain'`. Ignoring it grows memory until the process is killed.

```ts
import { pipeline } from 'node:stream/promises'
import { createReadStream, createWriteStream } from 'node:fs'
import { createGzip } from 'node:zlib'

// Correct: pipeline propagates backpressure, errors and cleanup across all stages
await pipeline(createReadStream('in.csv'), parseCsv(), toNdjson(), createGzip(), createWriteStream('out.ndjson.gz'))
```

- Use `stream/promises` `pipeline` rather than chained `.pipe()`; `.pipe()` does not forward errors or destroy the other streams on failure, which leaks file descriptors.
- Async iteration (`for await (const chunk of readable)`) respects backpressure on the read side; when writing inside the loop, await `'drain'` if `write()` returns `false`.
- In custom `Transform` or `Writable` implementations, call the callback exactly once per chunk and propagate errors through it.
- For HTTP responses, pipe the stream to `res` through `pipeline` so a client disconnect stops the upstream read.
- Web Streams (`ReadableStream`, used by `fetch`) and Node streams interoperate through `Readable.fromWeb` / `Readable.toWeb`; pick one style per module.

## 5. Worker threads and processes

- Worker threads suit CPU-bound JavaScript. They do not speed up I/O, which Node's async I/O already handles more efficiently.
- Starting a worker costs milliseconds and memory; use a fixed-size pool sized to available cores, not a worker per request.
- Transfer `ArrayBuffer`s or share `SharedArrayBuffer`s for large data instead of structured-cloning copies; use `Atomics` for any shared-memory coordination.
- Apply a task timeout and terminate stuck workers; an infinite loop in a worker is otherwise invisible to the main thread's health checks.
- Use child processes (or separate services) for crash isolation or other runtimes; use multiple processes behind a load balancer or orchestrator for horizontal scale across cores.
- The libuv thread pool (default four threads) serves `fs`, DNS lookup, some `crypto` and `zlib` calls. Heavy use of those APIs can queue behind each other; measure before raising `UV_THREADPOOL_SIZE`.

## 6. Module systems and TypeScript

- ESM is the standard; `.mjs` is always ESM, `.cjs` always CommonJS, and `.js` follows the nearest `package.json` `"type"`.
- `require()` of an ES module is no longer experimental (v25.4.0; unflagged since 22.12 and 20.19). It works only when the ES module graph has no top-level `await`; otherwise Node throws `ERR_REQUIRE_ASYNC_MODULE` and callers must use `import()`.
- Use the `node:` prefix for built-ins and `package.json` `"exports"` to define the public entry points; packaging detail and `tsconfig` settings are in [Compiler, modules and type patterns](compiler-modules-and-type-patterns.md).
- Type stripping is stable (v25.2.0, v24.12.0) and on by default; it removes erasable type syntax without type checking. Enums, namespaces with runtime code and parameter properties are not erasable; `--experimental-transform-types` was removed in v26, so use a build step or third-party loader if you need them.
- Always run `tsc --noEmit` (or the project's type checker) in CI; the runtime will happily execute code that does not type-check.

## 7. Release lines and upgrades

| Line | Status on 2027-01-02 | End of life |
|---|---|---|
| 26.x "Lithium" | Active LTS | 2029-04-30 |
| 24.x "Krypton" | Maintenance LTS | 2028-04-30 |
| 22.x "Jod" | Maintenance LTS | 2027-04-30 |
| 20.x and odd lines up to 25 | End of life | - |
| 27.x | Alpha (Current from about 2027-04-22, LTS from about 2027-10-20) | 2030-04-30 |

- Production applications should use Active or Maintenance LTS only. LTS lines receive critical fixes for about 30 months in total.
- From Node.js 27 the cycle becomes annual: each major spends six months in Alpha, six in Current, then is promoted to LTS and stays in Active LTS for the 30 months without a separate Maintenance phase. Lines up to 26 keep the old schedule, where odd majors never became LTS.
- Alpha builds (`27.0.0-alpha.x`) are for library authors and CI only; their API and ABI may change between releases.
- Plan upgrades at least a quarter before end of life: teams on 22.x need a completed migration before 2027-04-30. Test native add-ons first, because a new major changes the ABI.
- Pin the runtime in `engines`, the container base image tag and CI, and let automated updates raise patch versions for security releases.

## 8. Security and the permission model

- Node.js trusts any code it runs. Dependencies execute with the full authority of the process, so supply-chain controls (lockfiles, provenance, review of install scripts) are the primary defence.
- The permission model (stable since v23.5.0 and v22.13.0) restricts file system, network, child processes, workers, WASI, add-ons, FFI and OpenSSL stores when started with `--permission`, then grants access with `--allow-fs-read`, `--allow-fs-write`, `--allow-net`, `--allow-child-process` and similar flags. Violations throw `ERR_ACCESS_DENIED`.
- It is a seat belt against accidents by trusted code, not a sandbox: the docs state malicious code can bypass it. Symbolic links are followed outside granted paths, so granted directories must not contain relative symlinks.
- `--permission-audit` (added v25.8.0) logs violations through `diagnostics_channel` without denying them. Run it in staging to discover the grants a service really needs before enforcing.
- For untrusted code or tenant isolation, use OS-level isolation (containers with seccomp, separate users, VMs), not the permission model or `vm` contexts.
- Validate input at the HTTP boundary, set request body size limits and timeouts, and avoid building shell commands from input (`execFile` with an argument array instead of `exec`).
- Load secrets from the environment or a secret manager at start-up; `--env-file` is convenient for development but the file must never be committed.

## 9. Diagnostics

| Problem | Tool |
|---|---|
| High latency under load | Event-loop delay histogram (`monitorEventLoopDelay`), then a CPU profile with `--cpu-prof` |
| Memory growth | `--heapsnapshot-signal` or `v8.writeHeapSnapshot()` at two points in time and compare retained objects; `--heap-prof` for allocation sampling |
| Crashes in production | `--report-on-fatalerror` (and `process.report`) for a JSON diagnostic report with stack, heap and libuv handles |
| Out-of-memory with containers | Check `--max-old-space-size` against the container memory limit; leave headroom for native memory and buffers |
| Lost request context in logs | `AsyncLocalStorage` for correlation ids; structured logging |

- Capture diagnostics from a production-like build; profiling a `--watch` development process misleads.
- Heap snapshots pause the process and can contain secrets and personal data; take them on a drained instance and handle the files as sensitive.

## 10. Failure modes and recovery

| Symptom | Likely cause | Recovery |
|---|---|---|
| p99 latency spikes while CPU is busy on one core | Synchronous work on the event loop | Profile; move work to a worker pool or partition it |
| Memory grows steadily during file exports | Ignored `write()` return value, or `.pipe()` leak on error | Use `pipeline`; honour `'drain'` |
| Process exits on a rare error path | Unhandled promise rejection | Add the missing `await`/`catch`; add a test for the path |
| Downstream API rate-limits or pool exhausted | Unbounded `Promise.all` | Bound concurrency; add timeouts and retries with backoff |
| `ERR_REQUIRE_ASYNC_MODULE` after a dependency update | Dependency added top-level await | Load it with `import()`, or pin and report upstream |
| TypeScript runs locally but fails types in CI, or enums crash at start-up | Type stripping does not check types or transform enums | Run the type checker; replace enums with const objects or add a build step |
| `ERR_ACCESS_DENIED` after enabling `--permission` | Missing grant | Use `--permission-audit` to list needs; grant the narrowest path or host |
| Security scanner flags the runtime as end of life | Line past EOL (for example 20.x) | Upgrade to a supported LTS; schedule the next upgrade |

## 11. Verification

- Load test with realistic payloads and watch event-loop delay, heap usage and open handles, not only throughput.
- Test cancellation: abort a client mid-request and confirm downstream calls and streams stop.
- Stream tests: feed a slow consumer and assert memory stays bounded.
- CI runs the type checker and tests on the exact Node version used in production, plus the next LTS ahead of an upgrade.
- For permission-model deployments, run the service under `--permission-audit` in staging and review the recorded violations before enforcing.

## 12. Version notes

- Release phases, schedule and end-of-life dates (including the annual schedule from 27.x): https://github.com/nodejs/Release (checked 2027-01-02); release status table and production guidance: https://nodejs.org/en/about/previous-releases.
- Event loop phases and `process.nextTick` starvation: https://nodejs.org/en/learn/asynchronous-work/event-loop-timers-and-nexttick; partitioning and offloading: https://nodejs.org/en/learn/asynchronous-work/dont-block-the-event-loop.
- Backpressure: https://nodejs.org/en/learn/modules/backpressuring-in-streams.
- Worker threads (CPU-bound use, shared memory): https://nodejs.org/api/worker_threads.html.
- `require(esm)` history and constraints: https://nodejs.org/api/modules.html (v26.15.1 docs).
- Type stripping stability and removed flags: https://nodejs.org/api/typescript.html.
- Permission model, audit mode and known limitations: https://nodejs.org/api/permissions.html; flags: https://nodejs.org/api/cli.html.
- `AsyncLocalStorage`: https://nodejs.org/api/async_context.html; `monitorEventLoopDelay`: https://nodejs.org/api/perf_hooks.html.

## 13. Limitations

- Framework-specific behaviour (Express, Fastify, NestJS) and alternative runtimes (Deno, Bun) are not covered.
- The concurrency helper in section 3 is illustrative; a maintained pool or queue library may be preferable for retries and metrics.
- Container memory sizing depends on the orchestrator and workload; measure rather than copying a flag value.
- Release dates for 27.x are the project's plan at review time and may change.

## 14. Review checklist

- [ ] Production runs an LTS line with more than six months of support left; the next upgrade is scheduled.
- [ ] No synchronous CPU-heavy work or synchronous I/O in request paths; event-loop delay is monitored.
- [ ] Outbound calls have timeouts and `AbortSignal`s; concurrency is bounded.
- [ ] Streams use `pipeline`; custom streams honour backpressure and call callbacks once.
- [ ] Worker threads are pooled and used only for CPU-bound work.
- [ ] Module format is deliberate; no reliance on `require(esm)` for modules with top-level await.
- [ ] Types are checked in CI regardless of runtime type stripping.
- [ ] Permission model (if used) is treated as a guard rail; untrusted code is isolated at the OS level.
- [ ] Diagnostic reports and profiles can be captured in production and are handled as sensitive data.
