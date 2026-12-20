# Control systems implementation

Implementation-level guidance for digital control loops, state estimation and safety interlocks. All numeric rules of thumb are starting points; requirements for a specific machine come from its own analysis and qualified review.

Freshness: verify standard titles and editions (machinery electrical equipment, emergency stop, robot safety) against current published versions; last reviewed 2026-12.

## 1. PID forms and implementation details

### Forms
- **Parallel (independent gains)**: u = Kp e + Ki integral(e) + Kd de/dt.
- **Standard (ideal, ISA-style)**: u = Kc (e + (1/Ti) integral(e) + Td de/dt); Ki = Kc / Ti, Kd = Kc Td.
- Confirm which form a library or drive uses before transferring gains.

### Discrete positional form
Per sample k with period T:
- P_k = Kp e_k
- I_k = I_{k-1} + Ki T e_k (or trapezoidal: Ki T (e_k + e_{k-1}) / 2)
- D_k = filtered derivative of the negative measurement: with first-order filter time constant Tf, D_k = (Tf / (Tf + T)) D_{k-1} - (Kd / (Tf + T)) (y_k - y_{k-1})
- u_k = sat(P_k + I_k + D_k)

### Discrete velocity (incremental) form
Compute delta u_k and add to the previous output; clamp the accumulated output. Windup is limited naturally because the stored state is the saturated output, and bumpless transfer between manual and automatic is simpler. Integral action is lost if the controller is ever run with Ki = 0 and no other integrating state; check the design.

### Implementation checklist
- Fixed-rate execution from a timer or real-time task; measure period and jitter.
- Derivative on measurement, filtered (Tf typically a fraction of Td, often around Td / 10 as a starting point).
- Setpoint weighting on proportional term (b in u = Kp (b r - y) + ...) to reduce overshoot on setpoint changes without slowing disturbance rejection.
- Output clamping to real actuator limits; rate limiting if the actuator or mechanics require it.
- Anti-windup (section 2).
- Bumpless transfer: on enabling the loop or switching modes, initialise the integrator so the first output equals the current actuator command.
- Units documented for every gain; gains rescaled when the sample period or sensor scaling changes.
- Numeric type and overflow analysis when implemented in fixed-point (see `embedded-systems`).

## 2. Anti-windup

| Method | Mechanism | When to choose |
|---|---|---|
| Conditional integration (clamping) | Freeze the integrator when output is saturated and the error would drive it further into saturation | Default; simple, few parameters |
| Back-calculation | Integrator input includes Kt (u_sat - u_unsat); integrator unwinds at a rate set by tracking time constant Tt | Frequent saturation; smoother recovery. A common starting point keeps Tt between Td and Ti, often sqrt(Ti Td) |
| Integrator limits | Clamp the integral state itself within bounds | Coarse protection; combine with one of the above |
| Velocity form | Store the saturated output | When incremental form is already used |

Test: command a step large enough to saturate for several seconds, then reverse; overshoot after release must stay within requirement and the integral state must not grow while saturated.

## 3. Tuning procedures

1. **Identify the plant.** Apply a step (open loop, small amplitude, safe conditions) and fit a first-order-plus-dead-time model: gain K, time constant tau, delay theta. For integrating or oscillatory plants use appropriate models.
2. **Model-based starting gains.** For a first-order-plus-dead-time plant, the SIMC rules give a PI controller: Kc = tau / (K (tau_c + theta)), Ti = min(tau, 4 (tau_c + theta)), where tau_c is the desired closed-loop time constant; choosing tau_c = theta is a balanced default; larger tau_c is more robust and slower.
3. **Ziegler-Nichols closed-loop** (ultimate gain Ku and period Tu at sustained oscillation): classic PID gives Kc = 0.6 Ku, Ti = Tu / 2, Td = Tu / 8. These settings are aggressive (low damping); use only as a starting point, and only where driving the plant to sustained oscillation is safe. Relay feedback autotuning obtains Ku and Tu with bounded oscillation amplitude.
4. **Refine** in simulation with delays, saturation and noise, then on hardware with conservative limits.
5. **Verify** margins and time-domain requirements (sections 5 and 8).

