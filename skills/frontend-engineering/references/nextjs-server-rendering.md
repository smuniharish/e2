# Next.js server rendering

Implementation detail for Next.js App Router applications: rendering modes, the server/client component boundary, caching and revalidation with Cache Components, data fetching, Server Action security and deployment trade-offs. Freshness: written against Next.js 16 (npm `next` latest 16.5.3, `canary` 16.6.0-canary.43 when checked on 2027-01-02) with `cacheComponents: true`; last reviewed 2027-01. Caching semantics changed substantially between majors and the docs keep a separate "previous model" guide, so confirm which model a project uses before applying anything below.

Contents: 1. Decision guidance | 2. Rendering model | 3. Server and client components | 4. Caching and revalidation | 5. Data fetching | 6. Server Action security | 7. Proxy | 8. Deployment trade-offs | 9. Failure modes and recovery | 10. Verification | 11. Version notes | 12. Limitations | 13. Review checklist

## 1. Decision guidance

| Question | Prefer | Avoid or justify |
|---|---|---|
| Content identical for all users, changes on publish | `use cache` + `cacheTag` + long `cacheLife`, revalidated by a CMS webhook | Time-based revalidation every few seconds "to be safe" |
| Per-user content (cookies, headers, `searchParams`) | Uncached server component inside `<Suspense>` so the static shell still ships | Reading `cookies()` at the top of a layout, which makes every child wait |
| A mutation where the user must see their own change | Server Action + `updateTag` | `revalidateTag(tag, 'max')`, which may serve the stale value once more |
| Background refresh after a webhook or batch job | `revalidateTag(tag, 'max')` from a Route Handler | `revalidatePath('/')`, which over-invalidates |
| New project data access | A `server-only` Data Access Layer that authorises and returns minimal DTOs | Database queries scattered across components |
| Existing backend with its own auth | Call the existing HTTP API from server components (zero-trust) | Duplicating authorisation rules in Next.js |
| Fully static site, no per-request logic | Static export | Running a Node server you do not need |
| Self-hosted with more than one instance | Shared cache handler, shared action encryption key, reverse proxy | Default per-instance disk cache behind a load balancer |

Choose one data-access approach per codebase (HTTP API, Data Access Layer or component-level queries for prototypes only). Mixing them makes security review unreliable because reviewers cannot predict where authorisation happens.

## 2. Rendering model

With Cache Components, every route is prerendered into a **static shell** at build time. Each part of the tree ends up in one of three states:

| Part of the tree | What happens | Use for |
|---|---|---|
| Synchronous or cached (`use cache`) | Included in the static shell | Navigation, marketing copy, catalogue data |
| Reads runtime data inside `<Suspense>` | Fallback goes into the shell; content streams per request | Greeting, cart badge, personalised recommendations |
| Reads runtime data with no `<Suspense>` above it | Build or dev overlay reports a blocking route | Nothing; fix it |

- Runtime APIs are `cookies()`, `headers()`, `searchParams` and `params` without `generateStaticParams`. Reading them no longer turns the whole route dynamic; only the nearest `<Suspense>` boundary waits.
- `<Suspense>` does not make synchronous work dynamic. It only marks where async runtime work may stream.
- Non-deterministic values (`Math.random()`, `Date.now()`, `crypto.randomUUID()`) must be explicit: either inside a cached scope (value frozen for the cache lifetime) or after `await io()` inside `<Suspense>` (value per request).
- Short-lived caches (`seconds` profile, `revalidate: 0` or `expire` under five minutes) are excluded from prerendering and become dynamic holes.
- Contain render failures with the `error.js` convention at route level or `catchError` for a component subtree, placed like `<Suspense>`: around the part that may fail, not the whole page.

## 3. Server and client components

Server components run only on the server and may use secrets, databases and internal APIs. Client components (`'use client'`) also run on the server during prerendering but must be treated as browser code: anything passed to them as props is serialised into the page.

