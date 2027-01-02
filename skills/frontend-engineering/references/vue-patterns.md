# Vue patterns

Implementation detail for Vue 3 applications: Composition API, reactivity pitfalls, Pinia, server rendering and the Nuxt boundary, testing and migration from Vue 2. Freshness: written against Vue 3.5 (npm `vue` latest 3.5.49; 3.6 still a release candidate when checked on 2027-01-02), Pinia 4.1 and Nuxt 4.7; last reviewed 2027-01. Vue has no fixed release cycle, so re-check the version notes before applying this file to a newer minor.

Contents: 1. Decision guidance | 2. Composition API patterns | 3. Reactivity pitfalls | 4. State with Pinia | 5. SSR, hydration and the Nuxt boundary | 6. Testing | 7. Migration from Vue 2 | 8. Failure modes and recovery | 9. Verification | 10. Version notes | 11. Limitations | 12. Review checklist

## 1. Decision guidance

| Question | Prefer | Avoid or justify |
|---|---|---|
| Component style in new code | `<script setup lang="ts">` with the Composition API | Options API in new files of a Composition API codebase (mixing styles raises review cost) |
| Reactive primitive | `ref()` (the docs recommend it as the primary API) | `reactive()` for values that may be replaced wholesale |
| Reusable logic | Composables (`useX()` functions returning refs) | Mixins (implicit names, collisions) |
| Shared app state | Pinia setup stores | A module-level `reactive()` singleton in an SSR app |
| Two-way binding on a custom component | `defineModel()` | Manual `modelValue` prop plus `update:modelValue` emit boilerplate |
| Server rendering | Nuxt when you need routing, data fetching and deployment presets; hand-rolled `vue/server-renderer` only for narrow embedding cases | Writing your own SSR framework for a typical site |
| Vue 2 codebase | Plan migration to Vue 3, or buy extended support while migrating | Staying on unsupported Vue 2 without a plan |

## 2. Composition API patterns

```vue
<script setup lang="ts">
import { computed, ref, watch } from 'vue'

const props = defineProps<{ orderId: string }>()
const emit = defineEmits<{ cancelled: [id: string] }>()
const note = defineModel<string>('note', { default: '' })

const { data: order, error, pending } = useOrder(() => props.orderId)
const cancellable = computed(() => order.value?.status === 'open')
</script>

<template>
  <p v-if="pending">Loading...</p>
  <p v-else-if="error" role="alert">Could not load the order.</p>
  <template v-else-if="order">
    <h2>{{ order.id }}</h2>
    <textarea v-model="note" />
    <button :disabled="!cancellable" @click="emit('cancelled', order.id)">Cancel</button>
  </template>
</template>
```

A composable owns its state, its watchers and its cleanup:

```ts
export function useOrder(id: MaybeRefOrGetter<string>) {
  const data = ref<Order | null>(null)
  const error = ref<unknown>(null)
  const pending = ref(false)

  watchEffect(async (onCleanup) => {
    const controller = new AbortController()
    onCleanup(() => controller.abort())
    pending.value = true
    error.value = null
    try {
      data.value = await fetchOrder(toValue(id), controller.signal)
    } catch (e) {
      if (!controller.signal.aborted) error.value = e
    } finally {
      if (!controller.signal.aborted) pending.value = false
    }
  })

  return { data, error, pending }
}
```

- Accept `MaybeRefOrGetter` and read with `toValue()` so callers can pass a value, a ref or a getter.
- Return refs, not a `reactive()` object, so callers can destructure safely.
- Abort or ignore stale requests; without it a slow earlier response can overwrite a newer one.
- Use `computed` for derived values. A `watch` that writes another ref is usually a `computed` in disguise.

## 3. Reactivity pitfalls

```ts
// Incorrect: replacing a reactive object disconnects existing references
let state = reactive({ items: [] as Item[] })
state = reactive({ items: await load() })   // template still shows the old object

// Correct: ref holds a replaceable value
const items = ref<Item[]>([])
items.value = await load()
```

```ts
// Incorrect: destructuring a reactive object loses reactivity
const { count } = reactive({ count: 0 })

// Correct
const state = reactive({ count: 0 })
const { count } = toRefs(state)
```

Further traps from the reactivity guide:

- `reactive()` works only with objects; primitives need `ref()`.
- Refs are unwrapped when accessed as properties of a reactive object, but not when they are elements of a reactive array or values of a `Map`/`Set`; use `.value` there.
- Templates unwrap only top-level refs. With `const object = { id: ref(1) }`, `{{ object.id + 1 }}` renders `[object Object]1`; destructure `id` to the top level or use `object.id.value`.
- Passing a reactive property into a function passes a plain value; pass a getter (`() => state.count`) or a ref instead.
- Large immutable data (lists of thousands of rows from an API) does not need deep reactivity; use `shallowRef` and replace the whole value.
- `watch` on a reactive object is deep by default; on a getter it is shallow unless `{ deep: true }` is set. Be explicit about which you need.

### Computed versus watchers

