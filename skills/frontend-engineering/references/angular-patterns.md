# Angular patterns

Implementation detail for Angular applications: standalone components, signals, change detection with and without zone.js, dependency injection, RxJS interop, server rendering and hydration, testing and upgrades. Freshness: written against Angular 22 (npm `@angular/core` latest 22.3.4, `next` 22.4.0-next.2, `v21-lts` 21.2.28 when checked on 2027-01-02); last reviewed 2027-01. Angular ships a new major every 12 months from v22 onward, so re-check the version notes below before applying this file to another major.

Contents: 1. Decision guidance | 2. Components and templates | 3. Signals and state | 4. Change detection and zoneless | 5. Dependency injection | 6. RxJS interop | 7. SSR and hydration | 8. Testing | 9. Upgrade policy | 10. Failure modes and recovery | 11. Verification | 12. Version notes | 13. Limitations | 14. Review checklist

## 1. Decision guidance

| Question | Prefer | Avoid or justify |
|---|---|---|
| New component | Standalone component with `OnPush` (the default for new v22 apps) | New NgModules; `ChangeDetectionStrategy.Eager` (formerly `Default`) without a measured reason |
| Local UI state | `signal`, `computed`, `linkedSignal` | `BehaviorSubject` in a component just to hold a value |
| Async values over time (websocket, router events) | RxJS, converted at the edge with `toSignal` | Manual `subscribe` with no teardown |
| Server data for a view | `resource` / `httpResource` (stable in v22) or HttpClient with `toSignal` | `effect` that writes signals after a fetch |
| Forms in new code | Signal Forms (`@angular/forms/signals`, stable in v22) or Reactive Forms where the team already uses them | Mixing both models in one form |
| Change detection in a new app | Zoneless (default since v21) | Adding zone.js back to make a library "just work" without finding the trigger it misses |
| Rendering mode | CSR by default; SSR or prerender per route when first paint, SEO or link previews justify a server | Turning on SSR for an authenticated dashboard with no measured benefit |

Use the framework's own primitives before third-party state libraries. Add NgRx or another store only when several distant features share state with non-trivial update rules.

## 2. Components and templates

Standalone components import what their template uses; there is no shared module to forget.

```ts
// Correct: standalone, OnPush, signal inputs and outputs
@Component({
  selector: 'app-order-row',
  imports: [CurrencyPipe],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <span>{{ order().id }}</span>
    <span>{{ order().total | currency: order().currency }}</span>
    <button (click)="cancel.emit(order().id)" [disabled]="!cancellable()">Cancel</button>
  `,
})
export class OrderRow {
  order = input.required<Order>();
  cancel = output<string>();
  cancellable = computed(() => this.order().status === 'open');
}
```

Use built-in control flow (`@if`, `@for` with `track`, `@switch`, `@defer`) rather than `*ngIf`/`*ngFor`. `@for` requires a `track` expression; track a stable id, not `$index`, when items can be reordered or inserted. `@defer` splits a block into a lazily loaded chunk; give it `@placeholder` content that reserves the final size to avoid layout shift.

v22 adds template spread syntax, arrow functions in templates, multi-case `@switch` and an exhaustive `@default never;` check. Keep templates declarative: move logic beyond a short expression into a `computed`.

## 3. Signals and state

```ts
// Incorrect: effect used to derive state (extra change-detection pass, easy to loop)
total = signal(0);
constructor() {
  effect(() => this.total.set(this.items().reduce((s, i) => s + i.price, 0)));
}

