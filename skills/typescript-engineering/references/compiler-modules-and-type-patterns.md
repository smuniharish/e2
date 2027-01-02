# Compiler, modules and type patterns

Implementation detail for TypeScript configuration, packaging and advanced typing. Freshness: compiler options and Node.js module behaviour evolve between releases; verify against current TypeScript and Node.js documentation for the installed versions; last reviewed 2026-12.

## 1. Recommended compiler options

Application on Node.js (ESM). Since TypeScript 6.0, `strict` defaults to `true`, `types` defaults to an empty list and `rootDir` defaults to the folder containing `tsconfig.json`, so state these explicitly; options deprecated in 6.0 (for example `moduleResolution: "node"`, `baseUrl`, `target: "ES5"`, `outFile`) are not supported by the 7.x native compiler.
```jsonc
{
  "compilerOptions": {
    "target": "ES2022",
    "module": "NodeNext",
    "moduleResolution": "NodeNext",
    "types": ["node"],
    "strict": true,
    "noUncheckedIndexedAccess": true,
    "exactOptionalPropertyTypes": true,
    "noImplicitOverride": true,
    "noImplicitReturns": true,
    "noFallthroughCasesInSwitch": true,
    "useUnknownInCatchVariables": true,
    "verbatimModuleSyntax": true,
    "isolatedModules": true,
    "forceConsistentCasingInFileNames": true,
    "skipLibCheck": true,
    "outDir": "dist",
    "rootDir": "src",
    "sourceMap": true
  },
  "include": ["src"]
}
```

Bundled frontend application: same strictness flags, plus `"module": "ESNext"`, `"moduleResolution": "bundler"`, `"noEmit": true` (the bundler emits), `"jsx"` set for the framework, and `"lib": ["ES2022", "DOM"]` (from TypeScript 6.0 the iterable DOM declarations are part of `DOM`; older compilers also need `"DOM.Iterable"`).

| Option | Why |
|---|---|
| `strict` | Enables `strictNullChecks`, `noImplicitAny`, `strictFunctionTypes` and related checks; the baseline for any new code |
| `noUncheckedIndexedAccess` | Array and record index access returns `T \| undefined`, catching missing keys |
| `exactOptionalPropertyTypes` | Distinguishes "property absent" from "property set to undefined"; useful for patch semantics, adds friction with some libraries |
| `noImplicitOverride` | Requires `override` keyword, catching base-class renames |
| `useUnknownInCatchVariables` | Catch variables typed `unknown` (included in `strict` in current versions) |
| `verbatimModuleSyntax` | Imports/exports are emitted exactly as written; forces `import type` for type-only imports, avoiding accidental runtime imports and side effects |
| `isolatedModules` | Guarantees each file can be transpiled alone, required by most fast transpilers |
| `types` | Lists the global `@types` packages to load; an empty default since 6.0 means Node.js globals such as `process` need `"types": ["node"]` |
| `erasableSyntaxOnly` | Rejects syntax that needs code generation (`enum`, parameter properties, namespaces with values), matching runtimes that only strip types |
| `skipLibCheck` | Skips checking `.d.ts` in dependencies to save time; your own declarations are still checked when not in `node_modules` |

Migrating an existing codebase: enable one flag at a time, fix errors module by module, and do not mass-insert `any` or `@ts-ignore`. When a backlog is unavoidable, use `// @ts-expect-error <reason>` so the suppression fails once the error disappears.

## 2. Type-only imports

```ts
import type { Order } from "./order.js";
import { createOrder, type OrderInput } from "./order.js";
```
Under `NodeNext` resolution, relative ESM imports must include the emitted file extension (`.js`) even in `.ts` source, because Node.js resolves the emitted file.

## 3. ESM and CommonJS

How Node.js decides the format of a file:
| File | Format |
|---|---|
| `.mjs` / `.mts` | ESM |
| `.cjs` / `.cts` | CommonJS |
| `.js` / `.ts` | ESM if nearest `package.json` has `"type": "module"`, otherwise CommonJS |

Interop rules to remember:
- ESM can `import` CommonJS; the CJS `module.exports` becomes the default export, and named exports are available only when statically detectable.
- CommonJS can load ESM with dynamic `import()` (async). Node.js 20.19 and 22.12 onwards also allow `require()` of an ES module graph that has no top-level `await`; verify support in your minimum Node.js version before relying on it.
- `esModuleInterop` makes default imports of CJS modules behave like Node's ESM interop; from TypeScript 6.0 it is always on and can no longer be set to `false`.
- ESM has no `__dirname`; use `import.meta.dirname` where supported or `fileURLToPath(new URL(".", import.meta.url))`.

