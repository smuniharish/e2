# Performance diagnosis

A repeatable procedure for diagnosing slow web pages. Freshness: verify metric definitions and thresholds against current browser and Core Web Vitals documentation; last reviewed 2026-12.

## 1. Metrics and thresholds

| Metric | Measures | Good | Poor | Assessed at |
|---|---|---|---|---|
| LCP | Time until the largest above-the-fold image or text block renders | at or under 2.5 s | over 4.0 s | p75 of page loads |
| INP | Latency from user input to the next frame, across the visit (near-worst interaction) | at or under 200 ms | over 500 ms | p75 |
| CLS | Sum of unexpected layout shift scores in the largest session window | at or under 0.1 | over 0.25 | p75 |
| TTFB | Time to first byte of the document (diagnostic) | context dependent | - | - |
| TBT | Total blocking time in lab (proxy for responsiveness) | lower is better | - | lab only |

Field data (real users) decides whether there is a problem; lab data (controlled runs) helps find the cause. When they disagree, trust the field and reproduce the conditions (device class, network, logged-in state, geography).

## 2. Triage procedure

1. Identify the failing metric and affected routes, device classes and percentiles from field data.
2. Reproduce in a lab run with CPU and network throttling matching the affected users.
3. Record a performance trace (browser DevTools Performance panel) of the load or interaction.
4. Attribute time to phases (below), fix the dominant phase first, and re-measure with the same settings.
5. Add a regression guard: a performance budget in CI, a bundle-size check or a lab test on the route.

## 3. LCP breakdown

LCP = TTFB + resource load delay + resource load duration + element render delay.

| Dominant phase | Typical causes | Fixes |
|---|---|---|
| TTFB | Slow server render, uncached data, redirect chains, distant origin | Cache at CDN, static or incremental generation, stream HTML, reduce redirects, fix slow queries |
| Load delay | LCP image discovered late (CSS background, injected by JS, lazy-loaded) | Put the image in HTML as `<img>`, `fetchpriority="high"`, preload if discovered late, never `loading="lazy"` on it |
| Load duration | Oversized image, wrong format, no compression | Responsive `srcset`/`sizes`, modern formats (AVIF/WebP), correct dimensions, CDN image resizing |
| Render delay | Render-blocking CSS/JS, client-side rendering of main content, web font blocking text | Inline critical CSS, `defer` scripts, server-render main content, `font-display: swap` or optional with preloaded font |

Finding the LCP element in the console:
```js
new PerformanceObserver((list) => {
  const entries = list.getEntries();
  const last = entries[entries.length - 1];
  console.log("LCP", Math.round(last.startTime), last.element);
}).observe({ type: "largest-contentful-paint", buffered: true });
```

## 4. INP breakdown

INP = input delay + processing time + presentation delay.

| Dominant phase | Typical causes | Fixes |
|---|---|---|
| Input delay | Main thread busy with long tasks (hydration, third-party scripts, timers) | Split long tasks, defer non-critical scripts, reduce hydration cost (less client JS, server components, islands) |
| Processing | Heavy event handler, synchronous state update re-rendering a large tree | Do minimal work before the next paint, defer the rest; narrow re-renders; use transitions for non-urgent updates; move computation to a Web Worker |
| Presentation | Huge DOM, expensive style recalculation or layout, forced synchronous layout | Reduce DOM size, virtualise lists, use `content-visibility: auto` for offscreen sections, batch DOM reads before writes |

Yielding to the main thread inside a long loop:
```ts
async function processInChunks<T>(items: T[], work: (item: T) => void, chunk = 200) {
  for (let i = 0; i < items.length; i += chunk) {
    items.slice(i, i + chunk).forEach(work);
    await new Promise((r) => setTimeout(r, 0)); // let input and rendering run
  }
}
```
Where `scheduler.yield()` is supported it yields with better priority; feature-detect it and fall back to `setTimeout`.