| Need | Use | Why |
|---|---|---|
| A value derived from other state | `computed` | Cached until a dependency changes; keeps the getter pure |
| A side effect when state changes (fetch, storage, analytics, imperative DOM or third-party API) | `watch` with an explicit source | Runs only when that source changes; old and new values available |
| A side effect that depends on everything it reads | `watchEffect` | Tracks dependencies read synchronously; reads after the first `await` are not tracked |
| Reading the updated DOM in the callback | `{ flush: 'post' }` or `watchPostEffect` | Callbacks run before the owner's DOM update by default |
| React to the first change only | `{ once: true }` (3.4+) | Avoids a manual stop |

- Keep computed getters free of side effects (no state mutation, requests or DOM changes) and never mutate a computed's return value; change the source state instead.
- Register cleanup for async side effects. `onWatcherCleanup` (3.5+) must be called synchronously inside the watcher, before any `await`; the `onCleanup` argument passed to the callback has no such restriction.
- Create watchers synchronously in `setup` or `<script setup>` so they stop with the component. A watcher created in a timer or after an `await` is not bound to the component and leaks unless you call the handle it returns.
- Watch a getter (`() => obj.count`), not a value read from reactive state (`obj.count`), or the watcher receives a plain number and never fires.

### Template security

- Text interpolation and bound attributes are escaped; `v-html`, `innerHTML` in render functions and user-supplied templates are not. Never pass untrusted HTML to them without a maintained sanitiser, and never compile user-provided templates in the browser or on the server.
- Bound URLs (`:href`, `:src`, `:action`) can still carry `javascript:` URLs; allowlist `http:` and `https:` (and other schemes you need) before binding, and remember a valid URL can still lead somewhere unsafe.
- User-provided styles bound with `:style` can overlay or disguise interface elements (clickjacking); allow only specific properties and values, or isolate such content in a sandboxed iframe.

## 4. State with Pinia

Pinia 4 is ESM-only and expects `@vue/devtools-api` v8 to be installed alongside it; check both when upgrading from Pinia 3.

```ts
export const useCartStore = defineStore('cart', () => {
  const lines = ref<CartLine[]>([])
  const total = computed(() => lines.value.reduce((s, l) => s + l.qty * l.price, 0))
  function add(line: CartLine) { lines.value = [...lines.value, line] }
  return { lines, total, add }
})
```

- Setup stores return every piece of state you want serialised for SSR and devtools; private refs that are not returned are invisible to both.
- Destructure state with `storeToRefs(store)`; destructuring the store directly loses reactivity (actions can be destructured directly).
- Keep server data caching (pagination, invalidation, retries) in a data-fetching layer; use Pinia for client state and cross-component workflow state.
- Never call `useXStore()` at module top level in SSR code; call it inside `setup`, a composable or a handler so it resolves the per-request Pinia instance.

## 5. SSR, hydration and the Nuxt boundary

Cross-request state pollution is the main SSR failure. Module-level singletons are shared by every request on the server.

```ts
// Incorrect on the server: one router and store for all users
const pinia = createPinia()
export const app = createSSRApp(App).use(pinia)

// Correct: a fresh app, router and store per request
export function createApp() {
  const app = createSSRApp(App)
  const pinia = createPinia()
  const router = createRouter({ history: createMemoryHistory(), routes })
  app.use(pinia).use(router)
  return { app, pinia, router }
}
```

Hydration mismatches come from:

- invalid HTML nesting (for example a `<div>` inside a `<p>`), which the browser parser rewrites;
- values that differ between server and client (random ids, `Date.now()`, locale or time-zone formatting); render them client-only in `onMounted`, or use `useId()` for ids;
- custom directives, which do not run during SSR; implement `getSSRProps` when a directive affects attributes;
- teleports, whose content is returned separately in `ctx.teleports`; avoid teleporting to `body` and use a dedicated container.

Nuxt boundary: Nuxt 4 owns routing, server routes, data fetching (`useFetch`, `useAsyncData`) and per-request state (`useState`). Inside Nuxt, use those primitives rather than the raw patterns above; outside Nuxt you own every per-request concern yourself. Nuxt 5 is in alpha at review time and changes defaults (for example `useCookie` storing plain strings unless `serializer: 'json'` is set); do not adopt it for production without reading its upgrade guide.

## 6. Testing

- Unit-test composables by calling them inside a minimal component or with `withSetup`-style helpers so lifecycle hooks and `onCleanup` run.
- Component tests: Vitest with `@vue/test-utils` (2.x). Mount, interact, `await` the next tick (`await wrapper.find('button').trigger('click')` already awaits), then assert on rendered output, not on internal refs.
- Stores: create a fresh Pinia per test with `setActivePinia(createPinia())`, or `createTestingPinia` from `@pinia/testing` for component tests that stub actions.
- SSR: render with `renderToString` in a test and assert the HTML, and run an end-to-end test that loads the page with JavaScript enabled and checks the console for hydration warnings.

```ts
it('disables cancel when order is shipped', async () => {
  const wrapper = mount(OrderView, { props: { orderId: 'o1' }, global: { plugins: [createTestingPinia()] } })
  await flushPromises()
  expect(wrapper.get('button').attributes('disabled')).toBeDefined()
})
```