Library `package.json` (ESM-first, with types):
```json
{
  "name": "@acme/orders",
  "type": "module",
  "exports": {
    ".": {
      "types": "./dist/index.d.ts",
      "import": "./dist/index.js"
    },
    "./schemas": {
      "types": "./dist/schemas.d.ts",
      "import": "./dist/schemas.js"
    }
  },
  "files": ["dist"]
}
```
The `types` condition must come first in each conditional block. `exports` also acts as an encapsulation boundary: paths not listed cannot be imported by consumers. If you must ship CommonJS too, emit a separate build with `.cjs`/`.d.cts` files under a `require` condition and test both entry points; beware of dual-package hazards where state is duplicated if both copies load.

## 4. Sharing types between frontend and backend

```
packages/
  contracts/      # schemas + inferred types, no runtime deps beyond the schema library
  server/         # imports contracts; database, secrets, handlers
  web/            # imports contracts; never imports server
```
- Put schemas (not only types) in the shared package so both sides validate with the same rules.
- Never let the shared package import server-only modules; enforce with lint import restrictions or by making `contracts` a separate package with its own dependencies.
- Version contract changes compatibly: add optional fields, never change meaning of existing ones; old clients may still be running.
- Use project references for incremental builds:

```jsonc
// packages/server/tsconfig.json
{
  "extends": "../../tsconfig.base.json",
  "compilerOptions": { "composite": true, "outDir": "dist", "rootDir": "src" },
  "references": [{ "path": "../contracts" }]
}
```
Build all with `tsc -b`. Referenced projects need `composite: true` and `declaration` output.

## 5. Build tooling

| Tool role | Typical choice | Type-checks? |
|---|---|---|
| Type checking | `tsc --noEmit` / `tsc -b` | Yes |
| Library emit with declarations | `tsc`, or a bundler plus `tsc --emitDeclarationOnly` | Yes (tsc) |
| App bundling | Vite, esbuild, webpack, Rollup, framework CLIs | No (strip types only) |
| Running TS directly in dev/test | Fast transpilers or test runners with TS support; recent Node.js can strip erasable TS syntax | No |

Because fast tools do not type-check, CI must run `tsc` separately. Node.js strips types by default from 22.18 and 23.6, and the feature is marked stable from 24.12 and 25.2. It supports only erasable syntax (no `enum`, parameter properties, import aliases or `namespace` with runtime code), ignores `tsconfig.json`, does not support `.tsx`, and requires explicit file extensions in imports; set `erasableSyntaxOnly` and `verbatimModuleSyntax` so the compiler rejects what the runtime cannot strip. Verify against the installed Node.js version.

## 6. Type-level testing

Test public generic APIs so refactors do not weaken inference (`pluck` is the helper defined in section 10):
```ts
type Equal<A, B> =
  (<T>() => T extends A ? 1 : 2) extends (<T>() => T extends B ? 1 : 2) ? true : false;
type Expect<T extends true> = T;

type _1 = Expect<Equal<ReturnType<typeof pluck<{ a: number }, "a">>, number[]>>;

// @ts-expect-error - wrong key must be rejected
pluck([{ a: 1 }], "b");
```
Test runners such as Vitest provide `expectTypeOf` helpers; dedicated tools exist for testing published declaration files.

## 7. Useful type patterns

Derive instead of duplicating:
```ts
const STATUSES = ["draft", "published", "archived"] as const;
type Status = (typeof STATUSES)[number];               // "draft" | "published" | "archived"
const isStatus = (s: string): s is Status => (STATUSES as readonly string[]).includes(s);
```

Exhaustive mapping with `Record` and `satisfies`:
```ts
const statusLabel = {
  draft: "Draft",
  published: "Live",
  archived: "Archived",
} satisfies Record<Status, string>; // missing or extra keys are compile errors
```

Result type:
```ts
type Result<T, E = string> = { ok: true; value: T } | { ok: false; error: E };
```

Assertion function with a real runtime check:
```ts
function assertDefined<T>(v: T, msg: string): asserts v is NonNullable<T> {
  if (v === null || v === undefined) throw new Error(msg);
}
```

