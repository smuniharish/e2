# Architecture Tradeoffs

# Architecture tradeoff analysis

Architecture is a set of decisions about system structure, boundaries, data, deployment and change. No pattern is universally optimal.

## Minimum analysis
- Stakeholders and business outcomes.
- Functional requirements and quality-attribute scenarios.
- Constraints: jurisdiction, budget, skills, platform, latency, data and integration.
- System context, trust boundaries, data ownership and dependencies.
- At least two credible alternatives, including a simple baseline.
- Failure modes, operations, migration, reversibility and lifecycle cost.

## Quality-attribute scenario format
A scenario should identify stimulus, source, environment, response and measurable response measure. For example: “During a regional dependency outage, the service rejects new nonessential work within a bounded time, preserves acknowledged writes, and restores the critical workflow within the agreed recovery objective.”

## Common architecture choices
- Modular monolith versus services: compare deployment independence and team boundaries against network, observability, data consistency and operations costs.
- Managed versus self-hosted: compare operational burden and maturity against control, lock-in, residency and cost.
- Synchronous versus asynchronous: compare immediate consistency and simplicity against decoupling, eventual consistency and delivery guarantees.
- Relational versus non-relational storage: compare query patterns, integrity, transaction needs, evolution and operational expertise.
- Build versus buy: compare differentiation, total ownership cost, security, support, integration and exit path.

## Decision record
Use `templates/ADR.md`. Record assumptions and triggers for revisiting the decision. Use ATAM-style stakeholder and quality-attribute analysis for consequential architectures.
