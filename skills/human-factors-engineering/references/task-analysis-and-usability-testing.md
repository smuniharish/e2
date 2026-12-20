# Task Analysis and Usability Testing

## 1. Use specification

Before analysing tasks, write down who uses the system, for what, and where:
- **User groups:** roles, training, experience, language, physical and cognitive characteristics (including disabilities, age, fatigue, stress), frequency of use. Treat groups with materially different characteristics or tasks as separate groups for testing.
- **Use environment:** lighting, noise, vibration, interruptions, gloves or protective equipment, time pressure, shift patterns, co-workers and handoffs, other equipment competing for attention.
- **Intended use and foreseeable misuse:** what the system is for, and plausible ways people will use it differently (workarounds, shortcuts, use by untrained people).
- **Interface:** everything the user perceives or acts on - screens, controls, alarms, labels, packaging, instructions, training material.

## 2. Task analysis

### Hierarchical task analysis
Decompose each goal into tasks and subtasks, with a plan stating order and conditions.

```text
0  Administer scheduled infusion
   Plan: 1 > 2 > 3 > 4; if alarm at any time, do 5
   1  Verify order and patient identity
      1.1 Scan patient wristband
      1.2 Scan medication label
      1.3 Confirm match on screen
   2  Program pump
      2.1 Select drug from library
      2.2 Enter dose rate          <- critical: decimal-point and unit errors
      2.3 Enter volume to be infused
      2.4 Review summary and confirm
   3  Start infusion and observe first minute
   4  Document
   5  Respond to alarm (see alarm response analysis)
```

For each step, record the information needed, the decision made, the action, the feedback the user receives, and the time available. Steps with high consequence if done wrongly, high frequency, or tight time are **critical tasks** and must be covered in validation testing.

### Perception-cognition-action (PCA) analysis of critical tasks
For each critical step ask:
- **Perception:** can the user see, hear or feel the needed information in the real environment? (glare, small text, alarm masked by noise, information on another screen)
- **Cognition:** can the user understand and decide correctly? (ambiguous terms, unit confusion, mode confusion, memory load, calculations)
- **Action:** can the user perform the action correctly? (small targets, adjacent controls with different effects, gloves, force, sequence)

### Error analysis
Classify potential use errors to choose the right control:
| Error type | Example | Typical design control |
|---|---|---|
| Slip (right intention, wrong action) | Pressing the adjacent button | Spacing, shape coding, confirmation for irreversible actions |
| Lapse (memory failure) | Forgetting to unclamp a line | Checklists in the interface, interlocks, reminders at the point of action |
| Mistake (wrong plan or rule) | Entering mg/kg/h when mg/h was meant | Unit display everywhere, dose limits, plausibility checks, clearer mental model |
| Mode error | Input interpreted in a different mode than the user believes | Fewer modes, persistent and salient mode indication, mode-independent critical controls |
| Violation (deliberate deviation) | Bypassing a slow barcode scan | Make the safe way the easy way; investigate why the workaround exists |

Prefer controls in this order: eliminate the hazard by design; guard against the error (constraints, forcing functions, interlocks); detect and allow recovery (undo, confirmation with meaningful summaries, alerts); then information (labels, warnings, training). Training and warnings alone are the weakest controls.

## 3. Usability evaluation methods

| Method | When | Output |
|---|---|---|
| Expert heuristic review | Early and often; cheap | List of likely problems by severity |
| Cognitive walkthrough | Early design, for learnability of specific tasks | Points where a new user would not know what to do |
| Formative usability test | During design iterations | Observed problems and their causes; design changes |
| Summative / validation test | On the final design, with representative users, environment and training | Evidence that critical tasks are performed safely and effectively; residual use-related risks |
| Field studies and contextual inquiry | Before design and after release | Real workflows, workarounds, environment factors |
| Post-market monitoring | After release | Complaints, incidents, use-error reports |

