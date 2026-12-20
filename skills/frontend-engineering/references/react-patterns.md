# React patterns

Implementation-level patterns for React applications. Examples use function components and hooks. Behaviour of server components, `use`, actions and compiler-based memoisation depends on the React and framework version. Freshness: verify against current React and framework documentation; last reviewed 2026-12.

## 1. Composition over boolean props

Incorrect - every new layout need adds a flag, and flags interact:
```tsx
<Composer isThread isEditing={false} showAttachments hideEmoji compact />
```

Correct - explicit variants composed from shared parts:
```tsx
function ThreadComposer() {
  return (
    <Composer.Root>
      <Composer.Input />
      <Composer.Footer>
        <Composer.Attachments />
        <Composer.Submit />
      </Composer.Footer>
    </Composer.Root>
  );
}
```

Compound component skeleton with a context that hides the state implementation:
```tsx
import { createContext, useContext, useMemo, useState, type ReactNode } from "react";

type ComposerContextValue = {
  state: { text: string; submitting: boolean };
  actions: { setText(t: string): void; submit(): Promise<void> };
};
const ComposerContext = createContext<ComposerContextValue | null>(null);

function useComposer() {
  const ctx = useContext(ComposerContext);
  if (!ctx) throw new Error("Composer parts must be inside <Composer.Root>");
  return ctx;
}

function Root({ children, onSubmit }: { children: ReactNode; onSubmit(text: string): Promise<void> }) {
  const [text, setText] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const value = useMemo<ComposerContextValue>(() => ({
    state: { text, submitting },
    actions: {
      setText,
      async submit() {
        setSubmitting(true);
        try { await onSubmit(text); setText(""); } finally { setSubmitting(false); }
      },
    },
  }), [text, submitting, onSubmit]);
  return <ComposerContext.Provider value={value}>{children}</ComposerContext.Provider>;
}
```
Because consumers only see `state` and `actions`, the provider can later switch to a store or server action without changing the parts.

## 2. Controlled and uncontrolled inputs

```tsx
import { useState } from "react";

type ToggleProps =
  | { pressed: boolean; onPressedChange(p: boolean): void; defaultPressed?: never }
  | { defaultPressed?: boolean; pressed?: never; onPressedChange?(p: boolean): void };

function Toggle(props: ToggleProps & { label: string }) {
  const isControlled = props.pressed !== undefined;
  const [inner, setInner] = useState(props.defaultPressed ?? false);
  const pressed = isControlled ? props.pressed : inner;
  return (
    <button
      type="button"
      aria-pressed={pressed}
      onClick={() => {
        if (!isControlled) setInner(!pressed);
        props.onPressedChange?.(!pressed);
      }}
    >
      {props.label}
    </button>
  );
}
```
The union type makes passing both `pressed` and `defaultPressed` a compile error.

## 3. Derive, do not synchronise

Incorrect - extra render and a window where state is inconsistent:
```tsx
const [fullName, setFullName] = useState("");
useEffect(() => { setFullName(`${first} ${last}`); }, [first, last]);
```
Correct:
```tsx
const fullName = `${first} ${last}`;
```
If derivation is expensive and profiling proves it, wrap it in `useMemo` with the true inputs as dependencies.

Resetting state when an identity changes: pass a `key` instead of an effect.
```tsx
<ProfileEditor key={userId} userId={userId} />
```

## 4. Effects are for synchronising with external systems

Use effects for subscriptions, timers, imperative widgets and network sync. Put user-triggered logic in event handlers.

```tsx
useEffect(() => {
  const controller = new AbortController();
  fetch(`/api/items?q=${encodeURIComponent(q)}`, { signal: controller.signal })
    .then((r) => { if (!r.ok) throw new Error(`HTTP ${r.status}`); return r.json(); })
    .then(setItems)
    .catch((e) => { if (e.name !== "AbortError") setError(e); });
  return () => controller.abort(); // prevents out-of-order responses overwriting newer ones
}, [q]);
```
Prefer a server-state cache library or the framework's loader over hand-written fetch effects for anything beyond trivial cases; they provide deduplication, caching, retries and race handling.

## 5. Data fetching without waterfalls

Incorrect - the child cannot start until the parent's data arrives:
```tsx
function Page({ id }: { id: string }) {
  const user = useUser(id);          // request 1
  if (!user) return <Spinner />;
  return <Orders userId={user.id} />; // request 2 starts only now
}
```
Correct options:
- Fetch both at the route level (loader or server component) with `Promise.all` when inputs are known up front.
- Prefetch the child's query when the parent starts, keyed by the same cache key.
- In server components, start promises early and await them where used, wrapping slow regions in `<Suspense fallback={...}>` so fast content streams first.

