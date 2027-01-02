# Comments dashboard: typed boundary, safe rendering, nullable authors

## Diagnosis

| Defect | Consequence |
|---|---|
| `await res.json() as Comment[]` | `as` does nothing at runtime. A changed API, an error payload (`{ "error": … }`), a proxy HTML page or a malicious field all pass straight into typed code. The types are lying |
| `strict: false` | `strictNullChecks` is off, so `author` is typed as always present even though the API omits it for deleted users. The compiler can't warn you |
| `author!.name` | Crashes the render (`Cannot read properties of null`). Without an error boundary it takes down the whole dashboard, not just one comment |
| `dangerouslySetInnerHTML={{ __html: c.body }}` | **Stored XSS**. Any user can post `<img src=x onerror=…>` and it runs in every viewer's session, with access to tokens, CSRF-protected actions and so on. This is the most severe issue here |

## Fix 1: turn on strictness (incrementally)

```jsonc
{
  "compilerOptions": {
    "strict": true,
    "noUncheckedIndexedAccess": true,
    "useUnknownInCatchVariables": true,
    "module": "ESNext", "moduleResolution": "bundler", "jsx": "react-jsx", "noEmit": true
  }
}
```

If the full flag set produces too many errors at once, enable `strictNullChecks` first (it's the flag that catches the author crash), fix errors module by module, and suppress leftovers only with `// @ts-expect-error <reason>` linked to a ticket, never with `any` or `@ts-ignore`. Add `tsc --noEmit` to CI, because Vite/esbuild strip types without checking them. Also add typescript-eslint rules `no-non-null-assertion`, `no-unsafe-*`, `no-floating-promises`, and `react/no-danger` set to error (allowed only in the one sanitising component below).

## Fix 2: parse the response at the boundary

Model the API honestly, with an author that can be absent, and parse `unknown` into that type once:

```ts
import { z } from "zod";

const Author = z.object({
  id: z.string(),
  name: z.string().max(200),
  avatarUrl: z.string().url().optional(),
});

export const CommentSchema = z.object({
  id: z.string(),
  body: z.string().max(20_000),
  createdAt: z.string().datetime(),
  author: Author.nullable().optional(),        // deleted users → null or missing
});
export type Comment = z.infer<typeof CommentSchema>;
const CommentList = z.array(CommentSchema).max(500);

export async function fetchComments(signal: AbortSignal): Promise<Comment[]> {
  const res = await fetch("/api/comments", { signal, headers: { Accept: "application/json" } });
  if (!res.ok) throw new Error(`GET /api/comments failed: ${res.status}`);
  const parsed = CommentList.safeParse(await res.json() as unknown);
  if (!parsed.success) {
    // Report the issue paths only, never the payload (it may contain user content/PII)
    console.error("comments schema mismatch", parsed.error.issues.map(i => i.path.join(".")));
    throw new Error("Unexpected comments response");
  }
  return parsed.data;
}
```

Decide deliberately whether one bad comment should fail the whole list or be dropped. If you want to drop it, parse each element with `safeParse`, keep the valid ones and count the rejects in telemetry. Put the schema in a shared contracts package so the server validates with the same rules. In `useEffect`, pass an `AbortController` signal and abort on unmount.

## Fix 3: handle deleted authors without `!`

```tsx
function AuthorLabel({ author }: { author: Comment["author"] }) {
  if (!author) return <span className="author author--deleted">[deleted user]</span>;
  return <span className="author">{author.name}</span>;
}
```

With `strictNullChecks` on, `comment.author.name` is now a compile error everywhere it isn't narrowed. The compiler finds the remaining crash sites for you. As defence in depth, wrap each comment (or the list) in a React error boundary so any future render bug degrades a single item.

## Fix 4: keep bold formatting without injecting HTML

Pick the option that matches the content source, in order of preference:

**A. Use a restricted markup format rendered as React elements (best).** If comments only need bold (and maybe italics or links), store Markdown or a tiny `**bold**` syntax and render it to React nodes. React escapes all text, so there is no HTML sink at all:

```tsx
function RichText({ text }: { text: string }) {
  // Splits on **...** and renders bold segments as <strong>; all text is escaped by React.
  const parts = text.split(/(\*\*[^*]+\*\*)/g);
  return <>{parts.map((p, i) =>
    p.startsWith("**") && p.endsWith("**") && p.length > 4
      ? <strong key={i}>{p.slice(2, -2)}</strong>
      : <Fragment key={i}>{p}</Fragment>)}</>;
}
```

For richer Markdown, use `react-markdown` with **raw HTML disabled** (its default) and no `rehype-raw`. It builds React elements rather than an HTML string.

**B. If stored comments already contain HTML**, sanitise with DOMPurify using a strict allowlist, inside a single audited component:

```tsx
import DOMPurify from "dompurify";

const POLICY = { ALLOWED_TAGS: ["b", "strong", "i", "em", "br", "p"], ALLOWED_ATTR: [] };

export function SafeCommentHtml({ html }: { html: string }) {
  const clean = useMemo(() => DOMPurify.sanitize(html, POLICY), [html]);
  // eslint-disable-next-line react/no-danger -- sanitised with strict allowlist above
  return <div className="comment-body" dangerouslySetInnerHTML={{ __html: clean }} />;
}
```

Keep `ALLOWED_ATTR` empty, which blocks `style`, `on*` and `href="javascript:"`. Keep DOMPurify up to date, since sanitiser bypasses do get patched. For a one-off cleanup, also sanitise on the server when storing (or migrate existing HTML to Markdown) so other consumers such as email and mobile are safe too.

**Defence in depth:** deploy a Content Security Policy without `'unsafe-inline'` for scripts (for example `script-src 'self'`, `object-src 'none'`, `base-uri 'none'`), and consider Trusted Types (`require-trusted-types-for 'script'`) in supporting browsers so any unsanitised `innerHTML` sink fails closed. Keep auth tokens in `HttpOnly` cookies rather than `localStorage`.

## Verification

1. **Type gate**: `tsc --noEmit` passes with `strict`. Grep or lint shows zero `as Comment`, zero `!` on author and zero `dangerouslySetInnerHTML` outside `SafeCommentHtml`.
2. **Parser unit tests** (Vitest): a valid list; `author: null` and author missing (both accepted); `body` as a number, a missing `id`, a non-array error object and an oversized list (each rejected with a thrown error or a dropped item, per your policy).
3. **Component tests** (Testing Library):
   ```tsx
   it("renders deleted users without crashing", () => {
     render(<CommentItem comment={{ ...base, author: null }} />);
     expect(screen.getByText("[deleted user]")).toBeInTheDocument();
   });
   it("does not execute injected markup", () => {
     render(<CommentItem comment={{ ...base, body: '<img src=x onerror="window.__xss=1">**hi**' }} />);
     expect(document.querySelector("img")).toBeNull();
     expect(screen.getByText("hi").tagName).toBe("STRONG");
     expect((window as { __xss?: number }).__xss).toBeUndefined();
   });
   ```
   Run an XSS payload corpus (OWASP cheat-sheet vectors: `<svg onload>`, `javascript:` links, `<iframe srcdoc>`, mixed-case tags) through `RichText` or `SafeCommentHtml` and assert that no elements or attributes outside the allowlist are present.
4. **End-to-end test** (Playwright): seed a malicious comment and a deleted-author comment, load the dashboard, assert that no dialog or console error appears, that bold text renders, and that the CSP header is present.
5. Confirm the old code fails these tests (the XSS test sets `__xss` and the deleted-user test throws) before merging.

## Trade-offs and uncertainty

- Switching from HTML to a restricted markup format (option A) is the safest choice, but it needs a data migration for existing comments and agreement from whoever writes comments (an editor toolbar may emit HTML). Option B keeps the storage format but depends permanently on the sanitiser's correctness.
- Zod adds bundle size (roughly tens of KB). Valibot or a hand-written guard is smaller but needs adversarial tests. For a dashboard, parse time on 500 items is negligible.
- Turning on `strict` across a large codebase can surface hundreds of errors. Stage it per directory and track progress, and don't block this security fix on the full migration.
- I assumed the API uses `null` or a missing `author` for deleted users. Confirm this against the backend contract, and check whether any other fields are nullable.
