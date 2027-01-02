---
name: robotics-control-engineering
description: Design robotic and control systems that interact safely and predictably with physical environments under sensing, actuation, timing and uncertainty constraints. Use when designing or tuning control loops, state estimation, motion planning, sensor fusion or actuator limits, or safety interlocks and fail-safe behaviour for robots and other physical control systems.
---

# Robotics Control Engineering

## Purpose
Design robotic and control systems that interact safely and predictably with physical environments under sensing, actuation, timing and uncertainty constraints.

## When to use
Use for robots, autonomous systems, industrial control, motion systems, drones, manipulators and cyber-physical systems. Typical triggers: tuning or reviewing a PID loop, porting a continuous-time controller to a fixed-rate digital implementation, adding a state estimator or Kalman filter, diagnosing oscillation, windup or instability, defining safe stop behaviour and interlocks, or planning simulation and hardware-in-the-loop validation.

Do not use as the primary skill for structural or mechanism design, drive and power electronics design, perception-model training or formal safety certification; route those through the specialist table below and keep this skill for the control loop, estimation and motion behaviour.

## Specialist routing
| Task signal | Specialist skill |
|---|---|
| Firmware timing, interrupts, WCET, fixed-point, watchdogs, firmware update | `embedded-systems` |
| Numerical integration, discretisation accuracy, matrix conditioning in estimators | `numerical-methods` |
| Hazard analysis, safety integrity and assurance case | `safety-critical-engineering` |
| Mechanical loads, mechanisms and structures | `mechanical-engineering` |
| Motor drives, power electronics, sensors and wiring | `electrical-engineering` |
| Perception models (camera, lidar learning components) | `computer-vision`, `deep-learning-engineering` |
| Concurrency and real-time messaging between software components | `concurrency-engineering` |
| Statistical analysis of field or test data | `statistical-analysis` |

## Required inputs and context
Inspect the system boundary, intended use, operating environment, existing design records, applicable codes and standards, stakeholders, interfaces, hazards, lifecycle constraints and available evidence. Identify what is known, assumed and unknown. Do not substitute generic software guidance for qualified domain engineering or local regulatory review. Specifically gather: plant model or identification data, actuator limits (torque, current, rate), sensor specifications (resolution, noise, latency, bandwidth), control loop rates and measured jitter, existing controller code and gains, safety functions and stop categories, and test infrastructure (simulation, HIL rigs, test cells).

## Key concepts
- **Plant, controller, sensor, actuator**: the loop elements; every element adds dynamics, delay, noise or limits.
- **Bandwidth and delay**: closed-loop bandwidth sets how fast disturbances are rejected; pure delay (sensing, computation, communication, zero-order hold) erodes phase margin in proportion to frequency.
- **Stability margins**: gain margin and phase margin quantify robustness to model error and delay.
- **Saturation and windup**: actuators have limits; an integrator that keeps accumulating while the actuator is saturated causes large overshoot when the error reverses.
- **Discretisation**: a digital controller samples, computes and holds; the sample period and discretisation method change the controller's behaviour.
- **State space and observability**: x' = Ax + Bu, y = Cx + Du; observers estimate unmeasured states when the pair (A, C) is observable.
- **Kalman filter**: optimal linear estimator for linear systems with Gaussian noise given process and measurement covariances; extended and unscented variants handle mild nonlinearity.
- **Safety function**: a function, independent of normal control where required, that brings the system to a safe state on a hazardous condition (emergency stop, safe torque off, speed and separation monitoring).

## Workflow
1. Define operational design domain, mission, hazards, human interaction and fail-safe states; name the stop category for each stop function.
2. Model plant dynamics, actuators, sensors, sampling, latency, noise, uncertainty and environmental limits; identify the plant from step or frequency-response data when no first-principles model is trustworthy.
3. Specify control objectives as measurable requirements: bandwidth or settling time, overshoot, steady-state error, disturbance rejection, noise sensitivity, gain and phase margins, and actuator usage limits.
4. Separate perception, planning, control, safety supervision and actuation authority; the safety layer must be able to override all others and must not depend on learned components.
5. Choose sample rate and timing budget from the required closed-loop bandwidth and the measured computation and communication delays; verify jitter on the target.
6. Design the controller (PID, state feedback with observer, model predictive control) with explicit saturation handling, anti-windup, derivative filtering and bumpless transfer between modes.
7. Discretise deliberately (Tustin, zero-order-hold equivalents or direct discrete design), and check the discrete loop's margins including one sample of computational delay.
8. Design state estimation: sensor fusion, observer or Kalman filter with covariances tuned from measured noise, innovation monitoring and fault detection.
9. Validate algorithms in simulation with the plant model including delays, saturation, quantisation and noise; then software-in-the-loop, hardware-in-the-loop, and controlled real-world trials with restricted envelopes.
10. Test sensor failure, actuator saturation, communication loss, timing jitter and overruns, calibration drift, power loss and emergency stop; confirm safe-state reachability within the required time.
11. Commission on hardware incrementally: low gains, reduced speed and force limits, safeguarded test area, then step up against acceptance criteria.
12. Monitor field behaviour and control configuration, calibration and software versions; log loop timing, saturation events, estimator innovations and safety trips.

