# Browser QA with evidence

Load this reference when verifying web or desktop-web (Electron-style) behaviour through a real browser: after frontend changes, for end-to-end acceptance, or when an agent must show that a UI works rather than assert it. It complements `test-techniques.md`; tool names are examples, and the same loop applies to any browser automation library.

## The loop

1. **Inventory.** List the user-visible behaviours to check: each acceptance criterion, the changed screens, and the neighbouring flows the change could break. Keep this list in the report.
2. **Start and wait.** Start the app with the project's own command. Wait for readiness by polling a health URL or a specific element, not a fixed sleep. Record the command, port and commit.
3. **Reconnoitre.** Load the page and read the rendered state (accessibility tree or DOM) before acting. Prefer role- and label-based locators over CSS paths; they survive markup changes and double as an accessibility check.
4. **Act with real input.** Drive the UI the way a user would: click, type, press keys, navigate. Do not set state directly or call application internals to make a test pass.
5. **Assert on outcomes.** Check visible text, URL, enabled state, network responses the UI depends on, and persisted results. Wait on conditions, not time.
6. **Capture evidence.** For each checked behaviour keep a screenshot of the end state and the browser console output. Treat console errors and failed requests as findings even when the visible check passed.
7. **Separate visual review.** Functional checks pass or fail mechanically; visual sign-off (layout, overflow, clipping, contrast at the target viewports) is a separate step with screenshots at each viewport, reviewed explicitly.
8. **Clean up.** Stop servers and browsers you started, and remove temporary profiles and test data.

## Viewports and environments

- Check at least one narrow and one wide viewport, plus any breakpoint the change touches. Confirm primary content fits without horizontal scrolling at the narrow size.
- Reuse one browser session while iterating to keep the loop fast, but run the final check in a fresh context so cached state cannot hide a failure.
- For desktop-web shells, verify launch, reload and window lifecycle as well as page content.

## Reporting

The report lists the inventory, which items passed, failed or were not checked, the evidence for each (screenshot, console excerpt, request log), the environment (browser, version, viewport, app commit) and anything that could not be tested. A behaviour without captured evidence is "not verified", not "passed".

## Common failure modes

- Fixed sleeps that pass locally and flake in CI.
- Asserting that an element exists instead of asserting the outcome the user needs.
- Ignoring console errors because the screenshot looks right.
- Testing only the happy path at a single desktop viewport.
- Leaving a dev server running and reusing its stale state in the next check.
- Driving the app through internal APIs, so the test proves the API, not the UI.