### Planning a test
1. Objectives: which questions or critical tasks the test addresses.
2. Participants: representative of each user group, recruited by actual characteristics (not colleagues or designers). Formative tests often find most major problems with small groups (5-8 per round, repeated across iterations); validation tests need larger groups per distinct user group, set according to the applicable regulatory guidance and risk.
3. Environment: realistic or simulated use environment, including noise, interruptions, lighting and time pressure when relevant.
4. Training: matched to what real users will receive, with a realistic delay between training and test where decay matters.
5. Scenarios: realistic goals without step-by-step instructions; include critical tasks, rare and emergency tasks, and recovery from errors.
6. Data: task success and failure, use errors, close calls and difficulties (observed), time on task, assists, and post-task debriefing on the root cause of each problem from the participant's perspective.
7. Analysis: for each use error or close call on a critical task, determine the root cause in the interface and whether risk controls are adequate; do not dismiss errors as "participant mistakes".

Freshness: regulatory human-factors guidance for medical devices was revised in 2026 and adds or refines terms such as use environment, normal use and residual risk; sample-size and reporting expectations must be read from the current guidance for the jurisdiction; last reviewed 2026-12.

### Measures
- **Effectiveness:** task completion, critical use errors, close calls.
- **Efficiency:** time on task, steps, assists, workload.
- **Satisfaction:** standardised questionnaires.
- Report counts with denominators and intervals; small samples give wide intervals (3 failures in 8 participants has a 95% Wilson interval of roughly 14% to 69%).

## 4. Scoring standard instruments (executed)

The ten-item system usability questionnaire (alternating positive and negative statements, responses 1-5) yields a 0-100 score; the task load index yields an overall workload score from six 0-100 subscales, either raw (unweighted mean) or weighted by 15 pairwise comparisons. Executed with Python 3.14:

```python
def usability_score(responses):
    """Ten responses on a 1-5 scale; odd-numbered items positive, even negative."""
    assert len(responses) == 10 and all(1 <= r <= 5 for r in responses)
    total = sum((r - 1) if i % 2 == 0 else (5 - r) for i, r in enumerate(responses))
    return total * 2.5

def workload_index(ratings, wins=None):
    """ratings: six subscales 0-100. wins: times each subscale was chosen in the
    15 pairwise comparisons (sum 15). Returns raw and, if wins given, weighted score."""
    scales = ["mental", "physical", "temporal", "performance", "effort", "frustration"]
    raw = sum(ratings[s] for s in scales) / 6
    if wins is None:
        return raw, None
    assert sum(wins.values()) == 15 and all(0 <= wins[s] <= 5 for s in scales)
    weighted = sum(ratings[s] * wins[s] for s in scales) / 15
    return raw, weighted

print(usability_score([4, 2, 4, 1, 5, 2, 4, 2, 4, 3]))          # 77.5
print(usability_score([3] * 10))                                 # 50.0
r = {"mental": 70, "physical": 10, "temporal": 60, "performance": 30, "effort": 55, "frustration": 40}
w = {"mental": 5, "physical": 0, "temporal": 4, "performance": 2, "effort": 3, "frustration": 1}
raw, weighted = workload_index(r, w)
print(round(raw, 1), round(weighted, 1))                         # 44.2 57.0
```
Observed: 77.5, 50.0, and workload raw 44.2 / weighted 57.0 - weighting emphasises the dimensions the participant considered most important (here mental and temporal demand). Interpret scores comparatively (design A vs B, before vs after, against your own baseline); they are not pass/fail thresholds by themselves, and a good satisfaction score never outweighs an observed critical use error. Note that the performance subscale is anchored from "perfect" (0) to "failure" (100) so higher always means more load.

## 5. Workload and situation awareness

- Workload rises with task demands, time pressure, interruptions, unfamiliarity and poor interfaces; both overload and underload (monitoring boring automation) degrade performance.
- Measure with subjective scales after tasks, performance on primary and secondary tasks, and, where justified, physiological measures.
- Situation awareness: perceiving relevant elements, understanding their meaning, and projecting near-future states. Probe it by pausing simulations and asking about system state, or by observing whether operators anticipate events.
- Automation: show what the automation is doing and will do next, why, and how to take over; avoid silent mode changes; keep the human practised in manual skills where takeover is expected.

## 6. Reporting

A human-factors report should contain: use specification; critical task list with the analysis that identified them; known use-related hazards and their controls; formative findings and design changes; validation test protocol and results for each critical task; residual use-related risks and their acceptance by the accountable person.