## Decision guidance
- Simulation is necessary but not sufficient for physical safety.
- A learned perception component must not bypass independent safety limits.
- Stability and safety claims require domain-specific analysis and qualified review.
- **PID or model-based control?** PID suits single-input single-output loops with modest coupling and a reasonably linear plant; state feedback with an observer suits coupled multi-variable systems with a usable model; model predictive control suits systems where constraints dominate performance and computation is available within the sample period.
- **Sample rate**: a common rule of thumb samples roughly 10 to 30 times faster than the desired closed-loop bandwidth; faster sampling reduces delay but amplifies quantisation noise in derivative terms and increases CPU load. Anti-aliasing filters are needed before sampling signals with content above half the sample rate.
- **Margins**: typical design targets are a gain margin of at least about 6 dB and a phase margin in roughly the 30 to 60 degree range; requirements for a specific system come from its uncertainty and safety analysis.
- **Anti-windup method**: conditional integration (clamping) is simple and robust for most loops; back-calculation gives smoother recovery when saturation is frequent; always pair with output limits that match the real actuator.
- **Derivative action**: compute it on the measurement rather than on the error to avoid setpoint kicks, and low-pass filter it; omit it if sensor noise dominates.
- **Estimator choice**: complementary filter for simple sensor fusion with well-separated frequency bands; linear Kalman filter for linear models with known noise statistics; extended or unscented Kalman filter for moderate nonlinearity; particle filters for strongly non-Gaussian problems at higher compute cost.
- **Safety implementation**: safety-rated hardware and independent channels for stop functions when hazard analysis requires them; software-only stops in a general-purpose controller are not equivalent.

## Core practices
- **Must:** Derive the required safety integrity from hazard analysis, and apply lifecycle activities and verification depth proportional to that integrity level.
- **Must:** Identify hazards, estimate and evaluate risk, then reduce it in order: inherently safe design, safeguards, then information for use.
- **Should:** Work from stakeholder needs through requirements, architecture, integration, verification and validation, with technical reviews and trade studies at each gate.

## Implementation patterns

### Discrete PID with derivative on measurement, filtering and clamping anti-windup
```python
class PID:
    def __init__(self, kp, ki, kd, dt, u_min, u_max, tau_d):
        self.kp, self.ki, self.kd, self.dt = kp, ki, kd, dt
        self.u_min, self.u_max, self.tau_d = u_min, u_max, tau_d
        self.integ = 0.0
        self.d_filt = 0.0
        self.prev_y = None

    def step(self, setpoint, y):
        e = setpoint - y
        if self.prev_y is None:
            self.prev_y = y
        # Derivative on measurement, first-order low-pass with time constant tau_d
        raw_d = -(y - self.prev_y) / self.dt
        alpha = self.dt / (self.tau_d + self.dt)
        self.d_filt += alpha * (raw_d - self.d_filt)
        self.prev_y = y

        u_unsat = self.kp * e + self.integ + self.kd * self.d_filt
        u = min(max(u_unsat, self.u_min), self.u_max)
        # Conditional integration: stop integrating when saturated and error pushes further into saturation
        saturated_high = u_unsat > self.u_max and e > 0
        saturated_low = u_unsat < self.u_min and e < 0
        if not (saturated_high or saturated_low):
            self.integ += self.ki * e * self.dt
        return u
```
Run it at a fixed rate from a timer or real-time task; measure actual period and jitter, and use the measured period if it varies.

### Linear Kalman filter step
```python
import numpy as np
def kf_step(x, P, u, z, F, B, H, Q, R):
    x_pred = F @ x + B @ u
    P_pred = F @ P @ F.T + Q
    S = H @ P_pred @ H.T + R                  # innovation covariance
    K = np.linalg.solve(S.T, (P_pred @ H.T).T).T
    innov = z - H @ x_pred
    x_new = x_pred + K @ innov
    I_KH = np.eye(P.shape[0]) - K @ H
    P_new = I_KH @ P_pred @ I_KH.T + K @ R @ K.T   # Joseph form keeps P symmetric positive semidefinite
    return x_new, P_new, innov, S
```
Monitor the normalised innovation squared (innov^T S^-1 innov); persistent values far above the measurement dimension indicate model or covariance mismatch or a sensor fault.

See [Control systems implementation](references/control-systems.md) for tuning procedures, discretisation formulas, margin measurement, observers and safety interlock design.

