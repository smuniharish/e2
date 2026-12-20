# Real-time firmware engineering

Implementation-level guidance for timing, interrupts, memory, supervision, arithmetic, updates and hardware-in-the-loop testing on resource-constrained devices. Numeric thresholds are starting points; project policy, hazard analysis and the target's datasheet decide the actual values.

Freshness: verify RTOS APIs, MCU errata and secure-boot features against the current vendor documentation for the exact part and version in use; last reviewed 2026-12.

## 1. Timing requirements and WCET

- Write each timing requirement as: activity, trigger (periodic with period T, or sporadic with minimum inter-arrival time), deadline D, and consequence of a miss (hard, firm, soft).
- WCET must account for the target's real behaviour: flash wait states, caches, branch prediction, bus contention from DMA, and interrupt pre-emption measured separately.
- **Measurement-based WCET**: toggle a GPIO or read a cycle counter at entry and exit; drive worst-case inputs (longest branches, full buffers, maximum loop counts); run under concurrent interrupt and DMA load; record the maximum over many runs and add margin. Measurement cannot prove that the worst path was exercised; complement it with code review of loop bounds.
- **Static WCET analysis**: tools compute a safe upper bound from the binary and a processor model; needed when assurance requires a bound rather than an observation. Requires annotated loop bounds and a supported processor.
- Keep loops bounded and avoid data-dependent unbounded iteration in time-critical paths.

## 2. Schedulability

- Fixed-priority scheduling with rate-monotonic priority assignment (shorter period, higher priority) is optimal among fixed-priority schemes for independent periodic tasks with deadlines equal to periods.
- Utilisation screen: U = sum(C_i / T_i). For n such tasks under rate-monotonic scheduling, U <= n(2^(1/n) - 1) is sufficient; the bound approaches ln 2 (about 0.693) for large n. Exceeding it does not prove failure; use response-time analysis.
- Response-time analysis: R_i = C_i + B_i + sum over higher-priority j of ceil(R_i / T_j) * C_j, iterated from R_i = C_i until it converges; the task is schedulable if R_i <= D_i. B_i is the worst blocking from lower-priority tasks holding shared resources.
- Include interrupt handlers as highest-priority load in the analysis.
- Earliest-deadline-first scheduling reaches 100 percent utilisation for independent periodic tasks in theory but degrades less predictably under overload; prefer fixed priority when overload behaviour must be predictable.

## 3. Interrupt design

- ISRs: acknowledge the source, move minimal data, signal a task, return. No blocking calls, no dynamic allocation, no formatted logging.
- Configure interrupt priorities deliberately; know which priorities may call RTOS APIs (many RTOS ports forbid API calls above a configured priority).
- Keep critical sections (interrupts masked) short and bounded; their length adds directly to interrupt latency.
- Shared variables between ISR and task: `volatile` prevents the compiler caching the value but does not make multi-byte access atomic; use atomic types, short critical sections or single-writer ring buffers.
- On cores with caches, DMA buffers need cache maintenance (clean before transmit, invalidate before reading received data) or non-cacheable regions.
- Use priority-inheritance or priority-ceiling mutexes for resources shared between tasks of different priority; never take a mutex in an ISR.

## 4. Memory-constrained programming

- Allocate statically or from fixed-size block pools at initialisation; avoid general heap use afterwards when bounded memory is required.
- Stack sizing: combine static call-graph analysis (compiler stack-usage output) with measured high-water marks (fill stacks with a known pattern at start and check how much was overwritten). Add interrupt nesting depth to the main stack budget.
- Detect overflow: MPU guard regions below each stack, stack-limit registers where the core supports them, or canary checks in the supervisor.
- Avoid recursion and variable-length arrays in constrained code.
- Review the linker map each release: section sizes, unexpected library pulls (for example formatted print pulling in floating point), alignment padding.
- Place const data in flash; check that large lookup tables are not copied to RAM.

## 5. Watchdogs and fault handling

