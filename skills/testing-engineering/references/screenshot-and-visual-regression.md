# Screenshot capture and visual regression

Use this reference when a task needs a screenshot as evidence (of a desktop app, a browser page or a bug) or when screenshots become automated visual-regression assertions. It complements [Browser QA with evidence](browser-qa-evidence.md), which covers the wider verification loop, and `frontend-engineering` [visual design and fidelity](../../frontend-engineering/references/visual-design-and-fidelity.md), which covers design review. Tool options named here were checked against the Playwright visual comparisons documentation on 2027-01-02; other tools have equivalents, so confirm names in the version you run.

## 1. Evidence screenshots: choose the capture route

| Target | Preferred route | Why |
|---|---|---|
| A web page or web app | The browser automation tool already driving the page (for example Playwright `page.screenshot` or a browser tool in the agent host) | Captures exactly the page state under test, at a known viewport, without OS permissions |
| A design file | The design tool's own export or API | Avoids screen scaling and colour conversion artefacts |
| A native desktop window, a whole screen or something outside the browser | The operating system's capture utility | Only route that sees native UI, dialogs and multi-window state |

For OS-level capture:

1. **Preflight permissions.** Some systems require an explicit screen-recording or screen-capture permission for the process that takes the shot (macOS, for example, gates it in Privacy & Security settings). Check before capturing; a missing permission can silently produce a blank or wallpaper-only image. If the agent runs in a sandbox that blocks capture, ask for the required approval rather than working around it.
2. **Pick the narrowest target.** Prefer one window or a region over the full screen: it is clearer evidence and exposes less unrelated information. Identify the window by application and title, and capture the active window only when you have just brought it to the front.
3. **Handle multiple displays.** A full-screen capture may cover one display or all of them, depending on the tool; state which, or capture the display that holds the target window.
4. **Choose tools by platform.** Use the platform's built-in command-line utility where one exists (for example `screencapture` on macOS, or a desktop-environment tool, `scrot` or ImageMagick `import` on Linux; on Windows, a scripted capture through the platform graphics APIs) and fall back in a documented order when one is missing.
5. **Save deliberately.** Write to a location the user asked for or to the task's working or artefacts directory, never to a shared temporary directory; use descriptive names with a timestamp, and do not overwrite earlier evidence.
6. **Report the result.** Give the saved path, what was captured (window, region or display), the time, and any limitation (for example partial occlusion or reduced resolution).

**Should:** Before sharing a screenshot, check it for secrets, personal data, notifications and unrelated windows; crop or mask them, because images bypass text-based redaction.

## 2. Visual regression: make rendering deterministic

A visual test compares a new screenshot with an approved baseline. It is only useful if the same code always renders the same pixels.

| Source of variation | Control |
|---|---|
| Operating system, browser build, GPU and headless mode | Generate and compare baselines in one pinned environment, usually the CI container image. Keep separate baselines per browser and platform; Playwright names them with the project and platform (for example `-chromium-linux`). |
| Fonts | Install the exact fonts in the image, self-host web fonts, and wait for `document.fonts.ready` before capture. A missing font silently falls back and shifts every line. |
| Animations, transitions and carets | Disable or finish them before capture. Playwright's `toHaveScreenshot` defaults to `animations: "disabled"` (finite animations fast-forwarded, infinite ones reset) and `caret: "hide"`; also honour a reduced-motion setting in the app. |
| Viewport and device pixel ratio | Fix viewport size and device scale factor per project; set `scale: "css"` (the Playwright default) to keep image size independent of DPR, or `"device"` when testing high-density assets. |
| Hover and focus | Move the pointer away from the page (for example `page.mouse.move(-1, -1)`) and blur focused elements unless the state is the subject of the test. |
| Dynamic content: clocks, dates, random data, avatars, ads, maps, live counts | Freeze time and seed randomness in the test; stub network data with fixtures; mask regions that still vary (Playwright `mask`, drawn in a solid colour such as the default `#FF00FF`) or hide them with a test-only stylesheet (`stylePath`). |
| Loading state | Wait for the application's own ready signal and for images to decode, not for a fixed sleep. Playwright retakes screenshots until two consecutive captures match before comparing, which absorbs short settling but not a slow spinner. |
| Scrollbars and lazy content | Hide scrollbars in the test stylesheet; for `fullPage` captures, scroll to trigger lazy loading first or capture a bounded `clip`. |

Prefer component or story-level snapshots for design-system parts and a few full-page snapshots for key journeys; hundreds of full-page snapshots become unreviewable.

## 3. Comparison thresholds

- Start strict and loosen only with evidence. Playwright's per-pixel colour `threshold` defaults to 0.2 in the YIQ colour space, and `maxDiffPixels` and `maxDiffPixelRatio` are unset, so any differing pixel above the colour threshold fails.
- If anti-aliasing noise appears, first remove its cause (fonts, GPU, DPR). Then allow a small absolute pixel count for small components, or a ratio for large pages, and record why.
- Never raise thresholds to make a real change pass; a threshold that hides a one-line text change is too loose. Test that it is not: change a label in a throwaway branch and confirm the test fails.
- Compare lossless images (PNG or lossless WebP). Lossy formats add noise that thresholds then have to absorb.

## 4. Baseline management

1. Create baselines only from the pinned environment (in CI or the same container locally), never from a developer's own machine and OS.
2. Update baselines with the runner's explicit command (for example Playwright `--update-snapshots`) in a dedicated commit or change, never as a side effect of another run.
3. Review every changed baseline as an image diff in code review, with the reason for the change; reviewers approve pixels, not file names.
4. Store baselines with the tests in version control (or in a dedicated artefact store with versioned references); large binary churn is a sign of too many full-page snapshots.
5. When browsers or the container image are upgraded, regenerate baselines in one reviewed change, separate from product changes, so real regressions are not hidden by upgrade noise.
6. On failure, publish the expected, actual and diff images as CI artefacts and link them from the report.

## 5. Failure triage

| Symptom | Likely cause | Fix |
|---|---|---|
| Passes locally, fails in CI on text edges | Different fonts, OS or GPU | Run locally inside the CI image; install fonts; keep platform-specific baselines |
| Fails intermittently on one region | Unmasked dynamic content or animation | Freeze time, stub data, mask the region, disable animations |
| Whole image shifted by a few pixels | Scrollbar, viewport or DPR change, font fallback | Fix viewport and scale; hide scrollbars; check font loading |
| Diff shows only a spinner or skeleton | Captured before ready | Wait on the application ready condition |
| Tests never fail | Threshold too loose or regions over-masked | Tighten thresholds; mask only what varies; prove failure with a deliberate change |

## 6. Accessibility and other checks alongside screenshots

Screenshots catch layout and styling regressions, not semantics. Pair them with automated accessibility checks, keyboard navigation tests and, for internationalised products, runs under pseudo-locales and right-to-left locales (see `frontend-engineering` [internationalisation](../../frontend-engineering/references/internationalisation.md)). A matching screenshot never proves text contrast, focus order or screen-reader output.

## 7. Verification checklist

- [ ] Capture route matches the target (browser tool, design export or OS utility); OS permission checked before capture.
- [ ] Evidence screenshots saved to a deliberate path, reported with what was captured, and checked for sensitive content.
- [ ] Visual tests run in a pinned environment with fonts installed, animations disabled, fixed viewport and DPR, frozen time and masked dynamic regions.
- [ ] Thresholds justified and shown to fail on a real change.
- [ ] Baseline updates reviewed as image diffs in a dedicated change; diff artefacts published on failure.
