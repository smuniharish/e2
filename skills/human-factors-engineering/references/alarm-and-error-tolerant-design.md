# Alarm Design and Error-Tolerant Interfaces

## 1. What an alarm is for

An alarm tells an operator about an abnormal condition (equipment malfunction, process deviation) that **requires a timely operator response**. If no action is required, it is not an alarm: make it an event log entry, a status indication or an alert of lower priority. Most alarm-system problems come from violating this definition.

## 2. Alarm management lifecycle

1. **Alarm philosophy:** a governing document defining what qualifies as an alarm, priority scheme, colour and sound conventions, response-time expectations, performance targets, roles and the management-of-change process.
2. **Identification:** candidate alarms from hazard analyses, operating procedures, incident reviews and design.
3. **Rationalisation:** each alarm is justified and documented - cause, consequence of no action, required operator action, time available to respond, priority, set point, deadband and delays. Alarms that fail the test are removed or reclassified.
4. **Detailed design:** set points, deadbands and on/off delays to prevent chattering; state-based or suppression logic for expected alarms (equipment out of service, start-up); presentation in the interface.
5. **Implementation and training.**
6. **Operation:** shelving with time limits and visibility, out-of-service procedures with authorisation.
7. **Maintenance and testing.**
8. **Monitoring and assessment:** measure performance against the philosophy's targets regularly.
9. **Management of change:** every alarm change goes through rationalisation and approval.
10. **Audit:** periodic review of the whole system and its adherence to the philosophy.

## 3. Priority

Priority reflects the severity of consequences and the time available to respond, not how "important" the signal feels to its designer.

| Priority | Consequence if not handled | Time to respond | Typical share of configured alarms |
|---|---|---|---|
| High / urgent | Severe (safety, environment, major loss) | Short (minutes) | Small (around 5%) |
| Medium | Significant | Moderate | Around 15% |
| Low | Minor | Longer | Around 80% |

The shares are a widely used benchmark for annunciated alarms, not a rule; a system where most alarms are high priority has a broken priority scheme. Use at most three or four priorities that operators can distinguish reliably in both visual and auditory channels.

## 4. Performance metrics and benchmarks

Commonly cited benchmarks for a single operator position in continuous process operations (verify against the current edition of the applicable alarm-management standard and the site philosophy; they do not transfer directly to other domains such as medical devices or vehicles):

| Metric | Benchmark |
|---|---|
| Average alarm rate per operator | About 150 per day (about 6 per hour, 1 per 10 minutes) considered very likely acceptable; about 300 per day (about 12 per hour, 2 per 10 minutes) considered the maximum manageable |
| Alarm flood | More than 10 alarms in 10 minutes for one operator; time in flood should be a small fraction (around 1%) |
| Top contributors | The 10 most frequent alarms should be a small share of all alarms (around 1-5%); a few "bad actors" usually dominate |
| Chattering and fleeting alarms | None; an alarm repeating several times within a minute indicates a design defect |
| Stale alarms | Very few standing alarms longer than 24 hours |
| Shelved / suppressed alarms | Tracked, time-limited and reviewed |

Freshness: alarm-management benchmark figures depend on the standard edition and its technical reports; last reviewed 2026-12.

