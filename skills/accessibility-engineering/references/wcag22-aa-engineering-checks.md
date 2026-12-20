# WCAG 2.2 AA engineering checks

A practical catalogue of engineering checks for meeting WCAG 2.2 Level AA in web interfaces, with code. This part covers structure, names, keyboard and focus, ARIA and forms. Success-criterion numbers are given so findings can be mapped. This catalogue supports, but does not replace, a full conformance evaluation. Freshness: verify criterion wording and any newer WCAG version against the current W3C recommendation; last reviewed 2026-12.

## 1. Semantic HTML first

| Check | How to verify | Criteria |
|---|---|---|
| Page has a unique, descriptive `<title>` | Inspect head; title changes on client-side route change | 2.4.2 |
| `<html lang="...">` set; foreign-language passages marked with `lang` | Inspect markup | 3.1.1, 3.1.2 |
| Landmarks: one `<main>`, `<header>`, `<nav>` (labelled if several), `<footer>` | Accessibility tree / landmark navigation in screen reader | 1.3.1, 2.4.1 |
| Headings form an outline without skipped meaning; one clear page heading | Heading list in screen reader or devtools | 1.3.1, 2.4.6 |
| Lists use `<ul>`/`<ol>`; data tables use `<table>`, `<th scope>` and `<caption>` | Inspect markup | 1.3.1 |
| Reading order in DOM matches visual order (no CSS reordering that changes meaning) | Tab through; linearise with CSS disabled | 1.3.2, 2.4.3 |
| Skip link or landmarks allow bypassing repeated blocks | Keyboard: first Tab shows skip link | 2.4.1 |

```html
<a class="skip-link" href="#main">Skip to main content</a>
<header>...</header>
<nav aria-label="Primary">...</nav>
<main id="main" tabindex="-1">
  <h1>Order history</h1>
  ...
</main>
```
`tabindex="-1"` on `<main>` lets scripts move focus there after route changes without adding it to the Tab order.

## 2. Accessible names and text alternatives

Name computation priority (simplified): `aria-labelledby` > `aria-label` > native label (`<label>`, `alt`, `<caption>`, `<legend>`) > text content (for roles that take name from content) > `title` (last resort).

| Element | Correct name source |
|---|---|
| Informative image | `alt` describing purpose or content |
| Decorative image | `alt=""` (empty, not missing) |
| Image link or icon button | Text describing the action or destination, not the picture |
| Complex chart | Short `alt` plus adjacent text or data table with the details |
| Form control | Visible `<label for>`; group related controls with `<fieldset>` and `<legend>` |
| Inline SVG icon with meaning | `role="img"` and `aria-label`, or `<title>` inside SVG referenced appropriately |

Rules:
- Visible label text must be contained in the accessible name, ideally at the start (2.5.3 Label in Name), so voice-control users can say what they see.
- Links must make sense from their text, or text plus immediate context (2.4.4); avoid repeated "Read more" without distinguishing context.
- Do not put essential text in images (1.4.5).

```html
<!-- Repeated links distinguished for screen reader users while visible text stays short -->
<a href="/posts/42">Read more<span class="visually-hidden"> about quarterly results</span></a>
```
```css
.visually-hidden {
  position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px;
  overflow: hidden; clip: rect(0 0 0 0); clip-path: inset(50%); white-space: nowrap; border: 0;
}
```

## 3. Keyboard and focus management

| Check | Criteria |
|---|---|
| Every function operable with keyboard alone | 2.1.1 |
| Focus can always leave a component (no trap), except modal dialogs which trap intentionally and close with Escape | 2.1.2 |
| Focus order preserves meaning | 2.4.3 |
| Focus indicator visible | 2.4.7 |
| Focused element not entirely hidden by sticky headers, cookie banners or overlays | 2.4.11 |
| Receiving focus or changing a value does not trigger unexpected context change | 3.2.1, 3.2.2 |
| Single-character shortcuts can be turned off or remapped, or only work on focus | 2.1.4 |

Expected keys for common widgets:
| Widget | Keys |
|---|---|
| Button | Enter and Space activate |
| Link | Enter activates |
| Checkbox | Space toggles |
| Radio group | Arrow keys move and select; Tab enters and leaves the group |
| Tabs | Arrow keys move between tabs; Tab moves into the panel |
| Menu / listbox | Arrow keys move; Enter selects; Escape closes and returns focus to the trigger |
| Dialog | Tab cycles inside; Escape closes; focus returns to the opener |

