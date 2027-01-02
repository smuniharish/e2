# Visual design and fidelity

How an engineer plans, builds and checks the visual layer of an interface: design intent before code, copy, typography and motion inside accessibility and performance limits, translating a visual target into code, and a fidelity review with severity. Usability research, information architecture and formal heuristic evaluation belong to `human-factors-engineering`; conformance detail to `accessibility-engineering`.

## 1. Plan the design before writing components

Write a short design brief before building a new screen or restyling an existing one:

1. **Purpose and audience:** the one job the screen does, who does it, on which devices and in which context (hurried, expert, first-time).
2. **Content inventory:** the real data, longest and empty values, error and loading content, and the primary action. Design with real content, not placeholder text.
3. **Hierarchy:** what the user must see first, second and third; at most one primary action per view.
4. **Existing system:** the design tokens, components and patterns the product already has. Reuse them; a new token or component needs a reason.
5. **Direction:** a deliberate visual direction (density, typographic voice, colour use, shape language, imagery) that fits the brand and task, stated in a sentence or two so reviewers can judge against it.
6. **Constraints:** contrast, target size, reduced motion, supported locales and RTL, performance budget and browser support.

### Anti-template critique

Generic interfaces usually come from defaults rather than decisions. Before accepting a design or generated layout, ask:

- Could this screen belong to any product? If so, what in the brief is not expressed?
- Is every decorative element (gradient, glow, card, icon, illustration) doing a job, or filling space?
- Are all sections the same card grid with the same spacing, regardless of importance?
- Is the typography a single default font at default sizes with no deliberate scale?
- Do empty, error and loading states look designed, or were they left to defaults?
- Does the layout still work with real data lengths, translation expansion and RTL?

Record the answers; change the design where an answer is "no reason".

## 2. Interface copy

- Establish a product voice and a short glossary of terms, then use the same term for the same thing everywhere.
- Match tone to the situation: direct and calm for errors, payments and safety; lighter only where the user's context allows.
- Be clear and brief: remove words that do not change meaning; put the most important information first.
- Label actions with verbs that say what happens ("Delete project", "Send invoice"), not "OK" or "Submit"; keep the label consistent from button to confirmation to success message.
- Error messages state what happened, why if known, and what the user can do next, without blame or codes alone.
- Write plain, inclusive language without jargon or gendered terms, and write for translation: full sentences, no text in images, no meaning carried by word order or puns (see [Internationalisation](internationalisation.md)).
- Give every image, icon-only control and chart a text alternative that conveys its purpose.
- Check copy against the `accessibility-engineering` skill before release: accessible names match visible labels, link and button text make sense out of context, error messages are associated with their fields and announced, and instructions do not rely on shape, colour, position or sound alone.

## 3. Typography, spacing and rhythm

- Define a type scale (a small set of sizes with a consistent ratio) and line heights as tokens; use relative units so text respects user zoom and font-size settings.
- Keep body line length readable (roughly 45 to 80 characters for Latin scripts) and allow wrapping rather than shrinking text.
- Use a spacing scale and apply it consistently; vary spacing to show grouping and hierarchy, not arbitrarily.
- Load web fonts deliberately: subset, preload only the critical face, use `font-display` and fallback metrics to limit layout shift, and limit the number of weights.
- Check contrast for every text and state combination in every theme, including placeholder, disabled-looking but active, hover and focus.

## 4. Motion within accessibility and performance limits

- Use motion to explain change (where something came from or went), confirm an action or show progress; not as decoration on every element.
- Honour `prefers-reduced-motion: reduce`: remove or replace non-essential movement (parallax, large slides, zooms) with a fade or an instant change. Interaction-triggered animation must be possible to disable unless it is essential (WCAG 2.3.3 is AAA, but the reduced-motion preference is the cheap way to meet it).
- Anything that moves, blinks or scrolls automatically for more than five seconds alongside other content needs a way to pause, stop or hide it (WCAG 2.2.2, Level A). Never flash more than three times a second.
- Animate compositor-friendly properties (`transform`, `opacity`); avoid animating layout properties on large trees. Keep durations short (roughly 100 to 300 ms for interface feedback) and never block input while animating.
- Motion must not cause layout shift that counts against CLS, delay the LCP element or add long tasks that hurt INP; measure after adding it.
- Keep focus and keyboard behaviour correct during and after transitions: focus moves to the new content, and nothing off-screen remains focusable.

```css
@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after {
    animation-duration: 0.01ms !important;
    animation-iteration-count: 1 !important;
    transition-duration: 0.01ms !important;
    scroll-behavior: auto !important;
  }
  ::view-transition-group(*), ::view-transition-old(*), ::view-transition-new(*) {
    animation: none !important;
  }
}
```

A global reset like this is a safety net; design a reduced alternative for each meaningful animation instead of relying on it alone.

## 5. View transitions

The View Transition API animates between DOM states in a single-page app (`document.startViewTransition`) and between documents in a multi-page app (`@view-transition { navigation: auto; }`). Same-document support became Baseline in October 2025; older browsers still need the fallback.

Lifecycle: the browser snapshots the old state, runs the update callback, snapshots the new state, then animates pseudo-elements (`::view-transition-old`, `::view-transition-new`, `::view-transition-group`). The `ViewTransition` object exposes `updateCallbackDone`, `ready` and `finished` promises and `skipTransition()`. If the update callback rejects, the transition is abandoned.