```tsx
// Server component; in recent framework versions route params arrive as a promise
import { Suspense } from "react";

export default async function Page({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const userP = getUser(id);
  const ordersP = getOrders(id);
  const user = await userP;
  return (
    <>
      <Header user={user} />
      <Suspense fallback={<OrdersSkeleton />}>
        <Orders promise={ordersP} />
      </Suspense>
    </>
  );
}
```

## 6. Server and client component boundaries

- Keep components server-rendered by default; mark only interactive leaves as client components.
- Pass the minimum serialisable data across the boundary; large props are serialised into the HTML payload.
- Never import server-only modules (database clients, secrets) into client components; use a server-only guard where the framework provides one.
- Authenticate and authorise inside every server action or mutation endpoint, exactly as for a public API route.
- Do not keep per-request mutable state at module level on the server; concurrent requests share module scope.

## 7. Re-render control

Diagnose first with the React DevTools profiler ("highlight updates" and the flame chart). Then:

| Cause | Fix |
|---|---|
| Parent state changes re-render a large static subtree | Move state down into the component that needs it, or pass the subtree as `children` |
| Context value object recreated each render | Memoise the value, or split state and actions into separate contexts |
| Many components subscribe to a large store | Subscribe to narrow selectors or derived booleans |
| Inline object/array props break memoised child | Hoist constants; memoise only where the child is memoised |
| Component defined inside another component | Move it to module scope; inner definitions remount every render |
| Input lags during expensive filtering | `useDeferredValue` for the expensive consumer, or `startTransition` for the update |
| Long list | Virtualise; render only visible rows |

```tsx
const [query, setQuery] = useState("");
const deferredQuery = useDeferredValue(query);
const results = useMemo(() => filterLarge(items, deferredQuery), [items, deferredQuery]);
return (
  <>
    <input value={query} onChange={(e) => setQuery(e.target.value)} aria-label="Search" />
    <ResultList items={results} />
  </>
);
```

Functional updates avoid stale closures and keep callbacks stable:
```tsx
const increment = useCallback(() => setCount((c) => c + 1), []);
```

Lazy state initialisation runs the expensive initialiser once:
```tsx
const [index] = useState(() => buildSearchIndex(items));
```

## 8. Conditional rendering pitfalls

`{count && <Badge />}` renders `0` when `count` is zero. Use `{count > 0 ? <Badge /> : null}`.

## 9. Error boundaries

Error boundaries catch errors during rendering, lifecycle and constructors of their subtree; they do not catch errors in event handlers, async callbacks or server code. Handle those explicitly.

```tsx
import { Component, type ReactNode } from "react";

class RegionBoundary extends Component<{ fallback: ReactNode; children: ReactNode }, { failed: boolean }> {
  state = { failed: false };
  static getDerivedStateFromError() { return { failed: true }; }
  componentDidCatch(error: unknown) { reportError(error); } // strip personal data before reporting
  render() { return this.state.failed ? this.props.fallback : this.props.children; }
}
```
Place boundaries around independently failing regions (a widget, a panel), not only at the root.

## 10. Safe rendering

- JSX text children are escaped. `dangerouslySetInnerHTML` is not; only pass sanitised HTML.
- Validate URL schemes for `href` and `src` built from data. React 19 replaces `javascript:` URLs in these attributes with a script that throws, but other schemes (for example `data:`) pass through unchanged, so application-level allowlisting is still required.
- Do not build inline `style` or CSS strings from untrusted input without validation.

## 11. Forms

```tsx
<form onSubmit={handleSubmit} noValidate>
  <label htmlFor="email">Email</label>
  <input id="email" name="email" type="email" autoComplete="email" required
         aria-invalid={errors.email ? true : undefined}
         aria-describedby={errors.email ? "email-error" : undefined} />
  {errors.email && <p id="email-error">{errors.email}</p>}
  <button type="submit" disabled={submitting}>Save</button>
</form>
```
On failed submit, move focus to the first invalid field or an error summary. Re-validate on the server and map server errors back to fields.

## 12. Hydration-safe output

Values that differ between server and client (current time, random IDs, `window` size, locale-dependent formatting) cause mismatches. Use `useId` for IDs, render time-dependent values after mount, or pass the server value down as a prop.

## 13. Review checklist

- [ ] No component defined inside another component.
- [ ] No effect that only derives state or reacts to a user event.
- [ ] Fetch effects abort or ignore stale responses.
- [ ] Independent requests start in parallel; slow regions wrapped in Suspense where streaming is used.
- [ ] Context values are stable; large contexts split.
- [ ] `dangerouslySetInnerHTML` usage sanitised and justified.
- [ ] Server actions authenticate and authorise.
- [ ] Lists have stable keys derived from data, not array index when items reorder.