// Correct: derive with computed
total = computed(() => this.items().reduce((s, i) => s + i.price, 0));
```

- `computed` for derivation, `linkedSignal` for state that resets when a source changes (for example a selected item that must reset when the list changes), `effect` only for side effects that leave Angular (logging, `localStorage`, imperative third-party widgets).
- Signals compare with `Object.is` by default. Mutating an object or array inside a signal does not notify readers; use `update(list => [...list, item])` or provide a custom `equal`.
- Read signals in the template or in `computed`; reading them inside a plain method called from a template works but hides dependencies from reviewers.
- `resource` and `httpResource` expose `value`, `status`, `error` and `isLoading` as signals and cancel stale requests when their params signal changes. Render all four states, not only the happy path.

## 4. Change detection and zoneless

Since v21 new applications are zoneless. Angular then runs change detection only when it is told something changed:

- a signal read by a template is set;
- `markForCheck()` is called, including through `AsyncPipe`;
- `ComponentRef.setInput` is called;
- a template or host event listener fires;
- a dirty view is attached.

Anything else (a `setTimeout` assigning a plain field, a third-party callback mutating component state, `FormControl.setValue` with nothing reading it) no longer updates the view.

```ts
// Incorrect under zoneless: plain field set from a non-Angular callback
map.on('move', () => { this.center = map.getCenter(); });

// Correct: write to a signal the template reads
center = signal<LatLng | null>(null);
map.on('move', () => this.center.set(map.getCenter()));
```

Migration from zone.js:

1. Confirm the app does not call `provideZoneChangeDetection` (which re-enables zones). On v20 use `provideZonelessChangeDetection()`.
2. Make every component `OnPush`-compatible first; that surfaces the same missing notifications.
3. Replace `NgZone.onStable`, `onMicrotaskEmpty`, `onUnstable` and `isStable` usage: in zoneless mode those observables never emit and `isStable` is always true. Use `afterNextRender` / `afterEveryRender` for post-render DOM work, or `MutationObserver` to wait for DOM changes.
4. Remove `zone.js` from the build and test `polyfills`, then uninstall it.
5. `NgZone.run` and `runOutsideAngular` remain harmless and can stay in libraries that support both modes.

## 5. Dependency injection

- v22 introduces `@Service()` as the preferred decorator for application-wide services, replacing most `@Injectable({ providedIn: 'root' })` uses. Existing `@Injectable` code continues to work; migrate opportunistically.
- Use `inject()` in field initialisers rather than constructor parameters; it works in functions such as guards, resolvers and interceptors.
- Provide feature-scoped services in route `providers` so they are created with the route and destroyed with it.
- `injectAsync(() => import('./heavy.service'), { prefetch: onIdle })` (v22) lazy-loads a service's code. Use it for heavy, rarely used services; measure the bundle difference rather than assuming it.
- Use `InjectionToken` with a factory for configuration; do not read `window` or `process.env` directly in services that may run on the server.

## 6. RxJS interop

```ts
// Incorrect: manual subscription, leaks when the component is destroyed
ngOnInit() { this.route.paramMap.subscribe(p => this.id = p.get('id')); }

