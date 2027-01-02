# Browser implementation patterns and failure catalogue

Framework-neutral code patterns and a symptom-to-fix catalogue supporting the frontend engineering skill. Freshness: check current browser, Content Security Policy and test-runner documentation; last reviewed 2026-12.

## 1. Implementation patterns

### URL as state for shareable filters
```ts
const params = new URLSearchParams(window.location.search);
const status = params.get("status") ?? "open";

function setStatus(next: string) {
  const p = new URLSearchParams(window.location.search);
  p.set("status", next);
  history.replaceState(null, "", `?${p.toString()}`);
}
```
Use the router's own search-param API where one exists so navigation and rendering stay in sync.

### Reserving space to prevent layout shift
```html
<img src="/hero-1200.avif" srcset="/hero-600.avif 600w, /hero-1200.avif 1200w"
     sizes="(max-width: 600px) 100vw, 1200px" width="1200" height="600"
     alt="Team reviewing a dashboard" fetchpriority="high">
<img src="/gallery-1.avif" width="400" height="300" alt="" loading="lazy" decoding="async">
```
Never lazy-load the LCP image; do lazy-load below-the-fold media. Explicit `width`/`height` (or CSS `aspect-ratio`) lets the browser reserve space before the image arrives.

### Safe rendering of untrusted values
```ts
element.textContent = comment.body; // inserted as text, never parsed as HTML

const url = new URL(userUrl, location.origin);
if (url.protocol === "https:" || url.protocol === "http:") {
  link.href = url.href;
}
```
Avoid `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write` and framework raw-HTML escape hatches with untrusted data unless it has passed through a maintained HTML sanitiser configured for the allowed tags.

### Strict Content Security Policy (response header)
```text
Content-Security-Policy: script-src 'nonce-{RANDOM}' 'strict-dynamic'; object-src 'none'; base-uri 'none'; frame-ancestors 'self'
```
Generate a fresh unpredictable nonce per response and add it to every legitimate script tag. Roll out with `Content-Security-Policy-Report-Only` first, review violations, then enforce. Inline event-handler attributes are blocked by such a policy, so move handlers into script.

### End-to-end test with role-based locators
```ts
import { test, expect } from "@playwright/test";

test("user can filter orders by status", async ({ page }) => {
  await page.goto("/orders");
  await page.getByRole("combobox", { name: "Status" }).selectOption("shipped");
  await expect(page).toHaveURL(/status=shipped/);
  await expect(page.getByRole("row")).toHaveCount(4); // header + 3 seeded rows
});
```
Web-first assertions retry until timeout, so no manual sleeps are needed. Seed deterministic data per test.

### Per-response nonce for the policy (Node.js server)
```ts
import { randomBytes } from "node:crypto";
import type { IncomingMessage, ServerResponse } from "node:http";

export function withCsp(_req: IncomingMessage, res: ServerResponse): string {
  const nonce = randomBytes(16).toString("base64"); // 128 bits, new for every response
  res.setHeader(
    "Content-Security-Policy",
    `script-src 'nonce-${nonce}' 'strict-dynamic'; object-src 'none'; base-uri 'none'; frame-ancestors 'self'`,
  );
  return nonce; // the template renders <script nonce="..."> with this value
}
```
Never cache HTML that embeds a nonce in a shared cache, or every visitor receives the same nonce. Static sites that cannot generate per-response values can use hash-based policies (`'sha256-...'`) for their inline scripts instead.

### Component test through roles and labels
```tsx
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { useState } from "react";

function Counter() {
  const [n, setN] = useState(0);
  return <button type="button" onClick={() => setN(n + 1)}>Clicked {n} times</button>;
}

test("increments when activated from the keyboard", async () => {
  const user = userEvent.setup();
  render(<Counter />);
  const button = screen.getByRole("button", { name: /clicked 0 times/i });
  button.focus();
  await user.keyboard("{Enter}");
  expect(screen.getByRole("button", { name: /clicked 1 times/i })).toBeTruthy();
});
```
Querying by role and accessible name tests what users perceive and fails when a control loses its name, which a CSS-selector query would not notice. Run component tests in a DOM environment (for example jsdom) and keep real-browser checks for layout, focus visibility and scrolling.

### Visual regression snapshot
```ts
import { test, expect } from "@playwright/test";

test("button variants render unchanged", async ({ page }) => {
  await page.goto("/design-system/buttons");
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect(page.getByTestId("button-gallery")).toHaveScreenshot("buttons.png", {
    animations: "disabled",
    maxDiffPixelRatio: 0.01,
  });
});
```
Generate baselines on the same operating system, browser build and fonts used in CI; review every baseline update as a code change. Mask or freeze dynamic content (dates, avatars) so diffs reflect real regressions.

## 2. Failure catalogue

| Symptom | Likely cause | Fix |
|---|---|---|
| Content appears seconds after HTML | Main content fetched client-side after JS executes | Server-render or prefetch at route level; stream slow regions |
| Slow page despite fast APIs | Waterfall of nested fetches | Hoist and parallelise; preload route data |
| Typing lags | Expensive synchronous re-render on each keystroke | Narrow state scope, defer non-urgent updates, virtualise long lists |
| Layout jumps while loading | Unsized images, injected banners, late fonts | Set dimensions or aspect ratio, reserve slots, tune font loading |
| Component has 15 boolean props | Configuration instead of composition | Explicit variants or compound components |
| Stale data after mutation | No cache invalidation strategy | Invalidate or update cache keys on mutation success |
| Hydration warnings, flicker | Server/client output differs (dates, random IDs, browser-only APIs) | Make output deterministic; defer browser-only values until after mount |
| Two copies of state disagree | Same fact stored in two places | Single source of truth; derive the rest |
| Flaky E2E tests | Fixed sleeps, CSS-structure selectors, shared data | Web-first assertions, role locators, isolated seeded data |
| Bundle doubled after a small import | Barrel file or whole-library import defeats tree shaking | Import from specific module paths; analyse the bundle |

## Parallel independent requests

```ts
// Sequential awaits create a waterfall: total time = a + b + c.
// Starting independent work together costs roughly max(a, b, c).
const [user, orders, prefs] = await Promise.all([
  getUser(id),
  getOrders(id),
  getPreferences(id),
]);
```
Use `Promise.allSettled` when one failure must not discard the others, and render partial results with per-region error states.
