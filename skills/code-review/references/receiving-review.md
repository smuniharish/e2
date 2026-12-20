# Receiving review

The author's goal is the best change, not winning the thread. Every comment is a hypothesis about the code that should be evaluated on technical merit.

## 1. Before requesting review
- Self-review the full diff as if you were the reviewer; remove debug output, unrelated edits and commented-out code.
- Run formatter, linter and the project's full test command; include evidence (CI link or command and result).
- Keep the change to one self-contained purpose. Split formatting and refactoring into earlier changes; stack dependent changes so you can keep working while the first is reviewed.
- Write a description with: summary line, why, what changed, what is deliberately excluded, testing performed, risk and rollback, and anything you want specific eyes on.
- Choose reviewers who own the affected code plus specialists for risky areas (security, database, infrastructure). Say which parts each should focus on.
- For large or contentious designs, get design agreement before writing the full change.

## 2. Processing feedback
1. Read all comments before replying or changing anything.
2. Restate each requested change in your own words. If you cannot, ask.
3. If any item is unclear, ask about it before implementing any of the related items; partial understanding of linked comments produces wrong fixes.
4. Verify each claim against the codebase: does the scenario actually occur, does the suggested API exist, does the suggestion break other callers or platforms, was there a reason for the current approach (check history and tests)?
5. Classify: correct and in scope; correct but out of scope (track it); incorrect for this context; preference.
6. Implement in order: blocking (correctness, security) first, then simple fixes, then larger restructurings. Test after each item.
7. Reply to every thread with what changed or why not.

## 3. When to push back
Push back, with evidence, when a suggestion:
- breaks existing behaviour or a compatibility promise;
- is based on missing context (explain the context, and consider adding a code comment so future readers have it too);
- adds features or generality nothing uses;
- is incorrect for this language version, framework or platform;
- conflicts with an agreed design decision or the spec.

How: state the technical reason, point to the code, test or documentation that supports it, and propose an alternative if one exists. Questions often work better than assertions: "If we move validation to the controller, the batch importer path would skip it; should it live in the service instead?"

## 4. When the reviewer is right
- Make the change and say what you did: "Fixed: added idempotency key to retry (payments/retry.py:40) and test_timeout_then_success."
- If you initially pushed back and were wrong, say so briefly and factually and move on.
- If a reviewer asked a question because code was unclear, prefer making the code clearer (rename, extract, simplify) over explaining in the thread; add a comment only when the reason cannot be expressed in code.

## 5. Resolving disagreement
1. Check facts first: run the test, measure, read the spec. Data beats opinion.
2. Restate the other position fairly to confirm you understand it.
3. Apply the project's style guide and established conventions; where they are silent, consistency with surrounding code; where that is silent, the author's choice is acceptable if it is sound.
4. Keep the discussion about code health and users, not about who is right.
5. If still stuck after a short exchange, move to a synchronous conversation, then record the outcome in the thread.
6. If unresolved, escalate to the code owner or tech lead, or record an engineering decision; do not let a change sit indefinitely.
7. Do not merge around an unresolved blocking comment.

## 6. "Clean it up later"
Complexity introduced by your change should be fixed in this change. Problems your change merely exposes can be deferred only with a tracked item assigned to you (and optionally a code comment referencing it). Untracked promises tend not to happen.

## 7. Response templates
```text
Done: <what changed> (<file:line>). Added <test name>.
```
```text
Not changing: <reason with evidence>. <Alternative or question>. Happy to discuss if you see a case I missed.
```
```text
Clarifying before I change anything: do you mean <interpretation A> or <interpretation B>? Items 3 and 5 depend on the answer.
```
```text
Out of scope for this change; tracked as <ID> assigned to me.
```
```text
Verified and you were right: <short reason>. Fixed in <commit>.
```

## 8. Anti-patterns
- Performative agreement followed by unverified edits.
- Implementing every suggestion blindly, including ones that break other callers.
- Arguing style already settled by the formatter or style guide.
- Batching all fixes without re-running tests, then discovering which one broke something.
- Force-pushing over history mid-review without saying what changed, making re-review hard.
- Resolving threads without replying.
