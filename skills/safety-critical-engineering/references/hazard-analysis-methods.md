# Hazard Analysis Methods: FMEA, FTA and STPA

Different hazard analysis methods look at a system from different directions. Use more than one for anything safety-related: bottom-up component analysis finds single-point failures, top-down analysis finds combinations, and control-structure analysis finds unsafe interactions where nothing has "failed". The numerical example here was executed (Python 3.14); all other content is guidance that must be applied under the direction of qualified safety engineers and the standard that governs the domain.

## 1. Preliminaries common to all methods

1. **Define the system and its boundary:** what is inside, what is the environment, which interfaces cross the boundary, which operating modes exist (start-up, normal, degraded, maintenance, shutdown).
2. **Define losses (harms):** loss of life or injury, environmental damage, loss of mission, major property damage, loss of sensitive data where in scope.
3. **Define hazards:** system states or conditions that, together with worst-case environmental conditions, lead to a loss. A hazard is a system-level state ("vehicle does not maintain safe distance"), not a component failure ("radar fails").
4. **Start the hazard log:** one entry per hazard with id, description, linked losses, operating modes, causes, severity, controls (safety constraints and requirements), verification evidence, residual risk, status and owner. The log lives for the whole lifecycle.

## 2. FMEA - failure modes and effects analysis (bottom-up)

For each component or function, ask how it can fail, what the effect is locally and at system level, how it would be detected, and what mitigates it.

| Item | Failure mode | Local effect | System effect | Severity | Cause | Occurrence | Detection / control | Detectability | Action |
|---|---|---|---|---|---|---|---|---|---|
| Wheel-speed sensor | Output stuck at last value | Speed estimate frozen | Braking control uses stale speed; possible loss of braking modulation | High | Connector fault | Low | Plausibility check against other wheels | Medium | Add cross-check and fail-safe mode |
| Watchdog | Not serviced but not resetting | None until software hang | Hang undetected | High | Misconfigured window | Low | Start-up self-test of watchdog | High | Add self-test |

Notes:
- Do FMEA at the level where failure modes are known (components, functions, software modules). Software FMEA uses functional failure modes: omission, commission, wrong value, too early, too late, stuck.
- **Avoid ranking by risk priority numbers alone** (severity x occurrence x detection). The product treats different combinations as equal (a catastrophic but rare failure can score lower than a minor frequent one), the scales are ordinal, and small rating changes reorder priorities. Treat high severity as a priority in its own right, then use occurrence and detection to plan actions.
- FMEA considers single failures; combinations and common causes need FTA or dependent-failure analysis.

## 3. FTA - fault tree analysis (top-down)

Start from an undesired top event (usually a hazard) and decompose it with AND and OR gates down to basic events (component failures, human errors, external events).

- **Minimal cut sets:** smallest combinations of basic events that cause the top event. A single-event cut set is a single point of failure.
- **Qualitative use:** find single points of failure and common causes (one event appearing in many cut sets).
- **Quantitative use:** with basic-event probabilities (or failure rates and exposure times), estimate top-event probability. The rare-event approximation sums cut-set probabilities; it is conservative when probabilities are small and events independent.
- **Independence:** AND gates assume independent events. Shared power, shared software, shared environment, maintenance errors and design faults violate this. Model common-cause failures explicitly (for example with a common-cause basic event) or the result will be optimistic by orders of magnitude.

Executed example: top event "uncommanded actuator movement" = (controller A fails AND controller B fails) OR (shared power supply surge) OR (controller A fails AND monitor fails).

