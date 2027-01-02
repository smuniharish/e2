---
id: minimum-sufficient-implementation
type: policy
version: 1.0.0
review_status: authored-unreviewed
rules: [ENG-MSI-001, ENG-MSI-002]
---

# Minimum sufficient implementation policy

## Purpose

This policy turns the principle [Minimum sufficient complexity](../minimum-sufficient-complexity.md) into a decision procedure for implementation work. It is enforced by rules `ENG-MSI-001` (decision procedure) and `ENG-MSI-002` (rejection conditions) in [engineering-rules.json](../engineering-rules.json). Both rules are not waivable.

"Minimum" means the least *total* complexity that still meets every requirement. It does not mean the fewest lines, files or dependencies. "Sufficient" means every mandatory requirement is met and evidenced, not assumed.

## Decision order

Apply these steps in order. Do not skip ahead to writing a short solution before the requirements are known.

1. Understand the functional requirements.
2. Understand the non-functional requirements.
3. Identify the applicable engineering principles.
4. Identify security and privacy obligations.
5. Identify regulatory and contractual obligations.
6. Identify correctness and reliability requirements.
7. Identify performance constraints.
8. Determine the minimum architecture and dependencies needed.
9. Generate a simple implementation.
10. Check it against all applicable requirements.
11. Remove unnecessary complexity.
12. Verify that the simplification kept all essential safeguards.
13. Select the simplest implementation that passes all mandatory requirements.

Steps 1-8 establish what "sufficient" means. Steps 9-12 search for "minimum" inside that boundary. Step 13 is a selection, not a rewrite: if no candidate passes every mandatory requirement, none is acceptable, however short.

For trivial changes the procedure can be applied quickly, but it still applies. Record the outcome in the pull request description or decision note: the requirements considered, the options compared, and why the chosen one is the simplest that passes.

## Worked example

Three candidate implementations of the same feature:

| Candidate | Size | Qualities |
| --- | --- | --- |
| A | ~100 lines | Over-abstracted, duplicated logic, extra dependencies |
| B | ~50 lines | Correct, secure, tested |
| C | ~10 lines | Claimed to be correct, secure and tested |

- Reject A: its extra abstractions, duplication and dependencies are not justified by any requirement.
- Prefer C **only if it genuinely satisfies every requirement** B satisfies: same validation, error handling, security controls, observability, contract behaviour and tests of the risky paths. Verify this; do not infer it from brevity.
- Otherwise choose B.

Line count never overrides correctness, security, privacy, reliability, maintainability or testability. A shorter candidate that achieves its size by dropping a safeguard is not simpler; it has moved complexity into future incidents.

## Rejection conditions

Reject a simplification, refactor or "cleanup" if it:

- removes necessary validation;
- removes necessary error handling;
- weakens authentication or authorization;
- introduces vulnerabilities;
- violates privacy obligations;
- breaks concurrency correctness;
- causes resource leaks;
- breaks public API contracts;
- reduces necessary observability (logs, metrics, traces, audit records);
- obscures important business logic;
- violates testing requirements;
- introduces hidden dependencies (implicit globals, environment reads, undeclared services);
- sacrifices reliability for brevity.

Any one condition is sufficient to reject. Where the trade-off involves security, privacy or legal obligations, escalate to the accountable owner rather than deciding alone.

## Abstractions and patterns

Do not add abstractions, interfaces, layers or design patterns to demonstrate SOLID, design-pattern knowledge or architectural style. Each one must hide real complexity, serve an evidenced second use, provide a required test seam or meet a stated extension requirement. The same test applies in reverse: do not remove an abstraction that is doing one of these jobs just to reduce size.

## Verification

- Review: the reviewer checks the decision record against the 13 steps and walks the rejection conditions against the diff.
- Tests: tests for the retained safeguards (validation, error paths, authorization, concurrency, resource release) pass after the simplification.
- Evidence: performance claims use measurements; correctness claims use tests or analysis. Do not claim a requirement is met without evidence.

## Related

- Principle: [Minimum sufficient complexity](../minimum-sufficient-complexity.md)
- Rules: `ENG-MSI-001`, `ENG-MSI-002`, and design rules `ENG-DP-007` (KISS without dropping safeguards), `ENG-DP-008` (YAGNI), `ENG-CC-014` (no excessive abstraction) in [engineering-rules.json](../engineering-rules.json)
- Skills: `simplicity-engineering`, `engineering-foundations`, `code-review`