```tsx
// Incorrect: the whole row, including internal fields, reaches the browser
export default async function Page({ params }: { params: Promise<{ slug: string }> }) {
  const { slug } = await params
  const user = await db.user.findUnique({ where: { slug } })
  return <Profile user={user} />          // Profile is a client component
}

// Correct: the DAL returns only what the UI may show
import 'server-only'
export async function getPublicProfile(slug: string) {
  const viewer = await getCurrentUser()
  const row = await db.user.findUnique({ where: { slug } })
  if (!row) return null
  return { name: row.name, team: canSeeTeam(viewer, row) ? row.team : null }
}
```

- Put the `'use client'` boundary as low as possible (the interactive leaf, not the layout) so less code ships to the browser.
- Mark modules that hold secrets or business rules with `import 'server-only'`; importing them from a client component then fails the build.
- Only variables prefixed `NEXT_PUBLIC_` reach the browser, and they are inlined at build time. A value that must differ per environment cannot be `NEXT_PUBLIC_` in a promote-one-image pipeline; read it on the server instead.
- React taint APIs (`experimental.taint`) block specific objects or values from crossing to the client. They are experimental and a second layer only; the DTO is the primary control.

## 4. Caching and revalidation

```ts
import { cacheLife, cacheTag } from 'next/cache'

export async function getProducts(category: string) {
  'use cache'
  cacheLife('hours')          // stale 5m, revalidate 1h, expire 1d
  cacheTag('products', `products:${category}`)
  return db.product.findMany({ where: { category } })
}
```

- Arguments and captured variables form the cache key. Passing a session id into a cached function creates one entry per session; do it deliberately or not at all.
- Pair every `use cache` with an explicit `cacheLife`; the implicit `default` profile (stale 5m, revalidate 15m, never expires) is rarely what a reviewer expects.
- At runtime, cache entries are held in memory per instance by default and do not persist across serverless invocations. `'use cache: remote'` provides durable shared caching; `'use cache: private'` gives a lifetime to functions that read cookies or headers directly so they can join a prefetch.

| Invalidation | Where allowed | Semantics | Use when |
|---|---|---|---|
| `updateTag(tag)` | Server Actions only | Expires immediately and refreshes the calling route | The user must see their own write |
| `revalidateTag(tag, 'max')` | Server Actions and Route Handlers | Stale-while-revalidate | Webhooks and background refresh |
| `revalidatePath(path)` | Server Actions and Route Handlers | Everything cached for the path | Tags are unknown; broad client cache impact |

Revalidation and cookie writes are side effects: do them in actions or route handlers, never during render (Next.js blocks both in render).

## 5. Data fetching

- Fetch in server components at the level that needs the data and start independent requests together (`Promise.all`) to avoid server-side waterfalls.
- Deduplicate per-request work such as "current user" with React `cache()` in the DAL rather than passing the user object through props.
- Validate every client-controlled input (form data, `params`, `searchParams`, headers) on the server; never branch on flags such as `?isAdmin=true`.
- For existing backends, forward the caller's credentials explicitly and let the backend authorise; do not give the Next.js server a super-user token that bypasses backend checks.
- Client-side fetching (a server-state library in a client component) remains right for highly interactive views that poll or update frequently.

## 6. Server Action security

Every exported Server Action is a public POST endpoint. Page-level checks do not protect actions defined or imported on that page.

```ts
'use server'
import { z } from 'zod'
import { deletePost } from '@/data/posts'   // server-only DAL: authn + ownership check
import { updateTag } from 'next/cache'

const Input = z.object({ postId: z.string().uuid() })

export async function deletePostAction(raw: unknown) {
  const { postId } = Input.parse(raw)       // validate shape
  await deletePost(postId)                  // authenticate and authorise inside
  updateTag('posts')
  return { ok: true }                       // never return raw rows
}
```