Readonly data:
```ts
function total(lines: readonly { priceMinor: number; qty: number }[]): number {
  return lines.reduce((sum, l) => sum + l.priceMinor * l.qty, 0);
}
```

Template literal types for constrained strings:
```ts
type EventName = `${"order" | "user"}.${"created" | "deleted"}`;
```

Avoid:
- `Function`, `Object`, `{}` as types; use precise signatures, `object` or `Record<string, unknown>`.
- Enums when a union of string literals suffices (unions erase cleanly and narrow better).
- Overly clever conditional types in application code; they slow the compiler and confuse readers.
- Optional properties used to model mutually exclusive states; use a discriminated union.

## 8. Async reference

| Need | API |
|---|---|
| All must succeed | `Promise.all` |
| Collect successes and failures | `Promise.allSettled` |
| First success wins | `Promise.any` (rejects with `AggregateError` if all fail) |
| First to settle wins | `Promise.race` |
| Timeout | `AbortSignal.timeout(ms)` passed to cancellable APIs |
| Combine cancellation sources | `AbortSignal.any([a, b])` where supported |

Process-level safety in Node.js:
```ts
process.on("unhandledRejection", (reason) => {
  logger.error({ reason }, "unhandled rejection");
  process.exitCode = 1;
});
```
This is a last-resort logger, not error handling; fix the floating promise that caused it.

Graceful shutdown: on `SIGTERM`, stop accepting new work, abort or await in-flight tasks with a deadline, close pools, then exit.

## 9. Review checklist

- [ ] No `any` in exported signatures; `unknown` at boundaries.
- [ ] Every `as` and `!` has a provable reason; prefer narrowing.
- [ ] `JSON.parse`, `fetch().json()`, env vars and storage reads go through a parser.
- [ ] Unions switched exhaustively.
- [ ] Relative imports carry correct extensions for the chosen resolution mode.
- [ ] `import type` used for type-only imports.
- [ ] Promises awaited, returned or explicitly handed to a handler; timers cleared.
- [ ] Exported functions have explicit return types.

## 10. More implementation patterns

### Branded identifiers
```ts
declare const brand: unique symbol;
type Brand<T, B extends string> = T & { readonly [brand]: B };

type UserId = Brand<string, "UserId">;
type OrderId = Brand<string, "OrderId">;

function toUserId(raw: string): UserId {
  if (!/^usr_[a-z0-9]{12}$/.test(raw)) throw new Error("Invalid user id");
  return raw as UserId; // the only place the assertion is allowed
}

declare function getOrder(id: OrderId): Promise<unknown>;
// getOrder(toUserId("usr_abcdefabcdef")); // compile error: UserId is not OrderId
```

### Generic constraint deriving types from data
```ts
function pluck<T, K extends keyof T>(items: readonly T[], key: K): T[K][] {
  return items.map((i) => i[key]);
}

const routes = {
  home: "/",
  order: "/orders/:id",
} as const satisfies Record<string, `/${string}`>;
type RouteName = keyof typeof routes; // "home" | "order"
```
`satisfies` checks the value against a type without widening it, so literal types are preserved.

### Bounded concurrency with cancellation
```ts
export async function mapLimit<T, R>(
  items: readonly T[],
  limit: number,
  fn: (item: T, signal: AbortSignal) => Promise<R>,
  signal?: AbortSignal,
): Promise<R[]> {
  signal?.throwIfAborted();
  const results = new Array<R>(items.length);
  const controller = new AbortController();
  const onAbort = () => controller.abort(signal?.reason);
  signal?.addEventListener("abort", onAbort, { once: true });
  let next = 0;
  async function worker(): Promise<void> {
    while (next < items.length) {
      controller.signal.throwIfAborted();
      const i = next++;
      results[i] = await fn(items[i] as T, controller.signal);
    }
  }
  try {
    await Promise.all(Array.from({ length: Math.min(limit, items.length) }, worker));
    return results;
  } catch (e) {
    controller.abort(e); // stop remaining workers on first failure
    throw e;
  } finally {
    signal?.removeEventListener("abort", onAbort);
  }
}

// Usage with an overall timeout:
// await mapLimit(urls, 8, (u, s) => fetch(u, { signal: s }).then((r) => r.text()), AbortSignal.timeout(30_000));
```
JavaScript is single-threaded, so `next++` between awaits is race-free.
