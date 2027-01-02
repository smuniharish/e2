# Professional and engineering principles

These principles are cross-cutting decision aids. They are not all formal standards and should be applied in context.

Every page follows the same structure, sections A to N:

| Section | Content |
|---|---|
| A–D | Statement, intent, scope and rationale |
| E | Procedure: numbered steps, escalation triggers, what to record |
| F | Decision criteria |
| G | Six worked examples |
| H | Counterexamples and legitimate exceptions |
| I | Failure modes with detection, impact and recovery |
| J | Review questions with evidence required and accept/reject rules |
| K | Limitations |
| L | Relationships and precedence with other principles |
| M | Skills, workflows, claims and scenarios that apply it |
| N | Registered sources, separated from E2's own recommendations |

[`index.json`](index.json) is the governance record for each principle: owner role, version, review date, change history, linked skills and workflows, conflicts with a stated precedence and rationale, claims, sources and scenario ids. Scenarios that test application, conflict resolution and misapplication live in [`../evaluations/principle-scenarios.jsonl`](../evaluations/principle-scenarios.jsonl).

`e2 validate principles` enforces the section structure, the minimum depth of each section, resolving links, registered sources, governance consistency, scenario coverage and the absence of sentences copied between principles. It cannot judge whether the advice is right; no principle has yet been reviewed by an independent domain expert.

- [Correctness before optimization](correctness-before-optimization.md)
- [Minimum sufficient complexity](minimum-sufficient-complexity.md)
- [Evidence over intuition](evidence-over-intuition.md)
- [Measure before optimizing](measure-before-optimizing.md)
- [Security at trust boundaries](security-at-trust-boundaries.md)
- [Least privilege](least-privilege.md)
- [Failures are normal](failures-are-normal.md)
- [Explicit contracts](explicit-contracts.md)
- [Context before change](context-before-change.md)
- [Prefer reversible decisions under uncertainty](reversible-decisions.md)
- [Privacy by minimization](privacy-by-minimization.md)
- [Test risk, not lines](test-risk-not-lines.md)
- [Operability is part of design](operability-is-part-of-design.md)
- [No unearned claims](no-unearned-claims.md)
- [Quality attributes can conflict](quality-attributes-conflict.md)

## Business and organizational principles

- [Customer outcomes over activity](customer-outcomes-over-activity.md)
- [Outcomes over output](outcomes-over-output.md)
- [Unit economics before scale](unit-economics-before-scale.md)
- [Understand the process before automating it](process-understanding-before-automation.md)
- [Accountability at handoffs](accountability-at-handoffs.md)
- [Evidence before claims](evidence-before-claims.md)
- [Incentives shape behavior](incentives-shape-behavior.md)
- [Human oversight for high-impact decisions](human-oversight-for-high-impact.md)
- [Metrics need definitions](metrics-need-definitions.md)
- [Strategy requires tradeoffs](strategy-requires-tradeoffs.md)
- [Stakeholder impact is system impact](stakeholder-impact-is-system-impact.md)

## How to apply

1. Identify which principles are relevant to the task and its risk.
2. Identify hard constraints separately from preferences.
3. Resolve conflicts through explicit tradeoff analysis.
4. Verify the selected approach; do not treat a principle as proof of quality.

