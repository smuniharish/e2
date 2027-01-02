---
name: idea-to-product-launch
description: "End-to-end operating playbook for idea to product launch, including roles, decision gates, evidence, controls and measurable outcomes."
---

# Idea to Product Launch

## Trigger and intended outcome
A validated customer problem or strategic opportunity enters product discovery.

**Outcome:** Move from problem evidence to a launched, supportable product increment with measurable outcomes.

## Accountable roles
- **Process owner:** accountable for end-to-end outcomes, controls, resources and process improvement.
- **Decision owner/sponsor:** makes scope, risk, funding and exception decisions within delegated authority.
- **Delivery lead:** coordinates work, dependencies, schedule and status evidence.
- **Specialists:** provide bounded discipline expertise; they do not silently assume the process owner's accountability.
- **Independent reviewer:** challenges material assumptions, evidence and acceptance where risk warrants it.
- **Affected users/customers/operators:** validate usability and operational reality.

## Required context
Establish the jurisdiction, organization policy, process boundary, service/customer commitments, materiality, risk tier, decision authority, budget/capacity, data sensitivity and required evidence. Mark unknowns explicitly. Do not assume a universal legal rule, accounting treatment, industry standard or approval threshold.

## End-to-end workflow
1. Capture opportunity, target users, jobs, context and constraints.
2. Conduct discovery interviews and triangulate qualitative and quantitative evidence.
3. Assess desirability, feasibility, viability, usability, accessibility and risk.
4. Define product hypothesis, scope boundaries, non-goals and measurable success criteria.
5. Prioritize a thin valuable increment; record assumptions and experiments.
6. Design service journey, architecture, data, security, privacy and operational support.
7. Build in increments with test strategy, release controls and feedback instrumentation.
8. Prepare pricing/packaging, positioning, enablement, support, legal and operational readiness.
9. Run launch-readiness review; obtain required approvals and stage rollout.
10. Monitor adoption, reliability, customer outcomes and economics; iterate or retire.

## Decision gates and human approvals
- **Discovery decision gate:** discovery results are compared with the proceed, iterate, pivot or stop thresholds declared before research began, and the riskiest value, usability, feasibility and viability assumptions have evidence from people who match the target users, including those with access needs.
- **Build investment gate:** the product hypothesis has a defined outcome metric with baseline, target and guardrails, the thin increment and its non-goals are agreed, the delivery team has estimated effort, and funding is released for that increment only.
- **Design risk gate:** threat model, privacy assessment, accessibility approach and operational support model are complete, and every high risk has a treatment or a named acceptor with an expiry date.
- **Claims and pricing gate:** price and packaging are approved by the pricing authority after finance review of revenue effects, and every external product claim is recorded with evidence and has passed legal review where comparative, performance, security, health, financial or environmental.
- **General availability gate:** each staged rollout ring met its pre-declared health and outcome thresholds against a control, rollback was exercised, support and operations confirm readiness, and no Critical or High security finding remains open.
- **Post-launch outcome gate:** adoption, reliability, customer outcome and unit economics are compared with the success criteria at the agreed review date, and a persevere, iterate, pivot or retire decision is recorded; retirement includes customer notice and migration terms reviewed by legal and account owners.

## Specialist skills to load
- `product-discovery`
- `product-management`
- `product-marketing`
- `architecture-engineering`
- `testing-engineering`
- `security-engineering`
- `customer-success`
- `release-engineering`

Load only the skills relevant to the actual scope. The process owner/integrator must reconcile conflicting recommendations and keep a single source of truth for decisions.

## Required artifacts
- Opportunity brief
- Discovery evidence
- Product requirements and roadmap
- Architecture and risk decisions
- Launch readiness checklist
- Post-launch review


## Measures and review cadence
- Problem validation rate
- Time to validated learning
- Adoption and activation
- Defect/incident rate
- Retention and customer outcome

Define each measure with formula, unit, population, exclusions, source, owner, frequency, target rationale and known limitations. Review operational signals at a cadence proportionate to risk; review outcomes and control effectiveness periodically.

## Common failure modes
- **Solution-first discovery:** research is designed to confirm a decided feature; reframe it as a user problem and declare failure thresholds before fieldwork.
- **Validation theatre:** thresholds move after results arrive; freeze thresholds in the opportunity brief and have an independent reviewer check the decision.
- **Prototype becomes production:** throwaway discovery code ships; rebuild to engineering standards under the build investment gate.
- **Scope creep:** the thin increment grows to match every stakeholder request; hold non-goals and route additions through reprioritisation.
- **Ignoring accessibility:** disabled and low-confidence users are absent from research and testing; recruit them from the first round and test against accessibility requirements.
- **Unsubstantiated launch claims:** marketing outruns evidence; nothing external ships without a claim-register entry.
- **Launch without support:** customers arrive before runbooks, trained support and on-call exist; make support readiness an exit criterion of every rollout ring.
- **Confusing output with adoption:** the launch date is treated as success; judge the increment on the outcome metric at the post-launch review and retire what does not earn its cost.


## Agent and automation boundaries
Agents may analyze evidence, draft artifacts, identify gaps, prepare options, reconcile records and execute reversible low-risk steps within granted permissions. They must not invent approvals, legal interpretations, customer evidence, financial facts or test results. External communications, binding commitments, regulated submissions, personnel decisions, payments, contract signatures, safety-critical actions and production changes require the authorization specified by the organization. Use least privilege, log material actions and provide rollback/compensation paths where feasible.

## Completion report
Report the outcome, decisions, artifacts, accountable owners, evidence inspected, controls checked, metrics baseline, unresolved exceptions, assumptions and work not performed. Never report a process as complete merely because its documents were generated.