Avoiding layout thrashing:
```ts
const els = Array.from(document.querySelectorAll<HTMLElement>(".card"));

// Incorrect: read-write-read-write forces layout on every iteration
for (const el of els) el.style.width = `${el.offsetWidth + 10}px`;

// Correct: read all, then write all
const measured = els.map((el) => [el, el.offsetWidth] as const);
for (const [el, width] of measured) el.style.width = `${width + 10}px`;
```

Observing long animation frames or long tasks in the field (where supported) attributes slow interactions to scripts; collect them through the real-user monitoring library rather than ad hoc logging.

## 5. CLS causes and fixes

| Cause | Fix |
|---|---|
| Images, video, iframes without dimensions | `width`/`height` attributes or CSS `aspect-ratio` |
| Ads, embeds, banners injected above content | Reserve a fixed-size slot; insert below the viewport or as overlay |
| Web fonts swapping with different metrics | Preload key fonts, use size-adjusted fallback fonts, `font-display: optional` where acceptable |
| Animating `top`/`left`/`height` | Animate `transform` and `opacity` instead |
| Content loaded after a client fetch pushes layout | Skeletons with the same dimensions as final content |

Shifts within 500 ms after a discrete user input (click, tap or key press) are excluded from CLS. Scrolling and pointer movement do not count as such input, so content that loads and moves the layout while the user scrolls, or after a timer, still counts.

## 6. Bundle analysis

1. Build for production and run the bundler's analyser (for example a treemap plugin) to see per-route chunk composition.
2. Look for: duplicate library versions, whole-library imports (date, icon and utility libraries), polyfills for browsers you do not support, large JSON or locale data bundled eagerly, server-only code leaking to the client.
3. Fix by importing specific modules instead of barrel files, dynamic `import()` for heavy optional features (editors, charts, maps), route-level code splitting, and removing unused dependencies.
4. Enforce a compressed-size budget per entry point in CI.

```ts
// Load a heavy editor only when the user opens it
const openEditor = async () => {
  const { mountEditor } = await import("./editor");
  mountEditor(container);
};
```
Preloading the chunk on hover or focus hides most of the latency.

## 7. Third-party scripts

- Inventory every third-party script with owner and purpose; remove unused ones.
- Load with `async` or `defer`, or after the load event; never synchronously in `<head>`.
- Use `preconnect` for critical third-party origins only (each costs a connection).
- Measure their main-thread time in a trace; they are frequent INP offenders.

## 8. Rendering-cost checklist

- [ ] LCP element is in the initial HTML, not lazy, appropriately sized and prioritised.
- [ ] No render-blocking script in `<head>`; CSS critical path minimal.
- [ ] Main content server-rendered or statically generated where appropriate.
- [ ] No long task over 50 ms during common interactions in a throttled trace.
- [ ] All media and embeds reserve space.
- [ ] Animations use `transform`/`opacity`; `prefers-reduced-motion` respected.
- [ ] Long lists virtualised or chunked.
- [ ] Per-route JavaScript within budget; analyser report attached.
- [ ] Before/after measurements recorded with identical throttling settings and multiple runs (report median).

## 9. Worked example

Symptom: product page p75 LCP 4.3 s on mobile, desktop fine.
Trace: TTFB 0.6 s, load delay 1.9 s, load duration 1.2 s, render delay 0.6 s. The hero image was a CSS background set by a client component after hydration.
Fix: render the hero as `<img>` in server HTML with `srcset`, `sizes`, `fetchpriority="high"` and explicit dimensions; convert to AVIF at three widths.
Result in lab (same throttling, median of 5 runs): load delay 0.1 s, duration 0.5 s, LCP 1.9 s. Confirm in field data over the next 28-day window before closing.

## 10. Anti-pattern catalogue

Each entry has a stable ID for review comments and tickets, the vital it mainly affects, how to detect it and the fix. Severity is not fixed per entry: assign it from the measured effect on the affected route at p75 (field data where available, otherwise a throttled lab run on the target device class).