- Service the watchdog only from a supervisor that verifies every critical task has made progress since the last check, plus other health signals (stack canaries, queue depths, sensor freshness).
- Windowed watchdogs reject refreshes that come too early, catching runaway loops.
- Choose a timeout longer than the supervisor period with margin but short enough that the hazard analysis accepts the reaction time.
- On boot, read and log the reset cause (power-on, brown-out, watchdog, software, fault). Count repeated watchdog resets and enter a degraded or recovery mode instead of a reset loop.
- Fault handlers: record fault status registers, stacked program counter and link register to a retained RAM or flash log, then move outputs to the safe state and reset.

## 6. Fixed-point arithmetic

- Choose the Qm.n format from the measured or analysed value range plus headroom: m integer bits cover the range, n fractional bits set resolution 2^-n.
- Products of two Qa.b and Qc.d numbers are Q(a+c).(b+d) in a double-width accumulator; shift back with rounding.
- Accumulate sums in wider types (for example 32- or 64-bit accumulators for 16-bit samples) and saturate once at the end.
- Use saturating arithmetic where wrap-around would be hazardous; signed overflow in C is undefined behaviour, so detect or prevent it rather than relying on wrap.
- Right shift of a negative signed integer is implementation-defined in C; division by a power of two rounds toward zero while arithmetic right shift rounds toward negative infinity. Be explicit.
- Validate against a double-precision reference implementation over the full input range, including extremes, and report maximum and RMS error in least significant bits.
- Filter coefficients quantised to fixed point can move poles; check stability of the quantised filter, and prefer cascaded second-order sections for high-order filters.

## 7. Firmware update safety

- Chain of trust: immutable boot code verifies the signature of the next stage with a public key stored in protected memory; each stage verifies the next.
- Images are signed by a release process with keys held in protected infrastructure (hardware security module or equivalent); devices hold only public keys.
- A/B partitions: write the new image to the inactive slot, verify signature and integrity, mark it for trial boot, and reboot. The new image must confirm itself after passing self-tests; if it does not confirm (crash, watchdog reset, failed checks), the bootloader reverts to the previous slot.
- Anti-rollback: a monotonic security version (stored in one-time-programmable fuses or protected counters) prevents installing older vulnerable images; increment it only after the new image is confirmed.
- Power-fail safety: every step must be resumable or reversible; never erase the running image before the new one is verified.
- Single-slot devices: keep a minimal recovery loader that can receive and verify an image; test the recovery path as rigorously as the main path.
- Execute-in-place code that is not position independent cannot simply run from whichever slot it was written to: either the bootloader swaps images into the execution slot (with a power-safe swap journal) or the build produces a separately linked image per slot and the update service delivers the matching one.
- Keep the immutable root-of-trust part of the bootloader minimal; it is generally not field-updated, so its verification logic, key store and manifest parsing must be reviewed and tested to a higher standard than the application.
- Sign a manifest (version, target device class, digest, size, dependencies) rather than only the raw image, so the device can reject images meant for other hardware or ordering before writing anything.
- Test matrix: valid image; corrupted image; wrong signature; older version; power removed at each stage of download, write, swap and first boot; new image that fails its self-test.

## 8. Hardware-in-the-loop testing

- HIL connects the real controller (or the real firmware on target hardware) to a real-time simulation of the plant and peripherals through actual I/O.
- Use it for timing, closed-loop behaviour, fault injection (sensor open/short, out-of-range values, bus errors, lost messages, supply dips) and regression on every release.
- Keep the plant model validated against the real system for the operating envelope tested; state its limits in test reports.
- Automate HIL runs in CI where rigs allow; record firmware build identifiers, rig configuration and model version with each result.
- Pair HIL with host unit tests (logic), static analysis (rules and undefined behaviour), and final environmental tests on production hardware (temperature, voltage, EMC as required).

## 9. Release checklist

1. Reproducible build with recorded toolchain and flags.
2. Static analysis clean or deviations recorded.
3. Timing and memory budgets re-verified on target.
4. HIL regression passed.
5. Update, rollback and recovery tests passed.
6. Image signed by the release process; debug access locked in the production configuration.
