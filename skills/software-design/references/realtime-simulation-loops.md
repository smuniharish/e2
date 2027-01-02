# Real-time simulation loops

Architecture guidance for games, simulations and other real-time interactive applications, with browser specifics where they matter. Use `frontend-engineering` for general browser performance and `testing-engineering` for test strategy.

## 1. Separate simulation from rendering

- **Simulation** owns state and rules: positions, physics, scores, timers. It advances in steps and does not depend on the display.
- **Rendering** reads a snapshot of state and draws it. It never changes simulation state.
- **Fixed simulation step:** advance the simulation in fixed time increments (for example 1/60 s) from an accumulator of elapsed time, running zero or more steps per displayed frame; cap steps per frame so a slow frame does not cause a spiral of catch-up work. Render with interpolation between the last two states if motion looks uneven.
- **Browser main loop:** schedule each frame with `requestAnimationFrame` and use its timestamp for elapsed time; request the next frame first so an exception later in the frame does not stop the loop silently (and report such exceptions). Expect frames to pause when the page is hidden, and clamp large gaps when it resumes.

Benefits: deterministic tests of rules without graphics, replays from recorded inputs, and the option to run the simulation on a server or in a worker.

## 2. Input as actions

1. Read raw device events (keys, pointer, touch, gamepad) in one input layer.
2. Map them to named **actions** ("jump", "fire", "move x") through a binding table that users can change.
3. The simulation consumes actions for the current step, never raw events.
4. Record action streams with step numbers for replays, bug reports and tests.

**Pointer lock** gives relative movement deltas and hides the cursor for camera-style control. Request it only from a user gesture, handle the lock being refused or lost (for example on Escape), show how to release it, and provide a fallback where it is unavailable.

## 3. Save-state boundaries

- Define which state is persisted (progress, settings) and which is derived or transient (particles, caches). Only persisted state goes in saves.
- Save at step boundaries, never mid-step, with a format version and migration for older saves.
- Validate loaded saves; treat them as untrusted input if they can be edited or shared.

## 4. Frame budget and debug overlays

- **Budget:** at 60 Hz a frame has about 16.7 ms for input, simulation, rendering and browser work together. Set a budget per subsystem (for example input 1 ms, simulation 4 ms, render 8 ms) leaving headroom.
- **Measure** per-subsystem time each frame with high-resolution timers, and report percentiles (p50, p95, p99) and the count of frames over budget, not averages. In the browser, watch for long tasks (over 50 ms) and garbage-collection pauses.
- **Debug overlay,** toggled by a key and off in release builds: frame time graph, per-subsystem times, entity counts, simulation step count per frame, and visualisation of collision shapes and input state.

## 5. Browser-specific QA checks

| Check | How |
|---|---|
| Canvas output | Automated screenshots of the canvas at fixed simulation steps with seeded randomness, compared against approved images with a tolerance |
| Graphics context loss | Listen for `webglcontextlost` (prevent default to allow restore) and `webglcontextrestored`; test by forcing loss with the `WEBGL_lose_context` extension and confirming resources are recreated |
| Pointer lock | Request, refuse, and lose lock; the game pauses or recovers and the user can always release the pointer |
| Visibility and focus | Switch tabs and windows; the loop pauses, audio stops and time does not jump |
| Resize and device pixel ratio | Resize, rotate and zoom; canvas size and input coordinates stay correct |
| Input devices | Keyboard only, pointer, touch and gamepad where supported; remapped bindings work |
| Performance | Frame-time percentiles on a low-end target device, within budget |
| Accessibility | Pause available, no flashing beyond safe thresholds, remappable controls, captions or text for audio cues |