## 7. Migration from Vue 2

Vue 2 reached end of life on 31 December 2023; the final release is 2.7.16 and it no longer receives fixes, including security fixes. Paid extended support exists (HeroDevs Never-Ending Support) for teams that cannot finish in time. Vue 3 has been the default version since February 2022.

1. Upgrade to Vue 2.7 first; it backports the Composition API and `<script setup>`, so new code can be written in the target style.
2. Inventory dependencies: UI libraries, router (Vue Router 4), state (Vuex to Pinia), and any library touching Vue internals.
3. Switch the build to the migration build (`@vue/compat`), which runs Vue 3 with Vue 2 behaviour and emits deprecation warnings. Compatibility can be configured globally and per component.
4. Fix warnings feature by feature, turning compat flags off as you go; remove `@vue/compat` when none remain.
5. The migration build does not help with libraries that depend on Vue 2 internals, IE11 support or custom SSR setups; plan replacements for those.

Common breaking changes to search for: filters (removed; use methods or computed), `$on`/`$off`/`$once` event bus (removed; use a small emitter or state), `v-model` prop and event names on components (`modelValue` / `update:modelValue`), `.sync` modifier, and functional component syntax.

## 8. Failure modes and recovery

| Symptom | Likely cause | Recovery |
|---|---|---|
| UI does not update after assigning new data | Reassigned a `reactive()` variable, or destructured it | Use `ref` or `toRefs`; replace `.value` |
| Template shows `[object Object]1` | Nested ref not unwrapped in template | Destructure to top level or use `.value` |
| Stale data flashes after quick navigation | Earlier request resolved last | Abort in `onCleanup`; ignore aborted results |
| One user sees another user's data with SSR | Module-level store, router or cache | Create app, router and Pinia per request |
| Hydration mismatch warnings | Invalid nesting, random or time-based values | Fix nesting; move values to `onMounted` or `useId()` |
| Build breaks after Pinia upgrade | Pinia 4 ESM-only or missing `@vue/devtools-api` v8 | Make the toolchain ESM-capable; install the peer |
| Type errors appear after a Vue minor update | Type definitions may break in minors | Pin the minor range (`~3.5.x`) and upgrade deliberately |
| Library breaks on a newer compiler | Compiled with a newer compiler than the runtime supports | Match compiler and runtime minors in libraries; declare peer ranges |

## 9. Verification

- `vue-tsc --noEmit` passes, including templates.
- Unit and component tests pass in Vitest; SSR snapshot or HTML assertions exist for server-rendered pages.
- Browser console shows no hydration or reactivity warnings during an end-to-end run of the main journeys.
- For SSR apps, run two concurrent requests as different users in a test and confirm no state crosses between them.
- Vue DevTools: confirm Pinia state and component props match expectations; record Core Web Vitals before and after rendering changes as in [Performance diagnosis](performance-diagnosis.md).

## 10. Version notes

- Release policy (no fixed cycle, minors every few months with a beta, TypeScript definitions can change in minors, compiler/runtime compatibility caveat): https://vuejs.org/about/releases.
- Current releases and the 3.6 release-candidate status: https://github.com/vuejs/core/releases; npm `vue` latest 3.5.49, `rc` 3.6.0-rc.21, checked 2027-01-02.
- Reactivity fundamentals and caveats: https://vuejs.org/guide/essentials/reactivity-fundamentals.html.
- SSR guide (cross-request pollution, hydration mismatch, directives, teleports): https://vuejs.org/guide/scaling-up/ssr.html.
- Vue 2 end of life (31 December 2023, final 2.7.16): https://v2.vuejs.org/eol/.
- Migration build: https://v3-migration.vuejs.org/migration-build.html.
- Pinia 4.0.0 release notes (ESM-only, devtools-api v8): https://github.com/vuejs/pinia/releases/tag/v4.0.0; npm `pinia` latest 4.1.1.
- Nuxt: https://nuxt.com/docs; npm `nuxt` latest 4.7.1, `alpha` 5.0.0-alpha.1, checked 2027-01-02.

## 11. Limitations

- Vue 3.6 features (still release candidate at review) are not covered; re-review when it reaches stable.
- Nuxt is covered only at the boundary; its data-fetching, caching and deployment details need the Nuxt docs for the installed version.
- Component libraries, Vue Router internals and Vapor mode are out of scope.
- Extended support offerings for Vue 2 are commercial; their terms were not evaluated.

## 12. Review checklist

- [ ] New components use `<script setup>` with typed props and emits.
- [ ] Replaceable values use `ref`; no destructuring of `reactive` objects or stores without `toRefs`/`storeToRefs`.
- [ ] Async composables cancel or ignore stale results and expose loading and error states.
- [ ] SSR code creates app, router and store per request; no module-level mutable state.
- [ ] Hydration warnings are absent in the browser console.
- [ ] Vue minor range is pinned and upgraded deliberately; Pinia peers are installed.
- [ ] Any remaining Vue 2 code has a dated migration plan or a documented extended-support arrangement.
