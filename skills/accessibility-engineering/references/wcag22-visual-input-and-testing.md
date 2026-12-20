# WCAG 2.2 AA visual, input and testing checks

Second part of the WCAG 2.2 AA engineering catalogue: contrast, resize and reflow, motion and timing, pointer input and target size, consistency, screen reader testing, automated tool limits and a finding template. Structure, names, keyboard, ARIA and forms are in [WCAG 2.2 AA engineering checks](wcag22-aa-engineering-checks.md). Criterion numbers and levels were checked against the W3C WCAG 2.2 Recommendation. Freshness: verify against the current W3C recommendation and assistive-technology documentation; last reviewed 2026-12.

## 1. Colour and contrast

| Content | Minimum ratio (AA) | Criteria |
|---|---|---|
| Normal text | 4.5:1 | 1.4.3 |
| Large text (at least 24 CSS px, or about 18.66 CSS px bold) | 3:1 | 1.4.3 |
| UI component boundaries, states, focus indicators, meaningful icons and graph elements | 3:1 against adjacent colours | 1.4.11 |
| Disabled controls, pure decoration, logos | No requirement | - |

Contrast ratio formula: `(L1 + 0.05) / (L2 + 0.05)` where `L1` is the relative luminance of the lighter colour and `L2` of the darker. Relative luminance `L = 0.2126 R + 0.7152 G + 0.0722 B` with each sRGB channel linearised: `c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ^ 2.4` (channel scaled 0-1).

```ts
function luminance(hex: string): number {
  const n = parseInt(hex.replace("#", ""), 16);
  const ch = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((v) => {
    const c = v / 255;
    return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
  });
  return 0.2126 * ch[0]! + 0.7152 * ch[1]! + 0.0722 * ch[2]!;
}
export function contrast(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x) as [number, number];
  return (hi + 0.05) / (lo + 0.05);
}
// contrast("#767676", "#ffffff") is about 4.54 - passes 4.5:1 for normal text
```
Enforce contrast in design tokens: test every foreground/background token pair used together in CI.

Do not convey meaning by colour alone (1.4.1): pair red error borders with icons and text; underline links within body text or give them another non-colour cue.

## 2. Resize, reflow, spacing and hover content

| Check | Procedure | Criteria |
|---|---|---|
| Text resizes to 200 percent without loss | Browser zoom to 200 percent | 1.4.4 |
| Reflow at 320 CSS px width without horizontal scrolling for text | Set viewport to 320 px or zoom to 400 percent at 1280 px | 1.4.10 |
| Text spacing overrides do not clip content | Apply line-height 1.5, paragraph spacing 2x, letter spacing 0.12em, word spacing 0.16em | 1.4.12 |
| Tooltips and popovers on hover/focus are dismissible (Escape), hoverable and persistent | Hover, move pointer into tooltip, press Escape | 1.4.13 |
| Orientation not locked unless essential | Rotate device | 1.3.4 |

Use relative units (`rem`, `%`), avoid fixed heights on text containers, and allow content to wrap.

## 3. Motion, timing and flashing

- Nothing flashes more than three times per second (2.3.1).
- Auto-playing, moving or auto-updating content lasting more than five seconds can be paused, stopped or hidden (2.2.2).
- Time limits can be turned off, adjusted or extended, with warning (2.2.1).
- Respect `prefers-reduced-motion` for non-essential animation (parallax, large transitions); this supports users with vestibular disorders even though the specific AAA motion criterion is beyond AA.
- Device-motion triggered actions (shake) need a UI alternative and can be disabled (2.5.4).

## 4. Pointer input and target size

| Check | Criteria |
|---|---|
| Multi-point or path-based gestures have single-pointer alternatives | 2.5.1 |
| Actions fire on up-event or can be aborted | 2.5.2 |
| Dragging has a single-pointer alternative (buttons to move, reorder) | 2.5.7 |
| Targets at least 24 by 24 CSS px, or undersized targets spaced so that a 24 CSS px diameter circle centred on each target's bounding box does not intersect another target or another undersized target's circle; exceptions for inline links in text, equivalent controls elsewhere, user-agent controls and essential presentation | 2.5.8 |

