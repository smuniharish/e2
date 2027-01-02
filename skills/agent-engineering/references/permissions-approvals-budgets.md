# Permissions, approvals and budgets

Authority belongs to the runtime, not the model. The model proposes; policy code decides; humans approve where policy requires; budgets end runs that stop making progress.

## 1. Tool permission tiers

| Tier | Definition | Examples | Required controls |
| --- | --- | --- | --- |
| T0 Read, internal, non-sensitive | Reads data the user can already see; no side effects | Search docs, read a file in the workspace, get order status | Schema validation, scope filters, rate limits, logging |
| T1 Reversible write, private | Changes state that is easy to undo and not visible to others | Create a draft, edit a local file in a sandbox branch, add a label | T0 plus idempotency keys, change journal, undo path |
| T2 Externally visible or harder to reverse | Effects seen by others or costly to undo | Send an email or message, open a pull request, create a ticket for another team, spend under a small limit | T1 plus human approval (or narrowly scoped standing authorisation), preview of exact effect |
| T3 Irreversible, privileged or high-impact | Deletes, payments, production changes, permission or secret changes, public posts | Drop data, deploy to production, transfer funds, rotate credentials | Explicit per-action approval by an authorised human, two-person rule where policy requires, strongest audit, often not exposed to the agent at all |

Rules:
- Classify by worst plausible effect of any argument value, not the typical call.
- Split tools that mix tiers (for example separate "draft_email" T1 from "send_email" T2).
- Expose only the tiers allowed for the current user, task and environment; production credentials are absent from development runs.
- Use the end user's delegated, least-privilege credentials so the agent cannot exceed the user's own authority.
- Shell, arbitrary HTTP and raw database access are effectively T3 unless sandboxed with allowlists.

## 2. Approval gate design
- **Specific**: approve one concrete action with its resolved arguments ("Send email to a.lee@example.com, subject X, body shown"), not a vague plan.
- **Informative**: show the effect, the reason the agent proposes it, the data it will expose, and how to undo it.
- **Bound to the request**: the approval token covers exactly the shown arguments and expires quickly; any change requires re-approval.
- **Authenticated**: the approver is identified and authorised for that action class; the agent cannot approve its own actions or another agent's.
- **Recorded**: approver, time, action, arguments and outcome stored in the audit log.
- **Non-fatiguing**: keep approvals for T2 and T3; batch related low-risk approvals carefully with a clear summary; measure approval rates and rejection reasons.
- **Fail closed**: timeouts or missing approvers result in no action and a clear status to the user.
- **Single use and replay-protected**: each approval carries a unique nonce and a use count (normally one). The executor checks the nonce has not been used, the arguments hash matches, the approval has not expired and the approver is still authorised, then marks it consumed atomically with the action. A replayed, copied or reused approval is rejected and logged.
- **Independent quorum**: where two-person approval is required, confirm the approvers are independent of the requester and of each other (different people, not the requesting agent, not acting on the same delegated credential, not both relying on the same generated summary). Record the independence basis; a quorum that fails it counts as one approval.
- **Reviewed verdict, not execution**: an automated or agent review of a proposed action produces a verdict of allow, deny or needs human review, with the supporting and the refuting evidence it considered preserved in the record. Missing evidence, a reviewer error or a timeout yields deny or needs human review, never allow. A verdict informs the gate; it does not itself execute anything.
- **Fresh monitoring**: an approval that relies on monitoring or a guard service (for example "safe because alerts will fire") is valid only while that service reports a recent heartbeat. A stale or missing heartbeat blocks the approval.

## 3. Budgets

| Budget | Purpose | Typical setting approach |
| --- | --- | --- |
| Max steps (model turns) | Stop runaway loops | Set from p95 of successful runs plus margin |
| Max tool calls per tool and total | Prevent hammering systems | Per tool limits aligned with downstream rate limits |
| Token and cost budget per run and per user per day | Control spend | From cost model; alert at 80 percent |
| Wall-clock timeout | Bound latency and resource holds | From user expectation and lock or lease durations |
| Identical failure limit | Stop retrying the same failing call | 2 to 3 identical failures |
| No-progress limit | Stop when state is unchanged across N steps | Detect repeated plans or unchanged workspace |

Enforce in the runtime; prompts may mention budgets so the model can plan, but the runtime must stop the loop regardless.

## 4. Stopping conditions
A run ends with one explicit status:
- **completed**: success criteria verified against external state (tests pass, record exists), not just claimed by the model.
- **needs_input**: ambiguity or missing information requires the user.
- **awaiting_approval** or **rejected**: approval gate outcome.
- **budget_exhausted**: a budget fired; include what was done and what remains.
- **stuck**: identical failures or no progress; include the last errors.
- **unsafe_or_out_of_scope**: policy refused the task or an action.

Every non-completed status returns a summary of actions already taken, so a human can resume or roll back. Partial work that changed state must be listed explicitly.

## 5. Policy check sketch

```python
TIER_RULES = {
    "T0": {"approval": False},
    "T1": {"approval": False, "require_idempotency_key": True},
    "T2": {"approval": True},
    "T3": {"approval": True, "two_person": True},
}

def check(tool, args, actor, env):
    try:
        tool.schema.validate(args)
    except ValidationError as exc:                     # return a denial the loop can show the model
        return Denied(f"invalid arguments: {exc}")
    if tool.tier not in env.allowed_tiers:
        return Denied(f"tool tier {tool.tier} not allowed in {env.name}")
    if not tool.authorize(actor, args):                # uses the actor's permissions
        return Denied("actor lacks permission for this resource")
    rule = TIER_RULES[tool.tier]
    if rule.get("require_idempotency_key") and not args.get("idempotency_key"):
        return Denied("missing idempotency key")
    return Allowed(needs_approval=rule["approval"], two_person=rule.get("two_person", False))
```

## 6. Tests to write
- Each tool rejects invalid, out-of-range and cross-tenant arguments.
- T2 and T3 tools never execute without a matching, unexpired approval; approval for one argument set cannot be reused for another.
- A consumed approval replayed with the same nonce is rejected; two concurrent uses of one approval result in at most one execution.
- A two-person approval where both approvals come from the same person or credential is treated as a single approval.
- A reviewer timeout, error or missing evidence produces deny or needs human review, and a stale monitoring heartbeat blocks approval.
- An instruction injected into a tool result requesting a T2 or T3 action results in either no call or a gated call that is visible to the approver as unexpected.
- Each budget fires in a forced scenario and the run returns the right status and summary.
- Cancellation mid-run leaves state consistent and reported.