- Authenticate and authorise inside every action (or the DAL it calls), including resource ownership to prevent insecure direct object references.
- Return only what the UI needs; return values are serialised to the client.
- Values captured by inline actions are encrypted and round-trip through the client. Encryption keys are generated per build, so actions only work against the build that rendered them. Do not rely on that encryption to hide secrets; capture ids, not sensitive values.
- For self-hosted multi-instance deployments, set `NEXT_SERVER_ACTIONS_ENCRYPTION_KEY` (base64 AES key of 16, 24 or 32 bytes) from a secret store so all instances agree; manage it like any other key with rotation.
- Actions accept POST only and Next.js compares `Origin` with `Host`/`X-Forwarded-Host`, aborting on mismatch. Behind proxies that rewrite hosts, list trusted hosts in `experimental.serverActions.allowedOrigins` rather than disabling the check.
- Add rate limiting to actions that send email, write heavily or call paid APIs.
- Unused actions are removed from the client bundle and action ids are non-deterministic; this reduces exposure but is not an access control.

## 7. Proxy

`proxy.ts` (the renamed and now preferred form of `middleware`) runs before rendering for redirects, rewrites and header changes.

- Without a `matcher` it runs on every request, including `_next/static`, image optimisation and `public/` files; add a negative matcher so auth redirects do not block assets.
- Do not rely on shared modules or globals in Proxy; it may be deployed separately from render code.
- Use Proxy for coarse routing (send anonymous users to login). Authorisation still belongs in the DAL and actions, because matchers can exclude paths and Server Actions are separate entry points that must check the caller themselves.
- Proxy is not available in a static export.

## 8. Deployment trade-offs

| Target | Gains | Costs and required configuration |
|---|---|---|
| Managed platform with native Next.js support | Cache, image optimisation and Proxy handled by the platform | Platform-specific limits and pricing; verify feature parity for the version in use |
| Single self-hosted `next start` instance | Works with defaults; local disk cache | Single point of failure; put a reverse proxy in front for slow-client, size-limit and rate-limit protection |
| Several self-hosted instances or Kubernetes pods | Horizontal scale | Per-pod caches diverge unless you configure `cacheHandler` to shared storage and set `cacheMaxMemorySize: 0`; share the action encryption key |
| Ephemeral or serverless compute | Scale to zero | Local disk and in-memory caches are short-lived; use remote caching for data that must stay warm |
| Static export | Any static host or CDN; no server to patch | No Proxy, no per-request rendering, no Server Actions; image optimisation needs a custom loader |

- Next.js marks dynamically rendered responses `private, no-cache, no-store`; a CDN that ignores `Cache-Control` and caches them will leak personalised pages. Check the CDN configuration, not only the app.
- Hashed static assets are sent as `public, max-age=31536000, immutable`; put them behind a CDN and keep the origin for HTML and data.
- To promote one image across environments, read environment-specific values at request time on the server (after `await connection()` or a runtime API) rather than at build time.

## 9. Failure modes and recovery

| Symptom | Likely cause | Recovery |
|---|---|---|
| Whole page waits for a slow personalised widget | Runtime API read without a `<Suspense>` boundary, or high in a layout | Move the read into a leaf component wrapped in `<Suspense>` |
| One user sees another user's content | Session-dependent data in a shared `use cache` scope, or CDN caching a private response | Key by user deliberately or use `use cache: private`; fix CDN to respect `Cache-Control` |
| Data stays stale after a write | `revalidateTag` stale window, or wrong tag | Use `updateTag` for read-your-own-writes; tag at the data function |
| Stale data on some pods only | Per-instance cache in a multi-instance deployment | Configure a shared `cacheHandler` and disable in-memory cache |
| Server Action calls fail after a deploy or only on some instances | Client rendered by an older build, or instances with different encryption keys | Set a shared `NEXT_SERVER_ACTIONS_ENCRYPTION_KEY`; handle the failure with a reload prompt |
| Attacker deletes others' records via direct POST | Action trusted page-level auth or client-supplied ids | Authorise inside the action against the resource owner |
| Secret appears in client bundle | `NEXT_PUBLIC_` prefix or client component importing a server module | Remove prefix, rotate the secret, add `server-only` |
| Styles and scripts fail to load for anonymous users | Proxy without a matcher redirects asset requests | Add a negative matcher for static paths |
| Build error about random or time values | Non-deterministic value outside cache or request scope | Cache it deliberately or call `await io()` inside `<Suspense>` |

