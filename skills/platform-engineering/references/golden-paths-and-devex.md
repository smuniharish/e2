# Golden paths and developer experience measurement

Procedures for discovering, building, evolving and measuring golden paths on an internal developer platform.

## 1. Developer journey mapping
For each high-frequency job (create a service, ship a change, provision a database, rotate a secret, investigate an incident):
1. Pick two or three recent real instances; reconstruct the timeline from tickets, PRs, pipeline logs and chat.
2. Record each step: actor, tool, wait time, touch time, hand-off, failure/rework.
3. Compute flow efficiency = touch time / total elapsed time. Low values point to queues and hand-offs, the usual first targets.
4. Mark which steps need knowledge the stream-aligned team should not have to hold (extraneous cognitive load).
5. Validate the map with the teams who did the work.

Example output row:
| Step | Actor | Wait | Touch | Pain |
|---|---|---|---|---|
| Request namespace and DB | Ticket to infra team | 4 days | 30 min | Manual form, back-and-forth on sizing |

## 2. Prioritising capabilities
Score each candidate capability:
- Frequency (how many teams, how often)
- Pain (wait time, failure rate, risk)
- Leverage (does it unblock other capabilities?)
- Availability of a managed or open-source component
Priority roughly follows frequency x pain, adjusted for leverage; prefer integrating an existing component over building.

## 3. Golden path design rules
- End to end: a path that stops at "deployed" without dashboards, alerts and on-call routing leaves teams to rediscover the rest.
- Opinionated defaults with documented reasons; every default traceable to a policy or measured need.
- Escape hatches: users can override defined fields or leave the path; they then own the divergence and lose specific support guarantees, and this is stated up front.
- Transparent: generated resources are visible and inspectable; users can see the underlying manifests and cloud resources.
- Tested: each template is instantiated and deployed by an automated job on a schedule and on every template change.

## 4. Template lifecycle
| Model | How updates reach services | Risk | Mitigation |
|---|---|---|---|
| Scaffold once (copy files) | Manual or bot PRs per repository | Drift and stale security settings | Keep scaffolds thin; push logic into referenced components |
| Referenced components (versioned CI templates, base images, IaC modules, libraries) | Version bump PRs, often automated | Breaking changes propagate widely | Semantic versioning, changelogs, staged rollout, automated canary repos |
| Managed control plane (platform controller reconciles a spec) | Platform rolls out centrally | Central change can break many services at once | Progressive rollout by cohort, SLO monitoring, fast rollback |

Deprecation policy: announce, provide migration tooling or automated PRs, keep the old version supported for a fixed window, measure remaining usage, then remove.

## 5. Guardrail catalogue
| Guardrail | Type | Enforcement point |
|---|---|---|
| Images only from approved registries, signed | Preventive | Admission policy |
| No public endpoints without review label | Preventive | Pipeline policy + admission |
| Resource requests/limits within size classes | Preventive | Admission / schema validation |
| Encryption at rest on data stores | Preventive | IaC module defaults + cloud policy |
| Cost budget per team | Detective with alerting | Cloud billing alerts |
| Dependency and image vulnerability thresholds | Preventive for critical, detective otherwise | Pipeline gates |
| Drift from declared config | Detective | Scheduled reconciliation/plan |
Every preventive guardrail needs: an actionable error message, documentation, an owner, and an exception process with expiry.

## 6. Metrics definitions
| Metric | Definition | Source | Caution |
|---|---|---|---|
| Time to first deploy | Repository creation to first successful production deploy | VCS + deploy events | Exclude abandoned repos |
| Onboarding time | New engineer start date to first merged production change | HR start date (aggregated) + VCS | Privacy: aggregate only |
| Golden-path adoption | Active services (deployed in last 30 days) on the path / all active services | Catalogue + deploy events | Distinguish mandated from voluntary |
| Platform request wait | Median and p90 time from request to fulfilment | Ticket or API logs | Should trend to near zero for self-service |
| Change lead time | Commit to production | Pipeline events | Compare cohorts on vs off path |
| Change fail rate | Deployments needing immediate intervention (rollback or hotfix) / all deployments | Deploy + incident links | Needs consistent incident tagging |
| Deployment rework rate | Unplanned deployments made because of a production incident / all deployments | Deploy events tagged planned or unplanned | Requires a reliable planned/unplanned flag |
| Failed deployment recovery time | Failed deployment to recovery | Deploy + incident tool | Median and spread, not only mean |
| Developer satisfaction | Survey score on ease of delivery and platform usefulness | Periodic survey | Same questions over time; report response rate |
Report trends per cohort; never use these metrics to rank individuals or single teams.

## 7. Survey design
- Short (5-10 questions), repeated at a fixed cadence (for example quarterly).
- Mix of Likert-scale questions on ease, confidence and friction with one or two open questions ("What slowed you down most last month?").
- Anonymous, aggregated to groups large enough to prevent identification.
- Close the loop: publish what changed because of feedback.

## 8. Maturity progression
1. **Documented path**: written guide plus a starter template; platform team pairs with users.
2. **Automated path**: templates, reusable pipelines and IaC modules; self-service for common resources.
3. **Productised platform**: platform API or portal with catalogue, SLOs, support model, roadmap and adoption metrics.
4. **Optimising**: data-driven roadmap from journey and survey data; contribution model allowing other teams to add capabilities.
Advance only when the previous level is adopted and reliable; skipping levels usually produces an unused portal.

## 9. Platform review questions
- Which user problem does each capability solve, and how do we know it is solved?
- What can a user not do on the path, and what is the escape hatch?
- How does a security fix in a shared component reach every service, and how long does it take?
- What happens to all teams if the platform's pipeline, cluster or portal is down?
- Which capabilities could be replaced by a managed service?

## 10. External developer surface

When the platform is exposed to external developers or partners, the golden path extends outside the organisation. Programme design is in `partnerships-alliances` ([developer-ecosystem-programme.md](../../partnerships-alliances/references/developer-ecosystem-programme.md)); API design in `api-engineering`.

- **Sandbox:** self-service, isolated from production data, with realistic test data and the same API behaviour; reset on request.
- **Credentials:** self-service key or OAuth client creation with least-privilege scopes, rotation and revocation; separate sandbox and production credentials.
- **Rate limits and quotas:** published per plan, returned in responses, with clear errors and retry guidance.
- **Versioning and deprecation:** a published policy with notice periods, deprecation signals in responses and documentation, and usage data to identify affected partners before removal.
- **Observability for developers:** request ids in every response, logs or a dashboard developers can use to debug their own calls.
- **Measure** time to first successful call and the share of developers reaching production, alongside internal developer experience metrics in section 6.