## Verification and acceptance
- Model assumptions documented and plant model validated against identification data.
- Stability and robustness: measured or computed gain and phase margins on the discrete loop including delays meet the stated requirement; robustness to parameter variation across the operating envelope.
- Timing budgets: loop period, jitter and worst-case computation time measured on target hardware; overruns detected and handled.
- Step, ramp and disturbance responses meet settling time, overshoot and steady-state error requirements; actuator saturation events and recovery observed without windup overshoot beyond limits.
- Estimator consistency: innovation statistics consistent with assumed covariances on recorded data.
- Simulation and HIL tests with fault injection (sensor dropout, stuck values, communication loss, actuator failure) reach the defined safe state within the required time.
- Emergency stop and other safety functions validated on hardware, including stopping time and distance measurements.
- Operational envelope evidence: tests at limits of speed, payload, temperature and supply voltage.

## Common failure modes
- **Unmodeled dynamics**: resonances or flexible modes excited by aggressive gains. Identify the plant over a wider frequency range; add notch or low-pass filtering; reduce bandwidth.
- **Sensor calibration drift**: biased estimates and steady-state error. Monitor innovations; schedule calibration; add bias states to the estimator.
- **Unsafe fallback**: fault handling commands a state that is not safe in all contexts. Define safe states per mode and verify them.
- **Latency-induced instability**: added network or processing delay erodes phase margin. Measure end-to-end delay; include it in design; reduce gains or delay.
- **Actuator saturation and integrator windup**: large overshoot after saturation. Implement anti-windup and realistic output limits.
- **Derivative kick and noise amplification**: spikes on setpoint changes and chattering actuators. Derivative on measurement with filtering.
- **Sample-rate mismatch**: gains tuned at one rate used at another. Recompute discrete gains when the period changes.
- **Testing only nominal paths**: failures appear in the field under faults. Fault-injection campaigns in simulation and HIL.
- **Uncontrolled autonomous deployment**: changes reach robots without staged validation. Versioned configuration, staged rollout and rollback.

## Troubleshooting
- Sustained oscillation: check phase margin, delay, sensor noise passing through derivative, and mechanical backlash or friction (limit cycles); reduce gain or add filtering after diagnosis.
- Slow drift to a wrong position: integrator disabled by anti-windup logic stuck in saturation, sensor bias, or deadband in the actuator.
- Estimator divergence: wrong noise covariances, unobservable states, unmodelled bias, or numerical loss of positive definiteness (use Joseph form or square-root filters).
- Behaviour differs between simulation and hardware: unmodelled delay, quantisation, saturation, friction, or different loop rate; compare logged signals side by side.

## Escalation and limitations
- Safety functions, stop categories, safety integrity and guarding decisions require qualified functional-safety engineers and applicable machinery or sector standards.
- Margins and gains from this skill are engineering starting points, not certified designs.
- Field deployment near people requires authorised risk assessment and sign-off.

## Expected output
Operational design domain, system model, control requirements, controller and estimator design with discretisation and anti-windup choices, timing budget, hazard analysis, simulation/HIL results with fault-injection evidence, commissioning plan and supervised deployment plan.

## Related skills
- `embedded-systems` - real-time implementation, timing and firmware safety.
- `numerical-methods` - discretisation and numerical robustness of estimators.
- `safety-critical-engineering` - safety lifecycle and assurance.
- `systems-engineering` - requirements, interfaces and V&V planning.
- `scientific-computing` - simulation verification and reproducibility.

## Reference files
- [Control systems implementation](references/control-systems.md) - PID tuning and anti-windup, discretisation and sample rate, stability margins, state-space design, observers and Kalman filters, saturation handling and safety interlocks.

## Interaction with other skills
Combine with requirements, architecture, safety, security, quality, testing, reliability, lifecycle and human-factors disciplines as relevant. Resolve conflicts using `engineering-decisions`; treat applicable safety and regulatory requirements as hard constraints.

## Agent conduct and safety
- Never present an AI-generated design or calculation as approved professional engineering work.
- Do not change physical systems, production controls, protection settings or safety limits without authorization and qualified review.
- State assumptions, units, tolerances, boundary conditions, standards editions and model limitations.
- Distinguish analysis, simulation, verification, validation and certification.
- Escalate hazards, uncertainty and non-conformance to accountable domain specialists.

## Completion checklist
Report the design or analysis scope, applicable requirements, assumptions, calculations or tests actually performed, evidence, unresolved risks and required qualified approvals.
- [ ] Hazards, safe states and stop categories defined; safety functions independent of normal control where required.
- [ ] Plant model and delays identified; control requirements measurable.
- [ ] Sample rate justified; timing and jitter measured on target.
- [ ] Saturation limits, anti-windup and derivative filtering implemented.
- [ ] Discrete-loop margins verified including computational delay.
- [ ] Estimator tuned and innovation consistency checked.
- [ ] Simulation, HIL and fault-injection tests passed; emergency stop validated on hardware.
- [ ] Configuration, calibration and software versions controlled for deployment.
