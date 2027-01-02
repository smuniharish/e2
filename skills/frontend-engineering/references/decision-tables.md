# Frontend decision tables

Framework-neutral decisions for rendering mode, state placement, component APIs, memoisation and the test layer that covers each risk. Framework-specific detail is in the Next.js, React, Angular and Vue references.

## Rendering mode selection
| Route characteristics | Prefer | Avoid because |
|---|---|---|
| Public content, changes on deploy, SEO matters | SSG | CSR delays content and weakens crawlability |
| Public content, changes hourly or daily | ISR or SSG with on-demand revalidation | Full SSR adds server cost for identical output |
| Personalised per request, SEO or fast first paint matters | SSR; streaming SSR for slow data | SSG cannot personalise; CSR is blank until JS and data arrive |
| Authenticated, highly interactive app (editor, dashboard) | CSR or server-rendered shell plus client data | Full SSR of rapidly changing interactive state duplicates work |
| Mixed fast and slow data on one page | Streaming with suspense boundaries around slow parts | Blocking the whole response on the slowest query |

## State placement
| Signal | Home |
|---|---|
| Used by one component; losing it on unmount is fine | Local state |
| Shared by siblings | Lift to nearest common parent |
| Must survive reload or be shareable (filters, page, tab) | URL search params |
| Owned by a server; needs caching, refetching, deduplication | Server-state cache library or framework data layer |
| Read by many distant components, changes rarely (theme, locale, session) | Context |
| Frequently updated client state read by many distant components | Store with selector subscriptions |
| Derivable from other state | Compute during render; do not store |

## Composition versus configuration
- More than about three interacting booleans (`isCompact`, `hasIcon`, `isInline`, `showFooter`) signal an implicit variant matrix; replace with explicit variant components or compound children.
- Use render props or slot props only when the parent must pass data back into custom rendering; otherwise prefer plain children.
- Hide the state implementation behind a provider interface so tests and alternative stores can substitute it.

## Memoisation trade-offs
Memoise when profiling shows a component re-rendering expensively with unchanged inputs, or when referential stability is required by a memoised child or an effect dependency. Do not memoise cheap computations or primitives; comparison and memory cost can exceed the saved work and it adds stale-closure risk. If an automatic optimising compiler is enabled, verify its behaviour before adding manual memoisation.

## Testing layer selection
| Risk | Test type |
|---|---|
| Pure formatting, reducers, validators | Unit tests |
| Component behaviour, accessible interactions | Component tests querying by role and label |
| Cross-page journeys, auth, payments, routing | End-to-end tests in real browsers |
| Unintended visual change in shared components | Visual regression with fixed fonts, viewport and data |