```ts
export function withTransition(update: () => void | Promise<void>): Promise<void> {
  const reduce = matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (!document.startViewTransition || reduce) {
    return Promise.resolve(update()); // fallback: apply the change immediately
  }
  return document.startViewTransition(update).updateCallbackDone;
}
```

- Feature-detect and apply the change without animation when the API is missing or reduced motion is requested; the state change must never depend on the animation.
- Give shared elements a unique `view-transition-name`; two elements with the same name at once break the transition.
- Keep transitions short and interruptible; a new navigation should skip the running transition rather than queue behind it.
- In React, use the framework's `<ViewTransition>` component (exported from `react` in current releases; confirm it in the installed version) instead of calling `startViewTransition` yourself, because React coordinates and may interrupt manual transitions. It activates only for updates inside a Transition, Suspense reveal or deferred value, must wrap the DOM node directly, and does not disable itself for reduced motion, so add the media query.
- Check focus, scroll position and screen-reader announcements after the transition, not only the animation.

## 6. From a visual target to code

When implementing from a mock-up, screenshot or design file:

1. **Inventory:** list the components, states and breakpoints visible in the target; map each to an existing component or note it as new.
2. **Extract tokens:** colours, type sizes and weights, spacing, radii, shadows and motion durations. Map each to an existing token; create a new token only when no existing one is within a perceptible difference, and record the decision.
3. **Record assumptions:** anything the target does not show (hover, focus, disabled, error, loading, empty, long content, RTL, smaller and larger viewports, dark theme). Write each assumption down and confirm it with the designer where the choice matters.
4. **Build structure first:** semantic HTML and layout with real content, then tokens, then states, then motion.
5. **Compare and iterate:** run the fidelity review below at each agreed viewport and fix in severity order.

Generated code from images or design tools is a draft: check semantics, accessibility, token use and responsiveness before accepting it.

## 7. Fidelity review

Compare the implementation with the approved target in matching conditions.

**Preconditions.** The approved target for each state and viewport, the running build, fixed test data, fonts loaded, and a known browser, viewport and device pixel ratio. If the target or the build for a state is missing, record the result for that state as **blocked** with what is missing; do not guess.

**Procedure.**

1. Put the implementation in the same state as the target (data, route, theme, locale, scroll position, hover or focus).
2. Capture screenshots at each agreed viewport with stable rendering (same environment as the baseline, animations disabled, dynamic content masked).
3. Compare side by side or with an overlay; list each difference with location (screen, component, viewport, state), expected, actual and recommended change.
4. Assign severity:
   - **P0:** the difference breaks a task, hides or misrepresents content, fails contrast or keyboard access, or breaks a layout at a supported viewport. Blocks release.
   - **P1:** clearly visible divergence from the design system or target (wrong token, spacing, type style, alignment, missing state) that users would notice. Fix before release unless the owner accepts it.
   - **P2:** minor polish (sub-token spacing, subtle radius or shadow differences). Fix when convenient.
5. Fix, then recapture the same states and viewports and confirm each finding is resolved; do not close a finding from the code change alone.
6. Report: states and viewports checked, findings by severity with location and recommendation, blocked items, and the result. The review passes only when no P0 or P1 finding remains open (a P1 may stay open only with the owner's recorded acceptance) and no required state is blocked; otherwise it fails or is blocked.

Automate regression once the design is accepted: visual comparison tests (for example `toHaveScreenshot` in Playwright) generate baselines on first run and compare on later runs; keep the baseline environment fixed, because rendering differs by browser, operating system and hardware, and update baselines only for intended changes. Determinism controls, thresholds and baseline review are detailed in `testing-engineering` [screenshot capture and visual regression](../../testing-engineering/references/screenshot-and-visual-regression.md).

## 8. Review rubric for interface changes

Use this rubric when reviewing a UI change. Each finding names the location and the recommended change.

| Area | Questions |
|---|---|
| Purpose and hierarchy | Is the primary task and action obvious? Does visual weight match importance? |
| Consistency | Are existing tokens, components and terms used? Are new ones justified? |
| States | Are loading, empty, error, success, disabled, hover, focus and selected states designed? |
| Content and copy | Is copy clear, action-oriented and translatable? Does it work with real and long data? |
| Accessibility | Semantics, names, keyboard, visible focus, contrast, target size, reduced motion. |
| Responsiveness | Does it work at each supported viewport, zoom level and orientation, and in RTL? |
| Motion and performance | Does motion explain change and respect preferences? Are CWV budgets met? |
| Fidelity | Does it match the approved target at P0 and P1 level? |

Usability testing with real users, heuristic evaluation and research synthesis are outside this rubric; route them to `human-factors-engineering`.

## 9. Checklist

- [ ] Design brief written; existing tokens and components reused.
- [ ] Anti-template critique answered; decoration justified.
- [ ] Copy clear, consistent and translatable; every action labelled with its effect.
- [ ] Type and spacing scales applied; fonts loaded without layout shift.
- [ ] Reduced motion honoured; no auto-moving content without pause; motion measured against CWV.
- [ ] View transitions feature-detected, named uniquely and focus-safe.
- [ ] Assumptions from the visual target recorded and confirmed.
- [ ] Fidelity review run with severity; findings fixed and recaptured; blocked states reported.
