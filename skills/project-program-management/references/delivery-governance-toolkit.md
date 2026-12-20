# Delivery governance toolkit

Templates and checks for initiation, planning, control and closure. Scale each artefact to the size and risk of the work; a small internal project may need one page where a large programme needs a full document set.

## 1. Charter or initiation document outline
1. Background and problem; link to strategy and portfolio decision.
2. Objectives (specific, measurable) and success criteria, including acceptance by users.
3. Benefits, measures, baselines, targets and benefit owners (who realise them after handover).
4. Scope: in scope, out of scope, key deliverables.
5. Constraints, assumptions and dependencies.
6. Delivery approach and rationale.
7. Governance: sponsor, board or steering group, project manager, product owner, assurance, decision rights and tolerances.
8. High-level schedule (milestones) and budget with confidence level.
9. Key risks and opportunities.
10. Stakeholders and engagement approach.
11. Approval and date.

## 2. Delivery approach selection
Score each factor 1 (favours predictive) to 5 (favours iterative); average above about 3.5 suggests iterative, below about 2.5 predictive, in between hybrid. Treat the result as a discussion prompt, not a rule.

| Factor | 1 (predictive) | 5 (iterative) |
|---|---|---|
| Requirements clarity | Stable and well understood | Unclear or expected to change |
| Cost of change late in delivery | Very high (physical, regulated) | Low (software, service) |
| Ability to deliver in increments | Only usable when complete | Useful partial releases possible |
| User and stakeholder availability | Limited | Frequent involvement possible |
| Technology novelty | Familiar | New or uncertain |
| Contract form | Fixed scope, fixed price | Time and materials, capacity-based |

## 3. Schedule health check
| Check | Good practice threshold (adapt to context) |
|---|---|
| Missing logic | Every activity except start and finish has at least one predecessor and one successor |
| Open ends and dangling logic | None; starts driven by predecessors' finishes, finishes driving successors |
| Hard date constraints | Few, each justified (external deadlines, regulatory dates) |
| Leads and lags | Few and documented; prefer modelling a lag as an activity |
| Activity durations | Mostly short enough to measure progress between reporting periods |
| Total float | Very large float is investigated (missing logic); negative float is a forecast overrun |
| Critical path | Continuous from start to finish, made of driving logic, not constraints |
| Resources | Activities resourced; overallocations resolved or explained |
| Status date | All progress updated to the same date; no actual dates in the future, no forecast dates in the past |
| Baseline | Exists and variances are reported against it |

## 4. Risk register fields
ID; cause - event - effect statement ("Because of X, Y may occur, leading to Z"); category; owner; probability; impacts (time, cost, quality, benefits, safety, reputation); proximity; response type (avoid, reduce, transfer, accept, share; for opportunities exploit, enhance, share, accept); actions, owners and dates; residual rating; trigger or early warning indicator; status. Review at a fixed cadence; close risks that have passed; link issues back to the risks that predicted them.

Probability-impact scale example (agree locally): probability 1 very low (under 10 percent) to 5 very high (over 70 percent); impact 1 negligible to 5 severe against stated thresholds (for example cost impact over 10 percent of budget). Ratings rank attention; they are not quantitative risk values.

## 5. Status report
- Overall status against tolerances (on track, at risk, exception) with a one-line reason.
- Progress: deliverables completed this period; earned value or burn-up; milestones achieved and next.
- Forecast: completion date (with confidence) and estimate at completion; change since last report.
- Top risks and issues with owners and decisions needed.
- Changes requested and approved.
- Benefits outlook.
- Decisions and help needed from the sponsor or board.

Status colours are defined by forecast against tolerance, not by mood: for example green within tolerance, amber forecast to breach unless action is taken, red forecast breach requiring a decision above the project manager.

## 6. Change request
Requester and date; description and reason; options considered; impact on scope, schedule (critical path), cost, quality, risk, benefits, other projects and operations; recommendation; decision authority; decision and date; baseline updates made.

Delegation example: project manager may approve changes within tolerance (for example under 2 percent of budget and no critical-path effect); board approves larger changes; portfolio body approves changes affecting benefits or other initiatives.

## 7. Programme artefacts
- **Benefits map**: strategic objective <- benefits <- business changes <- enabling outputs (projects). Each benefit has a measure, baseline, target, owner and timing; dis-benefits are recorded too.
- **Roadmap**: tranches or increments, each delivering a coherent step of capability and benefits; review at tranche ends whether to continue.
- **Dependency register**: from, to, type (deliverable, resource, decision), need-by date, owner, status; critical inter-project dependencies appear on both schedules.
- **Programme risk view**: aggregated risks, shared risks across projects, and risks to benefits.
- **Transition plan**: operational readiness, handover, support, sustainment, linked with change management.

## 8. Iterative delivery control
- Product goal and ordered backlog owned by a product owner; definition of done shared by the team.
- Release burn-up: scope line (including growth) and completed work line; forecast range from the slowest and fastest recent throughput.
- Forecast example: 120 points remaining, recent velocities 18-24 per two-week cycle -> 5 to 7 cycles (120/24 = 5, 120/18 = 6.7, rounded up to 7), that is 10 to 14 weeks.
- Review increments with stakeholders each cycle; retrospectives produce at least one improvement.

## 9. Closure checklist
- Deliverables accepted against criteria by the named authority.
- Handover to operations complete: documentation, training, support model, warranties, known issues.
- Benefits tracking handed to owners with measures and review dates.
- Contracts closed, final payments reconciled, assets returned.
- Resources released and recognised.
- Records archived per retention rules.
- Lessons learned recorded with specific, actionable improvements and shared with the portfolio office.