Cascade loops (for example current inside velocity inside position): tune from the innermost outward; each inner loop should be several times faster (commonly 3 to 10 times in bandwidth) than the loop around it.

## 4. Discretisation and sample rate

### Choosing the sample period T
- Rule of thumb: sample about 10 to 30 times faster than the closed-loop bandwidth.
- Account for total loop delay: sensor latency + computation + communication + output hold. A zero-order hold adds approximately T/2 effective delay; computing with output at the next tick adds one full T.
- Phase lost to a pure delay Td at frequency w is w Td radians; at crossover this subtracts directly from phase margin.
- Anti-aliasing: analogue low-pass filtering before the ADC removes content above the Nyquist frequency 1/(2T); digital filters cannot remove aliasing after sampling.

### Converting continuous designs

| Method | Substitution | Properties |
|---|---|---|
| Forward Euler | s -> (z - 1) / T | Simple; can map stable continuous poles to unstable discrete poles at large T |
| Backward Euler | s -> (z - 1) / (z T) | Always maps stable to stable; adds phase lag |
| Tustin (bilinear) | s -> (2 / T) (z - 1) / (z + 1) | Preserves stability; frequency warping near Nyquist; use prewarping at a critical frequency |
| Zero-order-hold equivalent | exact for piecewise constant inputs | Standard for discretising plant models |
| Matched pole-zero | map poles and zeros via z = exp(s T) | Preserves pole/zero locations |

State-space discretisation with SciPy:
```python
from scipy.signal import cont2discrete
Ad, Bd, Cd, Dd, _ = cont2discrete((A, B, C, D), dt, method="zoh")
```

When the sample period changes, recompute discrete coefficients; never reuse discrete gains tuned at another rate.

## 5. Stability margins

- **Gain margin (GM)**: factor by which loop gain can increase before instability, measured at the phase crossover (phase = -180 degrees).
- **Phase margin (PM)**: additional phase lag tolerable at gain crossover (|L| = 1).
- **Delay margin**: PM (in radians) divided by the gain-crossover frequency; directly answers how much extra latency the loop tolerates.
- **Sensitivity peak Ms**: maximum of |1 / (1 + L)|. It guarantees GM >= Ms / (Ms - 1) and PM >= 2 arcsin(1 / (2 Ms)). Ms = 2 implies GM of at least 2 (6 dB) and PM of at least about 29 degrees; smaller Ms is more robust.

Measuring on hardware: inject a small sinusoidal or chirp signal at the loop summing point, record the signals either side of the injection point, and compute the loop transfer function over frequency. Keep amplitudes within safe limits and stop on abnormal response.

## 6. State-space design and observers

- Model: x_{k+1} = Ad x_k + Bd u_k, y_k = Cd x_k + Dd u_k.
- **Controllability**: rank [B, AB, ..., A^{n-1} B] = n; otherwise some states cannot be influenced. **Observability**: rank [C; CA; ...; C A^{n-1}] = n; otherwise some states cannot be estimated. Rank tests are numerically fragile; prefer checking singular values or Gramians.
- **State feedback**: u = -K x + feedforward; K by pole placement or LQR (weights Q on states and R on inputs trade performance against actuator effort).
- **Integral action**: augment the state with the integral of tracking error to remove steady-state error.
- **Luenberger observer**: x_hat_{k+1} = A x_hat_k + B u_k + L (y_k - C x_hat_k); choose observer poles faster than controller poles (a common heuristic is two to five times faster) but not so fast that measurement noise dominates.
- **Separation principle** (linear, exact model): controller and observer can be designed independently; robustness margins must still be checked on the combined loop because observers can erode them.

## 7. Kalman filter essentials

Predict:
- x_pred = F x + B u
- P_pred = F P F^T + Q

