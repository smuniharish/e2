# Hardening the comments dashboard: boundary types, XSS and crashes on deleted users

## Diagnosis

The four issues reinforce each other:

- **`as Comment[]`** is a compile-time claim with no runtime check. Types are erased, so whatever the API (or a proxy, cache, or older backend) returns flows into components as if it were valid. A deleted user arrives as `author: null`, but the type says it's always there.
- **`strict: false`** turns off `strictNullChecks`, so the compiler doesn't even flag that `author` can be null. The `!` assertions are noise that hide the real shape of the data.
- **`author!.name`** therefore throws `TypeError: Cannot read properties of null` at render time. Without an error boundary, the whole dashboard unmounts.
- **`dangerouslySetInnerHTML`** with user-authored content is stored XSS. Any commenter can post `<img src=x onerror=fetch('/api/token').then(...)>` and it runs in every viewer's session. The only reason it's there is bold formatting, so the fix is to support exactly that formatting and nothing else.

## Fix 1: parse, don't cast, at the fetch boundary

Model the real API contract, including deleted authors, and validate at runtime. Zod is shown here; any schema library with type inference works the same way.

```ts
import { z } from "zod";

const Author = z.object({
  id: z.string(),
  name: z.string().max(200),
  avatarUrl: z.string().url().optional(),
});

export const CommentSchema = z.object({
  id: z.string(),
  body: z.string().max(10_000),
  createdAt: z.string().datetime(),
  author: Author.nullable(),            // null when the user was deleted
});
export type Comment = z.infer<typeof CommentSchema>;

const CommentsResponse = z.array(CommentSchema).max(500);

export async function fetchComments(signal?: AbortSignal):
  Promise<{ ok: true; value: Comment[] } | { ok: false; error: string }> {
  const res = await fetch("/api/comments", { signal, headers: { Accept: "application/json" } });
  if (!res.ok) return { ok: false, error: `HTTP ${res.status}` };
  const parsed = CommentsResponse.safeParse(await res.json() as unknown);
  return parsed.success
    ? { ok: true, value: parsed.data }
    : { ok: false, error: "Unexpected comments payload" }; // log parsed.error.issues, not the body
}
```

If you'd rather keep good comments when one record is malformed, parse per item, drop invalid ones and report a count. Whether that's acceptable is a product decision. The type is now **derived from the schema**, so it can't drift from the validator. If the backend publishes OpenAPI, generate the schema from it instead.

## Fix 2: handle absence explicitly instead of using `!`

```tsx
function AuthorLabel({ author }: { author: Comment["author"] }) {
  if (author === null) return <span className="author author--deleted">Deleted user</span>;
  return <span className="author">{author.name}</span>;
}
```

For anything richer than present/absent (for example suspended or anonymous), switch to a discriminated union (`{ kind: "active", ... } | { kind: "deleted" }`) with a `never` exhaustiveness check, so new states become compile errors instead of runtime crashes. Also wrap the comment list in an error boundary, so a future bug degrades one panel instead of the page.

## Fix 3: keep bold formatting without executing HTML

The best option is to stop sending HTML at all. Store comments as plain text with a tiny markup (`**bold**`) and render it as React elements. React escapes all text, so there's nothing to inject:

```tsx
function renderBold(text: string): React.ReactNode[] {
  // Split on **...** pairs; odd indices are the bold segments.
  return text.split(/\*\*(.+?)\*\*/gs).map((part, i) =>
    i % 2 === 1 ? <strong key={i}>{part}</strong> : <React.Fragment key={i}>{part}</React.Fragment>);
}

export function CommentBody({ body }: { body: string }) {
  return <p className="comment-body">{renderBold(body)}</p>;
}
```

If the backend must keep sending HTML (existing data contains `<b>`/`<strong>`), sanitise it with a maintained allowlist sanitizer right before rendering, and allow only the tags you support:

```tsx
import DOMPurify from "dompurify";

const html = DOMPurify.sanitize(body, { ALLOWED_TAGS: ["b", "strong"], ALLOWED_ATTR: [] });
return <p className="comment-body" dangerouslySetInnerHTML={{ __html: html }} />;
```

Keep that in one `SafeCommentHtml` component and ban `dangerouslySetInnerHTML` everywhere else with a lint rule (`react/no-danger` with a single justified exception). As defence in depth, add a Content-Security-Policy without `'unsafe-inline'` scripts (for example `script-src 'self'`), so a sanitizer bypass can't run inline handlers. Consider Trusted Types if the browsers you support allow it. The server should also validate and size-limit comment bodies on write. Client-side rendering safety doesn't replace server-side input handling, because other clients (mobile, email digests) may render the same data.

## Fix 4: turn strictness on, incrementally

```jsonc
{
  "compilerOptions": {
    "strict": true,
    "noUncheckedIndexedAccess": true,
    "useUnknownInCatchVariables": true
  }
}
```

In an existing codebase, enable `strictNullChecks` first, then the other `strict` flags, fixing module by module. Use `// @ts-expect-error <reason>` for any temporary backlog and never `any` or `@ts-ignore`. Add typescript-eslint type-aware rules: `no-non-null-assertion`, `no-unsafe-assignment`/`no-unsafe-member-access` (which catch `any` from `res.json()`), `consistent-type-assertions` with `assertionStyle: "never"` for object literals, and `no-floating-promises`. Run `tsc --noEmit` in CI, because the bundler (Vite/esbuild) strips types without checking them.

## Verification

- **Parser unit tests** (Vitest). Cover: a valid payload, `author: null`, a missing `author` key (should this be rejected or treated as null? decide and test it), wrong types (`id: 5`), an oversized array, and a non-array payload. Each returns the expected result variant and never throws.
- **Component tests** (React Testing Library):
  - A comment with `author: null` renders "Deleted user" and doesn't throw. This test fails on the old code.
  - `**hello**` renders a `<strong>` with the text "hello" (`getByText("hello").tagName === "STRONG"`).
  - XSS payloads render inert: `<img src=x onerror=alert(1)>`, `<script>`, `<a href="javascript:...">`, `**<svg onload=...>**`. Assert that no `img`, `script`, `svg` or `a[href^=javascript]` element exists in the container. Spy on `window.alert` and assert it's never called.
  - If the sanitizer route is used, the same payload suite runs against `SafeCommentHtml`.
- **Type gate:** `tsc --noEmit` passes with `strict: true`, and `grep` in CI shows no new `as Comment`, `!.` or `dangerouslySetInnerHTML` outside the allowed component.
- **End-to-end** (Playwright): seed a comment with a script payload, load the dashboard, and assert no dialog opens and the CSP header is present.

## Trade-offs and uncertainty

- Runtime validation adds a schema dependency and a few milliseconds for 500 comments. That's negligible, and it's the only thing that makes the types true.
- The markdown-subset renderer is safest, but it means migrating stored HTML (convert `<b>x</b>` to `**x**` once, server-side) or running both paths for a while. The sanitizer route is quicker but depends on keeping DOMPurify up to date.
- Fail-whole-list versus drop-invalid-items changes what users see. I'm assuming the API returns `null` for deleted authors. If it omits the field or returns a placeholder object, adjust the schema to match the real contract.