```python
import math
from itertools import product

p = {"A": 1e-3, "B": 1e-3, "PSU": 1e-5, "MON": 1e-2}

# Fault tree as nested gates
tree = ("OR", [("AND", ["A", "B"]), "PSU", ("AND", ["A", "MON"])])

def cut_sets(node):
    if isinstance(node, str):
        return [frozenset([node])]
    gate, kids = node
    sets = [cut_sets(k) for k in kids]
    if gate == "OR":
        result = [s for ss in sets for s in ss]
    else:  # AND: combine one cut set from each child
        result = [frozenset().union(*combo) for combo in product(*sets)]
    return minimise(result)

def minimise(sets):
    return [s for s in sets if not any(o < s for o in sets)]

def top_occurs(node, state):
    if isinstance(node, str):
        return state[node]
    gate, kids = node
    vals = [top_occurs(k, state) for k in kids]
    return any(vals) if gate == "OR" else all(vals)

mcs = sorted(cut_sets(tree), key=len)
print("minimal cut sets:", [sorted(s) for s in mcs])

rare_event = sum(math.prod(p[e] for e in s) for s in mcs)
exact = 0.0
names = list(p)
for bits in product([False, True], repeat=len(names)):
    state = dict(zip(names, bits))
    if top_occurs(tree, state):
        pr = 1.0
        for n in names:
            pr *= p[n] if state[n] else 1 - p[n]
        exact += pr
print(f"rare-event approximation {rare_event:.4e}, exact {exact:.4e}")

# Common cause: 5% of controller failures (beta factor) are shared between A and B
beta = 0.05
p_cc = beta * p["A"]
print(f"with common cause, A-and-B contribution rises from {p['A'] * p['B']:.1e} to about {p_cc + p['A'] * p['B']:.1e}")
```
Observed:
```text
minimal cut sets: [['PSU'], ['A', 'B'], ['A', 'MON']]
rare-event approximation 2.1000e-05, exact 2.0990e-05
with common cause, A-and-B contribution rises from 1.0e-06 to about 5.1e-05
```
Readings: the power supply is a single point of failure and dominates the redundant pair; adding a 5% common-cause fraction makes the "redundant" controllers about fifty times more likely to fail together than the independence assumption suggests, so the top event is now dominated by common cause. Values are illustrative; real analyses use justified failure data, exposure times and the method required by the governing standard.

## 4. STPA - system-theoretic process analysis (control structure)

Accidents in software-intensive systems often happen without any component failing: each part does what it was designed to do, but the interactions are unsafe (wrong assumptions about the process, missing feedback, conflicting controllers, human-automation confusion). STPA models the system as a hierarchy of controllers and controlled processes and asks how control could be unsafe.

### Four steps
1. **Define the purpose of the analysis:** losses, system-level hazards, and system-level constraints (the inverse of hazards: "the vehicle must maintain safe distance").
2. **Model the control structure:** controllers (human and automated), the control actions they issue, the feedback they receive, and the controlled processes. Include humans, organisations and regulators where relevant.
3. **Identify unsafe control actions (UCAs).** For each control action, consider four ways it can be unsafe:
   - not provided when needed;
   - provided when it creates a hazard;
   - provided too early, too late or in the wrong order;
   - stopped too soon or applied too long (for continuous actions).
   Each UCA is written with its context: "Brake controller does not provide brake command when obstacle is within stopping distance and vehicle is moving" -> linked hazard.
4. **Identify loss scenarios:** why each UCA could occur (controller's process model is wrong because feedback is missing, delayed or incorrect; flawed control algorithm; conflicting controllers; human mode confusion) and why a correct control action might not be executed (actuator failure, delayed execution, disturbed process). Derive requirements and design changes from the scenarios.

### Example fragment (illustrative)
| Control action | Not provided | Provided unsafely | Wrong timing / order | Stopped too soon / too long |
|---|---|---|---|---|
| Infusion pump: start infusion | (not hazardous by itself) | UCA-1: start when line is not primed and air is present [H-1] | UCA-2: start before clinician confirms dose [H-2] | UCA-3: continue beyond programmed volume [H-2] |

Scenario for UCA-3: the pump's volume estimate (process model) drifts because occlusion causes undetected under-delivery followed by bolus release; feedback is only motor revolutions, not flow. Requirement: independent flow or pressure feedback; stop on discrepancy.

## 5. Choosing and combining

| Concern | Method |
|---|---|
| Single component failures and their effects | FMEA (hardware), functional FMEA (software) |
| Combinations, redundancy, quantitative targets | FTA, with common-cause analysis |
| Unsafe interactions, software and human control, requirements gaps | STPA |
| Early design, little detail | Preliminary hazard analysis; STPA at system level |
| Process plants, deviations from design intent | Hazard and operability study (guide-word based) |
| Operational sequences, initiating events | Event tree analysis |
| Security-caused hazards | Combine with threat analysis; see `security-engineering` |

Outputs from all methods feed the same hazard log and the same set of safety requirements, each traceable to verification evidence and argued in the safety case.

## 6. Quality checks for any hazard analysis

- Boundary, modes and assumptions explicit; analysis updated after every significant design change.
- Hazards stated as system states, not component failures.
- Human roles, maintenance and degraded modes included.
- Common causes and dependent failures examined.
- Every hazard has controls, verification evidence and an owner; residual risk accepted by the authorised person.
- Reviewed by people independent of the design, with the independence the governing standard requires.