Update:
- S = H P_pred H^T + R
- K = P_pred H^T S^-1
- x = x_pred + K (z - H x_pred)
- P = (I - K H) P_pred (I - K H)^T + K R K^T (Joseph form)

Tuning:
- R from sensor noise measured at rest (variance per channel, cross-covariance if correlated); verify the sensor datasheet against data.
- Q represents unmodelled dynamics and disturbances; start from physical reasoning (for example, a random acceleration spectral density for a constant-velocity model) and adjust using innovation statistics on recorded data.
- Consistency check: normalised innovation squared averaged over time should be close to the measurement dimension; persistent excess means Q or R too small or a model error; persistent deficit means they are too large.
- Gate outliers: reject measurements whose innovation exceeds a chi-square threshold, and count rejections as a health signal.
- Handle asynchronous sensors by predicting to each measurement timestamp; compensate for known sensor latency.
- Nonlinear systems: extended Kalman filter linearises about the estimate (needs accurate Jacobians); unscented filter propagates sigma points; both can diverge with poor initialisation.
- Numerical robustness: Joseph form or square-root implementations keep P symmetric positive definite; symmetrise P after updates if using the simple form.

## 8. Saturation and constraint handling

- Identify every limit: actuator magnitude and rate, current and thermal limits, joint limits, workspace boundaries.
- Shape references (trajectory generation with velocity, acceleration and jerk limits) so the controller rarely saturates.
- Prioritise axes when multi-axis outputs saturate (preserve direction of motion rather than clipping axes independently when path accuracy matters).
- Model predictive control handles constraints explicitly but needs a guaranteed solve within the sample period and a fallback if the solver fails or times out.
- Log saturation duration and count; frequent saturation means the requirement or actuator sizing needs review.

## 9. Safety interlocks and stop functions

### Stop categories (machinery electrical equipment convention)
- **Category 0**: uncontrolled stop by immediate removal of power to actuators.
- **Category 1**: controlled stop with power available to achieve the stop, then power removed.
- **Category 2**: controlled stop with power left available to actuators.

Choose per hazard: category 0 when continued power is the hazard; category 1 when uncontrolled coasting or falling loads are hazardous; category 2 only for operational stops where holding is required and monitored standstill is assured.

### Design principles
- Emergency stop: hardwired, latching, requiring deliberate manual reset; reset must not restart motion by itself.
- Safety functions implemented with safety-rated components and architecture appropriate to the required integrity; dual-channel inputs with cross-monitoring where required; diagnostics for stuck contacts and wiring faults.
- Independence: normal control software (and any learned component) cannot override or delay safety functions.
- Safe torque off removes torque-producing energy from motors without disconnecting supply; braking for vertical axes and gravity-loaded joints must be considered.
- Guard interlocks: opening a guard triggers a stop; restart requires closing the guard and a deliberate action.
- Speed and separation monitoring, and power and force limiting, for robots working near people, configured from risk assessment.
- Watchdogs: loss of controller heartbeat leads to a safe state through independent hardware.
- Configuration control: safety parameters versioned, checksummed, and changed only through an authorised process with revalidation.

### Validation of safety functions
1. Trace each safety function to the hazard it mitigates and its required integrity.
2. Test every trigger path (each e-stop button, each guard, each monitored limit).
3. Measure stopping time and distance under worst-case load and speed; compare with the separation distance assumed in the risk assessment.
4. Inject faults (single-channel failure, welded contact simulation, communication loss) and confirm detection and safe reaction.
5. Record results, equipment versions and the qualified person who accepted them.

## 10. Commissioning sequence

1. Verify sensor signs, scaling and units with the actuator disabled.
2. Verify actuator direction at very low command with safeguards active.
3. Close the innermost loop with low gains; step-test; raise gains toward design values while monitoring margins.
4. Close outer loops one at a time.
5. Enable estimator and compare with independent measurements.
6. Validate safety functions on the assembled system.
7. Expand speed, force and workspace limits stepwise against acceptance criteria.