| Severity | Rule |
|---|---|
| S1 | The anti-pattern pushes a vital into the poor band (LCP over 4.0 s, INP over 500 ms, CLS over 0.25). Block release of the change or fix first. |
| S2 | The anti-pattern pushes a vital out of the good band (LCP over 2.5 s, INP over 200 ms, CLS over 0.1). Fix before release unless the owner accepts it. |
| S3 | Measurable regression while the vital stays good, or budget (bundle size, TBT) exceeded. Fix in the normal backlog. |
| S4 | No measured effect yet; hygiene finding that is likely to regress a vital as the page grows. |

| ID | Anti-pattern | Vital | Detection | Fix |
|---|---|---|---|---|
| LCP-01 | LCP image lazy-loaded | LCP | LCP element has `loading="lazy"`; trace shows late request start | Remove lazy loading from above-the-fold images; add `fetchpriority="high"` |
| LCP-02 | LCP resource discovered late (CSS background, injected by script, client-rendered) | LCP | Large resource load delay in the LCP breakdown; image absent from initial HTML | Put the image in server HTML as `<img>`; preload only if it cannot be in HTML |
| LCP-03 | Oversized or unoptimised hero image | LCP | Long load duration; transferred bytes much larger than rendered size | Responsive `srcset` and `sizes`, modern formats, CDN resizing |
| LCP-04 | Main content rendered only on the client | LCP | Empty or skeleton HTML in view-source; LCP after hydration | Server-render or statically generate the main content |
| LCP-05 | Render-blocking scripts or large CSS in `<head>` | LCP | Render delay dominates; blocking resources listed in the trace | `defer` or `async` scripts, inline critical CSS, load the rest later |
| LCP-06 | Slow or uncached document response, redirect chains | LCP | TTFB dominates the breakdown; server timing | Cache at the edge, stream HTML, remove redirects, fix slow data access |
| INP-01 | Long task in an event handler | INP | Trace shows a long processing phase for the interaction; long animation frame entries attribute the script | Do only the visible update before the next paint, yield (`scheduler.yield()` where supported, else `setTimeout`), move work to a Web Worker |
| INP-02 | Main thread busy during interaction (hydration, third-party scripts, timers) | INP | Large input delay; long tasks overlapping the interaction | Reduce and defer client JavaScript, split hydration, delay non-critical third parties |
| INP-03 | State update re-renders a large tree | INP | Framework profiler shows broad re-renders; long processing | Narrow state scope, selectors, memoise on evidence, mark non-urgent updates as transitions |
| INP-04 | Layout thrashing (interleaved DOM reads and writes) | INP | Forced reflow warnings in the trace | Batch reads before writes; avoid layout reads in loops |
| INP-05 | Very large DOM or unvirtualised long lists | INP | High element count; long style and layout in presentation delay | Virtualise lists, paginate, `content-visibility: auto` for off-screen sections |
| CLS-01 | Media and embeds without reserved space | CLS | Layout shift entries point at images, iframes or ad slots | `width` and `height` attributes or `aspect-ratio`; fixed-size ad slots |
| CLS-02 | Content injected above existing content after load | CLS | Shift sources are banners, consent bars or late data inserted at the top | Reserve space, insert below the viewport, or use overlays |
| CLS-03 | Web font swap with different metrics | CLS | Shift coincides with font load | Preload key fonts, size-adjusted fallbacks, `font-display: optional` where acceptable |
| CLS-04 | Animating layout properties | CLS | Shifts during animations; layout in every frame | Animate `transform` and `opacity` only |
| ALL-01 | Whole-library imports and duplicate dependencies | LCP, INP | Bundle analyser shows large or duplicated modules on the route | Import specific modules, dedupe, split heavy features with dynamic `import()` |
| ALL-02 | Third-party script loaded synchronously or without an owner | LCP, INP | Script inventory; third-party main-thread time in the trace | Remove unused scripts, load with `async`/`defer` or after load, assign an owner and budget |

Detection should end with a number: record the vital, percentile, device class and the before value, and re-measure with the same settings after the fix.