// Correct: toSignal in an injection context; unsubscribes on destroy
id = toSignal(inject(ActivatedRoute).paramMap.pipe(map(p => p.get('id'))), { initialValue: null });
```

- `toSignal` subscribes immediately and must run in an injection context (field initialiser or constructor) or receive an explicit `injector`. Create it once per observable; calling it repeatedly (for example in a getter) creates a new subscription each time.
- Without `initialValue` the signal type includes `undefined`. Use `requireSync: true` only for sources that emit synchronously, such as a `BehaviorSubject`.
- If the observable errors, reading the signal throws that error. Catch errors in the pipe (`catchError`) and map them to a state value when the template must keep rendering.
- `toObservable` uses an effect, so it emits only the settled value: setting a signal to 1, 2, then 3 in one task emits 3.
- `rxResource` accepts a `stream` function for observable-based loaders.
- `takeUntilDestroyed()` remains the tool for subscriptions that must stay as subscriptions.

## 7. SSR and hydration

Angular apps are client-rendered unless created with `ng new --ssr` or extended with `ng add @angular/ssr`. Choose rendering per route:

```ts
// app.routes.server.ts
export const serverRoutes: ServerRoute[] = [
  { path: '', renderMode: RenderMode.Prerender },
  { path: 'products/:id', renderMode: RenderMode.Prerender,
    async getPrerenderParams() { return (await topProductIds()).map(id => ({ id })); } },
  { path: 'account/**', renderMode: RenderMode.Client },
  { path: '**', renderMode: RenderMode.Server },
];
```

- Enable hydration with `provideClientHydration()` on both client and server configs. Event replay is enabled with incremental hydration; if you opt out via `withNoIncrementalHydration()`, add `withEventReplay()` so clicks before hydration are not lost.
- Server and client DOM must match exactly. Direct DOM manipulation, browser-only APIs during render and invalid HTML nesting cause mismatches. Move browser-only work to `afterNextRender`; use `ngSkipHydration` only as a temporary escape hatch on a component you cannot fix.
- Without zone.js, server rendering waits on `PendingTasks`. Wrap work that must finish before serialisation in `PendingTasks.run(...)`, or use `pendingUntilEvent()` for observables.
- HttpClient transfer cache reuses server responses during hydration and stops once the app is stable. Do not cache authenticated responses in a way that leaks across users.
- Host validation: the server engine validates the `Host` and `X-Forwarded-*` headers against an allow-list to prevent SSRF. Configure `security.allowedHosts` in `angular.json`, `AngularNodeAppEngine({ allowedHosts })` or `NG_ALLOWED_HOSTS`; unknown hosts get HTTP 400. Avoid `*` (advisory GHSA-x288-3778-4hhx). Proxy headers are ignored unless listed in `trustProxyHeaders`.

## 8. Testing

New CLI projects use Vitest with jsdom (happy-dom is also supported) through the `@angular/build:unit-test` builder; `browsers` runs tests in a real browser through a provider. Karma remains supported and the docs include a migration path.

```ts
it('disables cancel for shipped orders', async () => {
  const fixture = TestBed.createComponent(OrderRow);
  fixture.componentRef.setInput('order', { id: 'o1', status: 'shipped', total: 10, currency: 'EUR' });
  await fixture.whenStable();
  expect(fixture.nativeElement.querySelector('button').disabled).toBe(true);
});
```

- Use `componentRef.setInput` and `await fixture.whenStable()`; avoid `fixture.detectChanges()` loops that hide missing notifications which would fail in a zoneless app.
- Test zoneless behaviour with zoneless test configuration, so tests do not pass only because zone.js was still loaded in test polyfills.
- Test services through their public API with `TestBed.inject`; use `provideHttpClientTesting()` and `HttpTestingController` to assert requests.
- Keep end-to-end tests for routing, hydration and SSR output; unit tests do not exercise the server engine.

## 9. Upgrade policy

- Each major is supported for 24 months: 12 months active, then 12 months LTS. At review time v22 (released 2026-06-03) is active and v21 is in LTS until 2027-06; v20 and older are unsupported.
- Upgrade one major at a time with `ng update`, which applies schematics; read the update guide output and commit each step separately.
- Deprecated APIs remain for at least one major before removal, and removals happen only in majors. Treat deprecation warnings as backlog with an owner, not noise.
- The compiler ABI (the generated-code-to-runtime contract) is stable only across patch versions of the same minor. This matters when independently built bundles share one runtime, as in micro-frontends: keep every participant on the same `major.minor` and upgrade them together.
- v22 deprecates the Webpack-based toolchain (`@angular-devkit/build-angular` builders, `@ngtools/webpack`). Projects still on those builders should plan the move to the application builder before a future major removes them.
- Schedule the yearly major (v23 expected around June 2027; v22 minors continue roughly every two months until then) in the roadmap rather than discovering it when LTS of the previous line ends.

## 10. Failure modes and recovery

| Symptom | Likely cause | Recovery |
|---|---|---|
| View stops updating after removing zone.js | State set from a non-Angular callback or plain field | Move state to signals or call `markForCheck`; find the trigger with Angular DevTools |
| `NgZone.onStable` code never runs | Zoneless mode, observable never emits | Replace with `afterNextRender` / `afterEveryRender` |
| Error "toSignal() can only be used within an injection context" | Called in `ngOnInit` or a callback | Move to a field initialiser or pass `{ injector }` |
| Template throws after an HTTP failure | Observable error rethrown on signal read | `catchError` into a state value; render error state |
| Hydration mismatch warnings, flicker on load | DOM manipulation or browser-only values during render | Defer to `afterNextRender`; fix nesting; `ngSkipHydration` as temporary fallback |
| SSR responses return HTTP 400 in production | Host not in `allowedHosts` | Add the real host names; do not use `*` |
| SSR returns before data loads | Zoneless server without pending tasks | Wrap work in `PendingTasks.run` |
| `ng update` fails on a library | Library peer range pinned to the old major | Upgrade or replace the library; do not force-install conflicting peers |

## 11. Verification

- `ng build` with production configuration completes without warnings you have not triaged; check `@defer` chunks in the build output.
- Unit tests pass with the same change-detection mode as production (zoneless test setup when zone.js is removed).
- Angular DevTools: inspect the change-detection profiler and, for SSR apps, the hydration overlay for skipped or mismatched components.
- For SSR, request a route with an unexpected `Host` header and confirm a 400; fetch a prerendered route and confirm HTML contains content, not an empty root.
- Record Core Web Vitals before and after rendering-mode changes; see [Performance diagnosis](performance-diagnosis.md).

## 12. Version notes

- Release cadence, support windows, deprecation policy and compiler ABI stability: https://angular.dev/reference/releases (checked 2027-01-02; v22 active to 2027-06 and LTS to 2028-06, v21 LTS to 2027-06).
- v22 features (Signal Forms, `resource`/`httpResource`, Angular Aria stable; `@Service()`, `injectAsync`, OnPush default, `Eager` rename, template syntax additions; `@boundary` error boundaries announced as a later developer preview; router platform navigation experimental; Webpack builders deprecated): https://blog.angular.dev/announcing-angular-v22-c52bb83a4664 (2026-06-03).
- Zoneless behaviour and migration: https://angular.dev/guide/zoneless.
- RxJS interop: https://angular.dev/ecosystem/rxjs-interop.
- SSR, route render modes and transfer cache: https://angular.dev/guide/ssr; hydration: https://angular.dev/guide/hydration.
- SSR host validation: https://angular.dev/best-practices/security.
- Testing with Vitest: https://angular.dev/guide/testing.
- Package versions: npm registry dist-tags for `@angular/core`, checked 2027-01-02.

## 13. Limitations

- Covers v21 and v22 behaviour. Examples assume v22 APIs (`@Service()`, `injectAsync`, stable Signal Forms); on v21 use `@Injectable({ providedIn: 'root' })` and check stability labels in that version's docs.
- Experimental and preview features (template error boundaries, experimental router providers) are mentioned for awareness only; do not ship them without accepting API churn.
- NgRx, Angular Material and third-party component libraries have their own release lines and are not covered.
- Some SSR options documented on the main branch (for example response size limits) may not exist in the installed minor; check the docs for the installed version.

## 14. Review checklist

- [ ] Components are standalone and `OnPush`; any `Eager` strategy is justified.
- [ ] Derived state uses `computed`; `effect` only performs external side effects.
- [ ] No manual subscriptions without `takeUntilDestroyed` or `toSignal`; `toSignal` is created once in an injection context.
- [ ] Zoneless readiness: no reliance on `NgZone.onStable`/`isStable`; zone.js removed from polyfills if the app is zoneless.
- [ ] `@for` blocks track stable ids; `@defer` placeholders reserve space.
- [ ] SSR routes have explicit render modes; `allowedHosts` is set without `*`; hydration warnings are fixed, not suppressed.
- [ ] Tests run in the same change-detection mode as production.
- [ ] The app is on a supported major, builds with the application builder rather than deprecated Webpack builders, and the next upgrade is scheduled.
