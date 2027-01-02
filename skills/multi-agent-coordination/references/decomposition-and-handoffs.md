# Decomposition, ownership and handoffs

Practical procedures for splitting work across agents or contributors, keeping their edits from colliding, specifying what each must return, and verifying what comes back before it is integrated.

## 1. Should this be parallel at all?

Answer each question; any "no" in the first three is a strong reason to stay with one agent or a sequential plan.

| Question | Parallelise if | Stay sequential if |
| --- | --- | --- |
| Are the workstreams independent? | Each can be understood and completed without the others' results | Fixing one may change or fix the others; root cause unknown |
| Is there shared mutable state? | Disjoint files, resources, environments | Same files, same database, same test environment or port |
| Are interfaces agreed? | Contracts fixed before work starts | Interfaces are still being designed |
| Is each workstream substantial? | Hours of work or deep specialist context | Minutes of work; coordination cost exceeds the work |
| Can outputs be verified independently? | Clear acceptance tests per workstream | Only an end-to-end judgement can tell |

Do not parallelise exploratory debugging where the failure is not yet understood; investigate together first, then split once independent causes are identified.

## 2. Decomposition methods
- **By component or bounded context**: one owner per module or service with a stable interface. Best for implementation.
- **By discipline**: implementation, security review, test design, documentation. Best when independent expertise or assurance is the goal.
- **By question**: separate research questions answered from disjoint sources. Best for investigations.
- **By failure domain**: one agent per independent failing test file or subsystem once causes are known to differ.
- Avoid splitting by arbitrary file count or token budget; it produces incoherent design and overlapping edits.

Size check: each work package should have one objective, a short list of owned files or resources, and acceptance criteria that fit in a few lines.

## 3. Ownership boundaries
- Assign every file, directory, schema, configuration key and shared resource to exactly one owner for the duration of the parallel phase.
- Shared files (lockfiles, central registries, changelogs, shared configuration, generated indexes) belong to the integrator; contributors return proposed fragments or patches instead of editing them.
- Freeze shared interfaces before parallel work; changes to a frozen interface go through the integrator, who notifies all affected contributors.
- Use isolated workspaces where possible (separate branches or worktrees, separate test databases, distinct ports) so concurrent runs do not interfere.
- Prohibit state-changing version control operations by contributors when the integrator owns the branch (no commit, rebase, reset or stash on the shared working tree unless the contract allows it).

Ownership table example:

| Package | Owner | Owns (may edit) | Must not edit | Returns |
| --- | --- | --- | --- | --- |
| WP1 API handler | Agent A | src/api/orders/* | src/shared/*, lockfile | Patch, tests run, notes |
| WP2 Storage layer | Agent B | src/store/orders/* | src/api/*, migrations of other tables | Patch, migration, tests run |
| WP3 Security review | Agent C | Nothing (read-only) | All source | Findings list with severity and evidence |
| Integration | Lead | Shared files, final merge | - | Combined diff, full test run, report |

## 4. Task contract (handoff into the contributor)
A complete contract lets the contributor succeed without the lead's conversation history:

```text
Objective: one sentence outcome.
Context: relevant requirements, architecture notes, error messages, file paths, constraints.
Instructions to read: repository rules and specific skill files.
In scope / out of scope: explicit lists.
Owned files and resources: exact paths; everything else is read-only.
Interfaces: signatures or schemas that must be honoured.
Constraints: do not change X; no new dependencies without approval; no network; budget.
Acceptance criteria: observable checks, including tests to run and expected results.
Return format: see handoff report below.
Stop and report if: ambiguity changes scope, a required change is outside owned files, a check cannot run.
```

Weak contracts produce predictable failures: too broad ("fix everything") leads to sprawling changes; missing context leads to wrong assumptions; missing constraints lead to unrelated refactoring; vague return format makes verification impossible.

## 5. Handoff report (contributor back to the lead)

```text
Status: completed | partial | blocked
Files changed: list with one-line purpose each
Files inspected: list
Decisions and assumptions: list, flagged where they affect other packages
Checks run: exact commands and outcomes (pass/fail counts, exit codes)
Checks not run and why:
Known issues and risks:
Interface or contract deviations:
Integration notes for the lead:
```

A report is a claim, not evidence. The lead treats it as untrusted until verified.

## 6. Verifying subagent output
1. **Inspect the actual diff** for each package: confirm the changed files match the claimed list and stay within owned paths; look for unrelated edits, deleted tests, weakened assertions, disabled checks and placeholder code.
2. **Re-run the claimed checks** yourself where feasible, fresh, and read the full output; do not rely on "tests pass" statements.
3. **Check for conflicts** between packages: same symbols edited differently, duplicated helpers, inconsistent error semantics, divergent assumptions about shared data.
4. **Run integrated verification**: full build, full test suite, contract tests and any security or performance checks on the combined change.
5. **Spot-check reasoning** on the riskiest change: read the code path end to end; agents can make systematic errors that their own tests do not catch.
6. **Disposition findings** from review packages: accepted and fixed, accepted as risk with owner, or rejected with reason.
7. **Report truthfully**: which agents actually ran, which work was verified by whom, and which checks were not possible.

Recovery: integrate packages one at a time onto a recorded baseline. If integrated verification fails, return to the last verified baseline and re-apply packages singly to isolate the cause; return a failing package to its owner with the failing evidence rather than patching it silently. If a contributor acted outside its contract (edited unowned files, ran a privileged action), discard that output, record the deviation and, for external effects, follow the owning system's incident or rollback process.

### Review and fix loop
For agent-driven execution of a planned sequence of tasks, run each task through the same loop:

1. The lead issues the task contract (section 4) to an implementer working in an isolated branch, worktree or sandbox.
2. The implementer returns a handoff report (section 5) and its diff.
3. A reviewer who did not write the change, given the contract, the diff and the acceptance criteria but not the implementer's reasoning, checks the diff in isolation: first that it does what the contract asks and nothing else, then code quality, tests and risks. Findings are classified as blocking or non-blocking with file and line.
4. Blocking findings go back to the implementer as a new, specific contract; the reviewer checks the fix against the original findings.
5. Cap the loop (for example three rounds). If blocking findings remain, stop and escalate to the lead or the user with the open findings rather than lowering the bar.
6. The lead runs the section 6 checks and integrates only reviewed, passing changes.

### Progress record
Keep a progress record outside any agent's context so work survives interruption and a fresh lead can resume:

```text
Plan: link or id, baseline commit
Task id | contract link | owner | status (pending, in progress, in review, fixing, done, blocked) | branch or commit | review round | checks run and result | open findings | last update
Decisions made during execution, with reason
Next action
```

Update it at every state change. On resume, trust only what the record and the repository show: re-run checks for tasks marked done since the last verified baseline, and restart in-progress tasks from their contract.

## 7. When not to parallelise
- The task is small or a single coherent change; one agent finishes faster than the coordination overhead.
- Failures are related or the root cause is unknown.
- Work requires understanding the whole system state at once (cross-cutting refactor, architectural decision).
- Contributors would edit the same files or share an environment that cannot be isolated.
- Interfaces are undecided; parallel implementation would bake in incompatible assumptions.
- The environment cannot launch independent agents; simulate roles sequentially and say so rather than claiming parallel execution.
- Independent review is required but the only available reviewer shares the implementer's context and blind spots; seek a genuinely different reviewer or disclose the limitation.

## 8. Integration checklist
- [ ] Each package had a complete contract with owned paths and acceptance criteria.
- [ ] No two contributors edited the same file; shared files changed only by the integrator.
- [ ] Every diff inspected against the handoff report.
- [ ] Claimed checks re-run; integrated build and tests run on the combined change.
- [ ] Conflicting assumptions resolved and recorded.
- [ ] Final report distinguishes delegated, executed, verified and independently reviewed work.