```css
.icon-button { min-width: 24px; min-height: 24px; } /* AA minimum; 44px is a better default for touch */
```

## 5. Consistency and help

- Navigation repeated across pages appears in the same relative order (3.2.3); components with the same function are identified consistently (3.2.4).
- Help mechanisms (contact details, chat, self-help link) appear in the same relative order across pages where provided (3.2.6).

## 6. Screen reader testing procedure

Combinations to cover (adjust to your user analytics): NVDA with Firefox or Chrome on Windows; JAWS with Chrome on Windows where enterprise users matter; VoiceOver with Safari on macOS; VoiceOver with Safari on iOS; TalkBack with Chrome on Android.

Per critical journey:
1. Start at the top of the page; read the page title and navigate by landmarks.
2. List headings; confirm the outline describes the page.
3. Tab through interactive elements; confirm each announces a sensible name, role and state.
4. Operate every control using screen reader conventions (browse versus focus modes on desktop; swipe and double-tap on mobile).
5. Trigger errors, loading states and success messages; confirm they are announced once and not duplicated.
6. Open and close dialogs and menus; confirm focus moves in and returns correctly.
7. Record: assistive technology and version, browser and version, OS, steps, expected and actual announcement, severity, criterion.

Basic keys: NVDA and JAWS `H` next heading, `D` (NVDA) or `R` (JAWS) next landmark or region, `NVDA+F7` elements list in NVDA and `Insert+F6`/`Insert+F7` heading and link lists in JAWS; VoiceOver macOS `Control+Option` as modifier with the rotor on `Control+Option+U`; iOS and Android: swipe right for next element, double-tap to activate, rotor or reading controls to change navigation unit. Verify key bindings against the current documentation of each product.

## 7. Automated tools: what they catch and miss

| Typically detectable automatically | Needs human judgement |
|---|---|
| Missing `alt`, missing form labels, empty buttons or links | Whether alt text is accurate and useful |
| Insufficient contrast on plain text over solid colours | Contrast over images, gradients, hover/focus states |
| Invalid ARIA attributes, roles, broken ID references | Whether ARIA semantics match behaviour |
| Missing `lang`, duplicate IDs, missing page title | Whether headings and labels are descriptive |
| Some focusable-but-hidden content | Keyboard operability, focus order, traps, focus visibility |
| - | Meaningful sequence, error suggestions, timing, motion, cognitive load |

Automated rules engines find a minority of real issues. Use them as a CI floor, not as evidence of conformance.

Example component test with an automated rules engine and Playwright (verify package names and APIs against installed versions):
```ts
import { test, expect } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";

test("checkout has no detectable WCAG A/AA violations", async ({ page }) => {
  await page.goto("/checkout");
  const results = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
    .analyze();
  expect(results.violations).toEqual([]);
});

test("dialog returns focus to its opener", async ({ page }) => {
  await page.goto("/account");
  const opener = page.getByRole("button", { name: "Edit address" });
  await opener.click();
  await expect(page.getByRole("dialog", { name: "Edit address" })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(opener).toBeFocused();
});
```

## 8. Reporting template

| Field | Example |
|---|---|
| ID | A11Y-014 |
| Journey / page | Checkout - payment step |
| Criterion | 3.3.1 Error Identification (A) |
| Severity | Blocker |
| Environment | NVDA 2025.x, Firefox, Windows 11 (record actual versions) |
| Steps | Submit with empty card number |
| Expected | Error announced and associated with field |
| Actual | Red border only; nothing announced |
| Fix | Add text error, `aria-invalid`, `aria-describedby`, focus error summary |
| Owner / target date | Payments team / next sprint |