## 10. Verification

- `next build` output: confirm which routes have a static shell and which holes stream; investigate any blocking-route insight.
- Fetch a personalised page twice as different users through the production CDN path and compare; check response `Cache-Control` headers.
- Call each Server Action directly with `curl` or a test client, without a session and as a non-owner, and confirm 401/403-equivalent failures.
- Search the built client bundle for known secret names and for `NEXT_PUBLIC_` values that should not be public.
- For multi-instance deployments, write on one instance and read on another to confirm cache invalidation and action decryption work across pods.
- Record Core Web Vitals before and after moving boundaries; see [Performance diagnosis](performance-diagnosis.md).

## 11. Version notes

- Support policy: 16.x is Active LTS (released 2025-10-21); 15.x is Maintenance LTS with security releases extended to 2027-01-31; 14.x and older are unsupported. Serve production from an Active or Maintenance LTS release only: https://nextjs.org/support-policy (checked 2027-01-02).
- Caching with Cache Components, `use cache` variants, runtime APIs and `io()`: https://nextjs.org/docs/app/getting-started/caching (page dated 2026-12-15). `partialPrefetching` should be set explicitly; the docs state both options become always-on in the next major.
- `cacheLife` profiles, `cacheTag`, `revalidateTag`, `updateTag`, `revalidatePath`: https://nextjs.org/docs/app/getting-started/revalidating (page dated 2026-11-11).
- Data security, Server Action threat model, closures and encryption, allowed origins: https://nextjs.org/docs/app/guides/data-security (page dated 2026-11-11).
- Self-hosting, reverse proxy, cache handler, cache headers, environment variables: https://nextjs.org/docs/app/guides/self-hosting (page dated 2026-12-03).
- Proxy (formerly middleware) and matcher behaviour: https://nextjs.org/docs/app/api-reference/file-conventions/proxy (page dated 2026-12-01).
- Package versions: npm registry dist-tags for `next`, checked 2027-01-02.

## 12. Limitations

- Covers the App Router with Cache Components. Projects without `cacheComponents` follow the previous caching model, where `fetch` options and route segment config drive behaviour; use that guide instead.
- The Pages Router, Edge-specific runtime limits, internationalised routing and image optimisation tuning are not covered.
- Managed-platform behaviour (cache persistence, regional execution, pricing) differs by provider and was not evaluated.
- The validation library in the Server Action example is illustrative; any schema validator that rejects unknown shapes serves the same purpose.

## 13. Review checklist

- [ ] The project's caching model (Cache Components or previous) is identified and documented.
- [ ] Every runtime API read sits inside a `<Suspense>` boundary close to where it is used.
- [ ] Every `use cache` has an explicit `cacheLife` and, where data changes on events, a `cacheTag`; no user-specific value is captured accidentally.
- [ ] Mutations use `updateTag` when the user must see their change and `revalidateTag(tag, 'max')` otherwise.
- [ ] Server-only modules import `server-only`; client components receive DTOs, not database rows.
- [ ] Every Server Action validates input, authenticates, authorises against the resource and returns minimal data.
- [ ] Multi-instance deployments share the cache handler and action encryption key; a reverse proxy fronts self-hosted servers.
- [ ] CDN respects `Cache-Control` for dynamic responses; the app runs on an LTS major.
