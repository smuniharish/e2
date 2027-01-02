# Meeting records and schedule visuals

Two recurring delivery artefacts: minutes that others can act on and audit, and schedule charts that show the plan without misrepresenting it.

## 1. Meeting minutes

Minutes record what was decided and done, not a transcript of what was said, with enough context that someone absent can understand why.

### Template
```
Meeting: <name>   Date/time (time zone): <...>   Chair: <name>   Minute-taker: <name>
Attendees / apologies: <names and roles>
Quorum or required approvers present: <yes/no, who>
Papers considered: <document ids and versions>

Decisions
| # | Decision | Rationale and options considered | Approver(s) | Conditions or dissent recorded |

Actions
| # | Action | Owner (one person) | Due date | Acceptance criterion ("done when ...") | Status |

Risks and issues raised:  <item -> register id>
Parking lot (raised, not decided): <item, who will bring it back, when>
Next meeting: <date>
```

### Practices
- **Should:** Record each decision with its rationale, the main alternatives or challenges discussed, and who approved it; record delegated authority when someone is empowered to act later.
- Every action has one named owner, a date and a testable acceptance criterion; carry open actions forward until closed, not silently dropped.
- Declarations of interest and recusals are recorded where the forum requires them.
- **Review before distribution:** the chair (or a named reviewer) checks the draft for accuracy and completeness before circulation, and the meeting confirms the previous minutes at the next meeting; corrections are recorded, not overwritten.
- **Personal data:** record names only in their roles; do not record health, performance or other sensitive personal details about individuals unless the forum's purpose requires it, in which case use a restricted annex; apply the organisation's retention schedule to minutes and recordings, and delete raw recordings and transcripts once the approved minutes exist unless retention is required.
- Distribute promptly (typically within a few working days) and store the approved version in the records system as the authoritative copy.

## 2. Schedule visuals

### Choosing the view
| Need | Best view | Why not a Gantt |
|---|---|---|
| Executive status of a few key dates | milestone chart or milestone table with baseline versus forecast | a full bar chart hides the few dates that matter |
| Showing time-phased work, overlaps and float | Gantt (bar) chart | - |
| Understanding logic and driving paths | network (logic) diagram or driving-path report | Gantt links become unreadable at scale |
| Flow-based or iterative delivery | board, cumulative flow or burn-up chart | fixed bars imply a predictive plan that does not exist |
| Repetitive work across locations or units | line-of-balance chart | hundreds of similar bars |

### Gantt conventions
- **Source from one schedule model.** Generate every chart (detailed for the team, summary for executives) from the same schedule data so different levels stay consistent, and label each chart with the schedule version and data date.
- **Normalised model** when importing from different tools: task id, name, WBS or hierarchy code, start, finish, duration, calendar, percent complete, predecessors with link type and lag, baseline start and finish, total float, critical flag, owner, and the source tool and field each value came from, so conversions (calendar days versus working days, date time zones) are traceable.
- **Styling:** show the baseline as a thin bar or marker beneath the current bar; distinguish critical-path tasks by colour and by a pattern or label (not colour alone); show the data date as a vertical line; mark milestones as a distinct shape.
- **Frozen grid:** keep the task identifier and name columns fixed while the timeline scrolls, so a row can always be read.
- **Accessibility:** provide the same information as a table for screen reader users and for export.
- **Tests:** treat chart generation as code - test date arithmetic (calendars, time zones, daylight-saving changes), baseline versus forecast rendering and critical-path flags with fixtures; see `testing-engineering` for test design and visual-regression evidence.
