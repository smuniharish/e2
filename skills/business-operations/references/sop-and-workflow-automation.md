# SOPs and workflow automation

Use when writing or testing standard operating procedures, or designing automated approval and case workflows. The SOP template itself is in [Operating cadence and control](operating-cadence-and-control.md) section 4.

## 1. Writing and testing an SOP
1. **Scope the task**: one procedure per task a single role performs end to end; link to the process model for hand-offs.
2. **Observe the work**: watch an experienced performer do it, note the real steps, tools, checks and variations, and ask why each step exists.
3. **Draft**: numbered, verb-first steps, one action each, with expected results, decision rules and the records kept. Put warnings and cautions immediately before the step they apply to. Use the words on the screen or equipment.
4. **Technical review**: a subject-matter expert checks accuracy, and the control owner checks embedded controls.
5. **Test with a new performer**: someone qualified for the role but unfamiliar with this procedure carries it out using only the draft, while the author watches without helping. Record every hesitation, question, error and deviation, then revise and repeat until the performer completes it correctly.
6. **Approve and release**: the process owner approves; record version, effective date and training needed; withdraw superseded copies.
7. **Review**: on a fixed cycle (for example yearly) and whenever the process, system, regulation or an incident changes it.

- **Should:** Do not approve an SOP for critical or controlled work until a performer who did not write it has carried it out successfully from the document alone.

## 2. Approval routing patterns
| Pattern | Use when | Watch for |
|---|---|---|
| Sequential | Each approver needs the previous approver's decision (for example budget holder then finance) | Cycle time is the sum of waits; put the most likely rejector first |
| Parallel (all must approve) | Independent reviews of different aspects (legal, security, finance) | Conflicting conditions; define who reconciles them |
| Parallel (first or quorum) | Any one of a pool, or k of n, is enough | Record which approver acted; avoid rubber-stamping by pool members |
| Threshold routing | Authority depends on amount, risk or category | Thresholds come from the delegation-of-authority policy, not the workflow designer; split requests to stay under a limit must be detected |
| Delegation | Approver is absent | Time-bound delegation to someone with equal or higher authority; log who acted on whose behalf; no self-approval through delegation |

Rules:
- **Should:** Enforce segregation of duties in the workflow: the requester cannot approve their own request, directly or via a delegate.
- **Should:** Record every decision with approver identity, time, version of the request approved and any conditions; a material edit after approval sends the request back for re-approval.

## 3. SLA timers and escalation
- Define each timer by start event, pause conditions (for example waiting for the requester), stop event and calendar (business hours, holidays, time zone).
- Use a small ladder: reminder to the assignee at about half the target, escalation to the team lead at the target, escalation to the manager only for material breaches. Each level has a named owner and an expected action.
- Limit notification fatigue: send at most one reminder per level; batch low-priority reminders into a daily digest; suppress reminders while an item is paused; track the ratio of escalations that lead to action, and retune timers whose escalations are routinely ignored. An escalation that nobody acts on trains people to ignore all of them.
- Report SLA attainment with the distribution of completion times, not only the percentage met.

## 4. Rules, configuration or code
| Keep as configuration or business rules when | Move to code when |
|---|---|
| Business owners change the logic often (thresholds, routing tables, reference lists) | Logic needs loops, complex data transformation or external calls with error handling |
| Logic is a decision table that can be read and tested by the owner | Performance, transactions or concurrency matter |
| Changes need a business approval rather than a software release | The same logic is reused across systems and needs unit tests and versioned APIs |
| Auditors need to read the rule | The low-code tool's limits force workarounds that hide behaviour |

Whatever the choice, rules and workflow definitions are versioned, tested and changed through the same controlled change process as code, with an owner for each.

## 5. Changing a workflow that has running instances
1. Inventory running instances by definition version and current step.
2. Classify the change: additive and compatible (new optional step after current positions), or breaking (removed or renamed steps, changed data, changed order).
3. Choose a strategy per instance group:
   - Let existing instances finish on the old version and start new ones on the new version (the default; keep the old version deployed until drained).
   - Migrate instances to the new version with an explicit mapping from old steps to new ones, tested on a copy first.
   - For code-defined durable workflows, branch on a recorded version marker so replay of existing histories stays deterministic.
   - Cancel and restart, only with the business owner's agreement and a record of what was lost.
4. Test with representative in-flight instances, including ones waiting on timers and human tasks.
5. Monitor both versions after release; retire the old definition only when no instances remain.

## 6. Multi-entity approval matrices
For groups with several legal entities, regions or business units:
- Build one matrix with rows for transaction type and amount band and columns for entity, giving the approver role (not a named person) at each cell; derive it from each entity's board-approved delegation of authority.
- Convert amounts to a single reporting currency at a stated rate for threshold tests, and record the rate used.
- Intercompany transactions need approval from both sides at the level each entity's policy requires.
- Local legal requirements (for example statutory signatories or works-council consultation) override the group default for that entity; mark them in the matrix.
- Review the matrix when entities, roles or thresholds change and at least yearly; test a sample of approvals against it as a control.
