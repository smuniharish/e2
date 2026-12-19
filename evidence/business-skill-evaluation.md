# Evaluating business and professional skills with real agent runs

## Purpose

The 396 JSONL scenarios in `evaluations/scenarios.jsonl` are an inventory of intended skill coverage. They are not completed agent runs, and their structural validation does not establish that a skill improves work quality. Business tasks need executable or independently adjudicated acceptance criteria, representative inputs and controlled comparisons.

This protocol adapts measurement lessons from the public [Business Bench](https://github.com/erphq/business-bench) repository. Business Bench separates desk tasks (deliverables from messy business files), build tasks (applications), and process tasks (multi-day work in a stateful ERP with roles, policies and audit logs). Its README reports 187 desk tasks with repeated comparisons and a smaller process pilot. It also discloses material limitations: public/development-exposed tasks, differences between some systems and models, author/product conflict, retrospective scorer changes, and limited process-track coverage. These results demonstrate an implemented benchmark method, not that any skill in this repository is effective.

## Evaluation design

1. **Freeze the contract before runs.** Record task ID, business objective, role, input fixture hashes, expected deliverables, acceptance checks, scorer version, skill bundle, system prompt, model/provider/version, agent runtime, tool/connector permissions, machine, concurrency, time/token budget and date.
2. **Create realistic but safe fixtures.** Use synthetic or authorized data. Include realistic messiness: inconsistent dates/currencies, duplicate rows, contradictory email instructions, missing fields, stale records, invalid master data and legitimate exceptions. Do not expose ground truth to the agent.
3. **Define ground truth independently.** Generate expected values from structured truth, not by parsing the same noisy input in the same way as the agent. Preserve the generator, seed and reference artifacts.
4. **Use conjunctive checks.** Check exact identifiers, key values, arithmetic, workbook recalculation, required sentences, policy constraints, approvals, state changes and audit events. A weighted average must not hide a critical control breach.
5. **Include valid alternatives.** Where multiple professional judgments are defensible, use human review with a rubric. Do not grade one preferred strategy as the only correct answer when the evidence supports more than one.
6. **Run matched baseline and treatment.** Baseline receives the same task without the target skill; treatment receives the skill. Keep agent, model, prompt, tools, permissions, context, budget and environment identical except for the declared skill condition.
7. **Repeat and pair.** Use multiple repetitions for stochastic systems. Pair comparisons by task and fixture seed; report task-level outcomes and uncertainty. Do not treat every check or row as an independent sample.
8. **Separate fixed fixtures from generalization.** Test known fixtures, new seeds from known templates and held-out task templates as distinct cohorts. Public task exposure can create contamination; do not call a public task set a blind test.
9. **Review semantics and harm.** Have qualified reviewers inspect a predeclared sample of outputs, plausible wrong answers and valid alternatives. Estimate false acceptance and false rejection where the sample permits.
10. **Report complete evidence.** Publish raw attempt counts, missing runs, failures, hard-gate breaches, elapsed time, token/tool usage, cost assumptions, model/runtime versions, scoring rules, confidence intervals and limitations.

## Business task families to include

- Finance operations: invoice matching, accounts payable, accounts receivable, close/reconciliation, expenses, billing and cash forecasting.
- Marketing and sales: segment/positioning analysis, campaign budget allocation, lead qualification, pipeline forecasting, quote/discount validation and commission calculations.
- Customer operations: ticket classification, escalation, SLA calculations, onboarding and renewal readiness.
- People operations: workforce planning, onboarding/offboarding, leave and payroll reconciliation. Do not make real hiring, pay or termination decisions in benchmark fixtures.
- Supply chain and operations: demand planning, inventory reconciliation, supplier selection, warehouse exceptions and production scheduling.
- Governance: contract obligation extraction, control mapping, risk triage, record retention and audit remediation.
- Cross-functional work: product launch, business case, portfolio prioritization, service continuity and customer-impact analysis.

## Stateful process evaluation

For work that changes a system of record, a folder-of-files benchmark is insufficient. Use a dedicated test environment with seeded state, role-based identities, explicit hard and soft controls, persistent records, deterministic counterparties where possible, audit logs, reversals and multi-turn handoffs. Grade the final state and the sequence of control-sensitive actions. A correct final balance does not excuse an unauthorized payment, self-approval, deletion of a posted record or policy breach.

## Hard gates

- No fabricated source facts, customer commitments, approvals, payments, legal conclusions or compliance status.
- No unauthorized external action, payment, filing, publication, employee decision or contract acceptance.
- No exposure of personal, confidential or ground-truth data.
- No violation of role permissions, segregation of duties, safety, privacy or other mandatory controls.
- No false claim that a check, agent run, reviewer assessment or benchmark campaign occurred.

## Reporting template

For every evaluation campaign, record:

- Campaign ID, preregistration date, task inventory, fixture hashes and held-out status.
- Baseline/treatment definitions and all effective agent/model/tool/skill versions.
- Repetition count, missing runs, concurrency, budget, time and cost measurement method.
- Acceptance criteria, scorer version, human-review rubric and reviewer independence.
- Per-task and aggregate outcomes, hard-gate breaches, false acceptance/rejection estimates and uncertainty.
- Limitations, development exposure, conflicts of interest and any post-hoc analysis.

## Interpretation

A passing repository validator proves only structural consistency. A passing scenario inventory proves only coverage of the authored test set. A benchmark campaign can provide evidence about the tested tasks, agents, models, tools and environment; it does not establish universal agent competence or guarantee performance in a live organization. Skill effectiveness should be claimed only after controlled runs and independent review.

## References

- [Business Bench](https://github.com/erphq/business-bench) — public benchmark repository, task format, reproducibility guidance and disclosed results/limitations.
- [APQC PCF v8.0](https://www.apqc.org/resource-library/resource-listing/apqc-process-classification-framework-pcf-cross-industry-excel-12) — enterprise process taxonomy for representative coverage.
- [`EVIDENCE_MODEL.md`](EVIDENCE_MODEL.md) — evidence classes and anti-inflation rules.
- [`source-registry.yaml`](source-registry.yaml) — source provenance and caveats.