Native modal dialog with focus restore:
```html
<button type="button" id="open">Edit address</button>
<dialog id="addr" aria-labelledby="addr-title">
  <h2 id="addr-title">Edit address</h2>
  <form method="dialog">
    <label for="street">Street</label><input id="street" autocomplete="street-address">
    <button value="cancel">Cancel</button><button value="save">Save</button>
  </form>
</dialog>
<script type="module">
  const opener = document.getElementById("open");
  const dlg = document.getElementById("addr");
  opener.addEventListener("click", () => dlg.showModal()); // makes the rest of the page inert
  dlg.addEventListener("close", () => opener.focus());
</script>
```

Focus after client-side navigation:
```ts
function onRouteChange() {
  const heading = document.querySelector<HTMLElement>("main h1");
  if (heading) {
    heading.setAttribute("tabindex", "-1");
    heading.focus();
  }
}
```

Keeping focused elements clear of a sticky header:
```css
html { scroll-padding-top: 5rem; } /* match the sticky header height */
```

Never remove the focus outline without a replacement; prefer `:focus-visible` so mouse users do not see rings on click while keyboard users always do. A focus indicator should contrast at least 3:1 with adjacent colours.

## 4. ARIA rules

1. Use native HTML when it exists. No ARIA is better than bad ARIA.
2. Do not change native semantics unnecessarily (`<h2 role="button">` is wrong; put a button inside the heading).
3. Every interactive ARIA control must be keyboard operable; adding `role="button"` does not add key handling.
4. Do not use `role="presentation"` or `aria-hidden="true"` on focusable elements.
5. Every interactive element needs an accessible name.
6. Keep states in sync: `aria-expanded`, `aria-selected`, `aria-checked`, `aria-pressed`, `aria-current`, `aria-invalid` must reflect reality after every change.
7. Reference only IDs that exist (`aria-labelledby`, `aria-describedby`, `aria-controls`).

Disclosure button (correct, minimal):
```html
<button type="button" aria-expanded="false" aria-controls="filters">Filters</button>
<div id="filters" hidden>...</div>
<script type="module">
  const btn = document.querySelector('[aria-controls="filters"]');
  const panel = document.getElementById("filters");
  btn.addEventListener("click", () => {
    const open = btn.getAttribute("aria-expanded") === "true";
    btn.setAttribute("aria-expanded", String(!open));
    panel.hidden = open;
  });
</script>
```

Anti-pattern versus fix:
```html
<!-- Wrong: not focusable, no role, no keyboard -->
<div class="btn" onclick="save()">Save</div>
<!-- Right -->
<button type="button" onclick="save()">Save</button>
```
(Under a strict Content Security Policy, attach handlers in script rather than inline attributes.)

## 5. Forms, errors and status messages

| Check | Criteria |
|---|---|
| Every input has a visible, persistent label; required fields indicated in text, not colour alone | 3.3.2, 1.4.1 |
| Personal-data inputs use correct `autocomplete` tokens | 1.3.5 |
| Errors identified in text and associated with the field | 3.3.1 |
| Error messages suggest a correction when known | 3.3.3 |
| Legal, financial or data-deleting submissions are reversible, checked or confirmed | 3.3.4 |
| Users are not asked to re-enter information already provided in the same process | 3.3.7 |
| Authentication does not require a cognitive function test (memorising, transcribing) without an alternative; allow paste and password managers | 3.3.8 |
| Status messages announced without moving focus | 4.1.3 |

Error summary pattern:
```html
<div role="alert" id="error-summary" tabindex="-1">
  <h2>There are 2 problems</h2>
  <ul>
    <li><a href="#email">Enter an email address</a></li>
    <li><a href="#dob">Enter a date of birth in the format DD/MM/YYYY</a></li>
  </ul>
</div>
```
Move focus to the summary after a failed submit; each link moves focus to the field. Keep each field's inline error associated via `aria-describedby` and set `aria-invalid="true"`.

Live region for non-urgent status (must exist in the DOM before content is injected):
```html
<div role="status" aria-live="polite" id="cart-status"></div>
<script type="module">
  document.getElementById("cart-status").textContent = "Added to basket. 3 items.";
</script>
```

Never block paste in password or one-time-code fields; use `autocomplete="current-password"`, `"new-password"` or `"one-time-code"` as appropriate.

Visual presentation, motion, pointer input, consistency, screen reader testing, automated tool limits and the finding template continue in [WCAG 2.2 AA visual, input and testing checks](wcag22-visual-input-and-testing.md).