### Computing the metrics (executed)
```python
from collections import Counter, defaultdict
import random

random.seed(5)
# Synthetic one-day alarm log for one operator: (seconds since midnight, tag)
log = [(random.randrange(0, 86400), f"TAG{random.randrange(40):02d}") for _ in range(180)]
# A chattering level switch and a 7-minute flood after a trip at 14:00
log += [(36000 + i * 15, "LSH-101") for i in range(12)]
log += [(50400 + i * 20, f"TRIP{i:02d}") for i in range(21)]
log.sort()

times = [t for t, _ in log]
per_window = Counter(t // 600 for t in times)                   # fixed 10-minute windows
flood_windows = [w for w, n in per_window.items() if n > 10]
tag_counts = Counter(tag for _, tag in log)
top10_share = sum(n for _, n in tag_counts.most_common(10)) / len(log)

by_tag = defaultdict(list)
for t, tag in log:
    by_tag[tag].append(t)
chattering = sorted(tag for tag, ts in by_tag.items()
                    if any(ts[i + 2] - ts[i] <= 60 for i in range(len(ts) - 2)))

print("alarms per day:", len(log))
print("average per 10 min:", round(len(log) / 144, 2), "max in a 10-min window:", max(per_window.values()))
print("flood windows:", len(flood_windows), f"({len(flood_windows) / 144:.1%} of the day)")
print("top-10 share:", f"{top10_share:.0%}", "most frequent:", tag_counts.most_common(1))
print("chattering tags:", chattering)
```
Observed:
```text
alarms per day: 213
average per 10 min: 1.48 max in a 10-min window: 21
flood windows: 2 (1.4% of the day)
top-10 share: 37% most frequent: [('LSH-101', 12)]
chattering tags: ['LSH-101']
```
Reading: the daily total is inside the manageable range, but one chattering switch is the most frequent alarm (fix with deadband or delay) and both the chattering burst and the trip produced flood windows; after the trip an operator received 21 alarms in 10 minutes (consider first-out indication and state-based suppression of consequential alarms). The top-10 share is high because one bad actor dominates. Production analyses use sliding windows as well as fixed windows, and per-operator-position logs.

## 5. Presentation

- Show priority redundantly: colour plus shape or text plus position; never colour alone.
- Reserve alarm colours for alarms; do not reuse red and yellow for normal states.
- Provide an alarm summary sorted by priority and time, with clear acknowledged/unacknowledged and active/cleared states.
- Each alarm links to its cause, consequence and required action (from rationalisation).
- Auditory alarms: distinct sounds per priority, loud enough above ambient noise but not startling; silencing an audio signal must not clear the visual alarm.
- In floods, help the operator find the first-out and the highest priority alarms; group consequential alarms.
- Medical and consumer devices have their own alarm-signal conventions (priority-specific sounds, escalation); follow the applicable domain requirements.

## 6. Error-tolerant interface design

Assume people will make errors; design so errors are hard to make, easy to detect, and cheap to recover from.

| Principle | Examples |
|---|---|
| Constrain inputs | Drop-down lists of valid values; units fixed by context; dose limits from a library with hard and soft limits |
| Make state visible | Persistent mode indicators; current values next to new values on confirmation screens; clear indication when automation is active |
| Forcing functions and interlocks | Cannot start infusion with door open; two-step arming for irreversible actions |
| Meaningful confirmation | Summarise consequences ("Delete 3,214 records from production?") rather than "Are you sure?" which becomes a reflex |
| Undo and reversibility | Soft delete, versioning, grace periods before execution of irreversible commands |
| Consistency | Same action, same place, same meaning across screens and products |
| Error messages | Say what happened, why, and how to fix it, in user terms; keep entered data |
| Avoid look-alikes | Distinct names and shapes for different drugs, commands or controls; tall-man lettering where used in the domain |
| Defaults | Safe defaults; never default to the most dangerous option |
| Numeric entry | Leading zero required for decimals (0.5, not .5), no trailing zeros (5, not 5.0), explicit units, range checks |

Validate controls by testing whether users still make the error with the control in place; controls that rely on users reading text are weak.

## 7. Automation and human oversight

- Automation should keep the operator informed of what it is doing and why, announce mode transitions, and hand back control early with enough time and context.
- Watch for automation complacency (over-trust) and disuse (under-trust after false alarms); calibrate trust with accurate reliability information and low false-alarm rates.
- Keep manual skills practised where takeover is expected.
- Decision support (including machine learning) must show uncertainty and the basis for recommendations, and must not make overriding harder than accepting.
