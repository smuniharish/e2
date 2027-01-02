# Least privilege

## A. Principle definition

**Definition:** Every identity that can act - a person, service account, workload, pipeline, AI agent, vendor or delegated user - holds only the permissions its current task needs, on only the resources that task touches, for only as long as the task lasts, and every grant has a named owner who can justify it.

**Requires:** An inventory of identities and their entitlements; grants derived from tasks rather than from job titles or convenience; separate identities for separate duties; time-bound elevation for privileged work; revocation when the task, role or relationship ends; periodic review that removes unused rights; and an audit trail that attributes every privileged action to one accountable identity.

**Prohibits or discourages:** Shared administrator accounts, wildcard actions or resources in policies, standing production access for developers, long-lived static keys where short-lived federated credentials exist, agents running with their operator's full rights, "copy the permissions of a colleague" provisioning, and access that survives a role change or contract end.

**Boundaries:** This principle governs how much authority an identity holds and for how long. Where and how each request is checked as it crosses into a more trusted zone is the subject of [Security at trust boundaries](security-at-trust-boundaries.md). Whether data should exist or be visible at all is decided under [Privacy by minimization](privacy-by-minimization.md).

**Does not mean:** Denying people the access they need to do their jobs, routing every routine action through a ticket queue, removing emergency access, or making an identity so narrow that it fails in production and someone quietly re-grants administrator rights to get the service running again.

## B. Rationale and foundations

Every permission is a liability that pays off only when it is used for its intended task. When an identity is compromised, misused or simply wrong, the damage it can do is bounded by what it is allowed to do, not by what it was meant to do. Narrow grants therefore turn a credential theft, a buggy deployment script or a prompt-injected agent from an organization-wide incident into a contained one. The same reasoning applies outside software: a payments clerk who can both create a supplier and approve its invoices can commit fraud alone, while one who can only do one of the two needs a collaborator.

The idea is old and well established. Saltzer and Schroeder described it in 1975 as a design principle for protection systems, and NIST SP 800-53 Rev. 5 codifies it as control AC-6, with enhancements for reviewing privileges, restricting privileged accounts and logging their use, alongside separation of duties (AC-5) and account management (AC-2). Cloud and platform providers repeat it in their own terms - scoped IAM policies, namespace-level RBAC, per-job pipeline tokens - because their incident data shows over-broad identities as a recurring amplifier. For AI agents the OWASP Top 10 for LLM Applications lists excessive agency, which includes excessive permissions, as a top risk: an agent that can read mail and send payments will eventually be instructed by some untrusted input to do so.

**Short-term risks of ignoring it:** a single leaked token or phished session exposes everything that identity can reach; an automation bug deletes or alters data far outside its intended scope; an agent follows injected instructions with real authority; audit cannot tell which person performed an action because an account was shared.

**Long-term risks:** privileges accumulate as people move roles ("privilege creep"), dormant accounts and keys pile up, nobody can say who can do what, access reviews become rubber stamps, separation-of-duties controls silently fail, and regulators or auditors find that segregation claims in control documentation are not true in the systems.

## C. Scope and applicability

**Applies:** Human user roles in applications and business systems; administrator and break-glass accounts; service accounts, workload identities and API keys; CI/CD pipelines and deployment identities; database users and storage policies; Kubernetes service accounts and cloud IAM roles; AI agents and the tools they call; third-party integrations, vendors and contractors; delegated access such as OAuth scopes; physical and financial authorities such as signing limits and payment approval rights.

**Does not apply:** Purely public, read-only information where no meaningful harm arises from access; local sandboxes that hold no real data or credentials and cannot reach shared systems; decisions about whether to collect or keep data (use privacy-by-minimization); request validation logic at an interface (use security-at-trust-boundaries).

**High-risk contexts:** Production data stores holding personal, financial or health data; identity providers and key management systems; payment initiation and supplier master data; deployment pipelines that can push to production; multi-tenant platforms; agents with write, send, spend or delete tools; privileged access during incidents; leavers with remote access.

**Requires qualified human judgment:** Designing separation-of-duties rules for financial or regulated processes; defining break-glass procedures; accepting standing privileged access as an exception; deciding the permissions an autonomous agent may hold in production; resolving conflicts between least privilege and safety-of-life or incident-response needs.

## D. Preconditions and required context

- An inventory of identities, including non-human ones, with an accountable owner for each.
- A description of the task or function each identity serves, precise enough to derive required actions and resources.
- The permission model of each system: available actions, resource scoping, conditions and how inheritance works.
- Data and function classification, so sensitive actions and resources can be distinguished from routine ones.
- Authoritative joiner, mover and leaver triggers from HR, vendor management or contract records.
- Logs or access-analysis data showing which granted permissions are actually used.
- Separation-of-duties rules for the business processes in scope, approved by their process owners.
- An emergency-access route that is tested, logged and reviewed, so that narrow grants do not leave operators stuck.

## E. Decision framework

1. Name the identity and the single task or function it exists for; if it serves several unrelated tasks, plan to split it.
2. List the concrete actions and resources the task needs, starting from observed or designed calls, not from a role template or a colleague's access.
3. Choose the narrowest grant mechanism the platform supports: resource-scoped policy, conditions (network, tag, tenant, MFA), delegated user scopes for agents, or a dedicated role.
4. Choose the lifetime: just-in-time or time-bound elevation for privileged and rare actions, short-lived federated credentials for workloads, standing grants only for routine, low-impact actions.
5. Check combinations against separation-of-duties rules; an identity must not be able to both initiate and approve the same high-impact action.
6. Define how the grant ends: the event that revokes it, who reconciles it, and the maximum time revocation may take.
7. Test the grant: the task succeeds, and representative out-of-scope actions fail.
8. Log use of privileged actions to a store the identity cannot alter, and schedule a review that removes unused permissions.

| Situation | Preferred grant | Acceptable fallback | Not acceptable |
| --- | --- | --- | --- |
| Routine read of non-sensitive data | Standing, resource-scoped read | Role-level read in one system | Organization-wide read |
| Privileged admin task | Just-in-time elevation with approval and expiry | Separate admin account with MFA and session logging | Daily-use account with admin rights |
| Workload calling a cloud API | Platform workload identity, scoped policy | Vaulted key with rotation and narrow scope | Static key in code or image |
| AI agent acting for a user | User's delegated, scoped, short-lived token per tool | Dedicated agent identity narrower than the user | Agent holds operator's or admin credentials |
| Incident response | Pre-approved break-glass role, alerting on use | Emergency grant approved by incident commander | Permanent admin "just in case" |
| Vendor support | Time-boxed, monitored access to named systems | Supervised screen-share | Persistent VPN account |

**Escalate when:** a task cannot be completed without broad or wildcard rights; a separation-of-duties conflict cannot be resolved with available staff; a platform cannot scope permissions finely enough; break-glass access is used outside an incident; an agent or integration needs irreversible, financial or permission-changing authority; an access review finds privileged accounts nobody can explain.

**Record:** identity, owner, task justification, granted actions and resources, lifetime and expiry, approver, separation-of-duties check result, test evidence, review date, and any exception with its compensating controls and expiry.

## F. Implementation and execution guidance

- **Responsibilities:** The system owner decides which roles exist and what they may do; the identity owner (manager, service owner, agent owner) requests and justifies grants; the security or IAM function operates the tooling and monitors privileged use; process owners define separation-of-duties rules; internal audit tests that the rules hold in practice.
- **Documentation:** Keep role definitions and policies as code where possible, with a short comment per non-obvious permission explaining the task it serves; maintain an entitlement catalogue that maps roles to business functions; record exceptions in the same register as other risk acceptances.
- **Review and approval:** Require a second person to approve new privileged roles, wildcard grants, cross-tenant access and agent tools above read-only; review privileged access more frequently than ordinary access; make reviewers attest per entitlement, not per user in bulk.
- **Monitoring:** Alert on privileged actions outside approved windows, use of break-glass accounts, new keys on service identities, permission changes by non-IAM identities and dormant accounts; use access-analysis tooling to compare granted with used permissions and trim the difference.
- **Start narrow, widen with evidence:** When the needed set is unknown, start from a narrow grant in a non-production environment, observe denials, and add specific permissions with justification instead of starting broad and promising to trim later.
- **Design identities, not just policies:** Split identities by duty (read versus write, plan versus apply, draft versus send) so that narrow policies stay simple; one identity with many conditional rules is harder to review than two plain ones.
- **Keep emergency access usable:** Test break-glass accounts on a schedule, store their credentials so that use is detectable, and review every use afterwards.

## G. Real-world examples

**Correct application:** A platform team migrates its deployment pipeline from a stored cloud access key with administrator rights to OIDC federation. Each repository's pipeline receives a short-lived role that can update only its own service's container image and configuration in one account. A separate, approval-gated role applies infrastructure changes. A month later a compromised third-party build action exfiltrates the token from one job; it expires within an hour and could only redeploy one service.

**Incorrect application:** A finance operations team gives every accounts payable clerk the "AP Manager" role because the narrower clerk role lacked one report. The manager role can also create suppliers and release payment batches. An auditor later finds that one clerk set up a supplier with their own bank details and approved three invoices to it. The missing report should have been added to the clerk role.

**Borderline situation:** An on-call engineer needs read access to production logs every night they are on call, which is one week in six. Just-in-time elevation adds a two-minute approval step during incidents, which the team considers harmful at 3 a.m. A reasonable resolution is standing read access to redacted logs for the on-call group, with just-in-time elevation kept for database writes and unredacted data.

**High-risk situation:** A customer-support AI agent is connected to the CRM, the billing system and email. Its vendor template gives it an integration user with full API rights. Before go-live, the owner replaces this with the end user's delegated scopes, removes the refund tool from autonomous use, and makes refunds above a small limit a separate tool that requires human approval, because a single injected email could otherwise trigger mass refunds.

**Conflicting principles:** During a major outage, the incident commander needs an engineer to modify a production database that the engineer's role cannot touch. Least privilege conflicts with restoring service quickly. The break-glass role is used with the commander's recorded approval, every command is session-logged, and the elevated access expires after four hours. The post-incident review checks the commands and asks whether a narrower pre-approved runbook action would have sufficed.

**Harmful mechanical application:** A security team enforces a rule that no service account may hold delete permissions. The data-retention job, which must purge customer records after the legally required period, therefore cannot run, and personal data is kept for years beyond its deletion date. The correct grant was a delete permission scoped to expired records in one table, held by a dedicated purge identity and logged.

## H. Trade-offs and limitations

**Benefits:** Smaller blast radius when credentials leak or software misbehaves; enforceable separation of duties; clearer attribution in audits and investigations; simpler incident containment because revoking one narrow identity does not break everything; reduced value of each credential to attackers; easier evidence for regulators and customers.

**Costs:** More roles and identities to design and maintain; access requests and approvals add friction and delay; fine-grained policies need testing and can break deployments when they are wrong; just-in-time tooling and access analysis cost money; reviewers suffer fatigue if reviews are large and frequent.

**Overapplication:** Grants so narrow that every new feature needs a security ticket; approval chains for low-impact reads; removing emergency access; splitting identities until nobody can understand the model; trimming permissions on the basis of one quiet month and breaking a quarterly job. Overapplication tends to provoke workarounds - shared credentials, personal tokens in scripts - that are worse than the original broad grant.

**Justified exceptions:** Small teams where full separation of duties is impossible, compensated by independent review of transactions after the fact; legacy systems that cannot scope permissions, compensated by network isolation and monitoring; safety-critical operations where a delayed action is more dangerous than an over-broad one; short migration windows with a dated plan to narrow.

**Exception approval and record:** Exceptions are approved by the system owner and the security or risk function (and by the process owner when separation of duties is affected), recorded in the risk or exception register with the identity, scope, reason, compensating controls, expiry date and a named person responsible for closing the exception; expired exceptions are revoked automatically or escalated.

## I. Failure modes

### Failure mode: Privilege creep across role changes
- **Description:** People keep old entitlements each time they move team, so long-tenured staff accumulate rights from every role they have held.
- **Root cause:** Mover events add new access but nothing removes old access; managers approve additions but never own removals.
- **Warning signs:** Senior staff have far more entitlements than peers in the same role; access reviews show rights nobody can explain; role-mining finds many unique permission combinations.
- **Consequences:** Insiders and compromised accounts can reach data and functions far beyond their job; separation-of-duties conflicts appear silently.
- **Prevention:** Treat a mover as a leaver from the old role plus a joiner to the new one, with a transition window and automatic expiry of old access.
- **Detection:** Compare each person's entitlements to their current role profile; flag outliers and toxic combinations.
- **Recovery:** Remove excess access after confirming with the current manager, review recent use of the removed rights for misuse, and fix the mover process.

### Failure mode: Shared or generic privileged accounts
- **Description:** Several people or services use one administrator, root or integration account.
- **Root cause:** Convenience, licensing costs per named user, or legacy systems without proper role support.
- **Warning signs:** Credentials in shared password vault entries used by many; logs showing one account active from many locations; nobody can say who made a change.
- **Consequences:** No attribution, impossible revocation when one user leaves, credentials spread widely and rarely rotated.
- **Prevention:** Named accounts with individual MFA; privileged access management that checks out sessions per person; separate identities per integration.
- **Detection:** Concurrent sessions, logins from multiple devices, credential age reports.
- **Recovery:** Rotate the shared credential, replace it with named or per-service identities, and reconstruct recent activity from other evidence.

### Failure mode: Agent inherits ambient authority
- **Description:** An AI agent or automation runs with the broad credentials of its operator, a developer machine or an integration superuser.
- **Root cause:** Quick prototyping that reaches production; tool frameworks that pass through whatever credentials exist in the environment.
- **Warning signs:** Agent tools that can act on any tenant or user; production credentials present in development runs; no per-tool permission tier.
- **Consequences:** Prompt injection or a planning error turns into real data loss, spend or disclosure at the scale of the operator's rights.
- **Prevention:** Per-tool permission tiers, delegated user tokens, environment-specific credentials, and human approval for irreversible tools.
- **Detection:** Audit tool calls for actions outside the requesting user's own authority; test with injected instructions.
- **Recovery:** Revoke the agent's credentials, review its action log for out-of-scope effects, reverse what can be reversed, and redesign its identity.

### Failure mode: Narrow grants trigger shadow access
- **Description:** Access is restricted so tightly or slowly that people build workarounds.
- **Root cause:** Approval latency longer than the business can tolerate; no emergency path; grants designed without consulting the people doing the work.
- **Warning signs:** Personal access tokens embedded in scripts; data exported to spreadsheets to avoid access requests; high volume of urgent exception requests.
- **Consequences:** Uncontrolled copies of data and credentials outside any review, worse than the access that was refused.
- **Prevention:** Measure and bound access-request turnaround, provide self-service for low-risk grants, and keep a tested break-glass route.
- **Detection:** Secret scanning, data-loss monitoring, and periodic interviews with teams about blockers.
- **Recovery:** Remove the workaround credentials and copies, then fix the grant design that caused them.

## J. Verification and acceptance

- Can every identity with access to the system be named, with an owner and a task justification?
- Do the granted actions and resources match the documented task, with no wildcards that the task does not require?
- Do privileged grants expire, and is there evidence that expiry works?
- Does a test show that representative out-of-scope actions are denied?
- Are separation-of-duties conflicts checked, and are remaining conflicts approved exceptions?
- Is privileged use logged in a place the privileged identity cannot modify?
- Was the last access review completed with per-entitlement decisions, and were removals actually applied?
- For agents, does each tool use the narrowest available credential, and are irreversible tools gated?

**Evidence required:** Policy or role definitions, entitlement exports, access-analysis reports of used versus granted permissions, negative test results, review records with decisions, joiner-mover-leaver reconciliation results, and the exception register.

**Accept when:**
- Every identity in scope has an owner, justification and review date.
- Privileged access is time-bound or tightly monitored, with tested revocation.
- Denial tests pass for out-of-scope actions and tenants.
- Exceptions are recorded with compensating controls and expiry.

**Reject when:**
- Shared administrator accounts or static high-privilege keys remain without an approved exception.
- An agent or pipeline can perform actions beyond those of the user or task it serves.
- Leaver access persists beyond the policy deadline without explanation.
- Reviews are bulk-approved with no evidence that removals happened.

## K. Metrics and indicators

- **Unused-permission ratio:** For each identity class, the proportion of granted permissions not used in a defined window (for example 90 days), from access-analysis tooling or logs. **Misuse risk:** Rarely used but legitimate permissions (annual jobs, disaster recovery) look unused; removing them blindly causes outages. Exclude documented rare tasks.
- **Standing privileged accounts:** Count of identities with permanent administrator-level rights, tracked against a target and broken down by justification. **Misuse risk:** Teams may rename roles or move rights into custom roles to reduce the count without reducing power; measure by capability, not role name.
- **Leaver revocation time:** Time from authoritative leaver event to removal of all access, measured from HR and identity logs. **Misuse risk:** A median hides the long tail; report the maximum and percentage beyond policy.
- **Separation-of-duties violations:** Number of identities holding conflicting entitlements without an approved exception. **Misuse risk:** Depends on the completeness of the conflict rule set; an empty result may mean missing rules.

**Limitations:** None of these metrics show whether the remaining permissions are appropriate, only that they are used or counted; usage-based trimming cannot detect permissions an attacker would value but the owner rarely uses; metrics from one system say nothing about identities federated into others.

## L. Relationships with other principles

- [Security at trust boundaries](security-at-trust-boundaries.md) enforces, on every crossing, the grants this principle defines.
- [Privacy by minimization](privacy-by-minimization.md) reduces what exists to be accessed; least privilege reduces who can access what remains.
- [Human oversight for high-impact decisions](human-oversight-for-high-impact.md) supplies the approval step for privileged and irreversible actions.
- [Operability is part of design](operability-is-part-of-design.md) requires that responders can still act during incidents.
- [Accountability at handoffs](accountability-at-handoffs.md) applies when access ownership transfers between teams, vendors or people.

**Distinction:** Least privilege answers "how much authority should this identity hold, over what, and for how long?" and is decided at grant time and reviewed over the identity's lifecycle. [Security at trust boundaries](security-at-trust-boundaries.md) answers "what must be checked and enforced at the point where a request or data moves from a less trusted to a more trusted context?" and is applied on every crossing at run time. A boundary check that correctly enforces an over-broad grant still lets an attacker do too much; a narrow grant that no boundary enforces is only paperwork. Neither substitutes for the other, and a review should confirm both.

**Precedence:**
- Safety of people and lawful obligations override narrow grants: when emergency action is needed to protect life or meet a legal deadline, use break-glass access and review afterwards.
- Least privilege takes precedence over convenience and speed of delivery for production, financial and personal-data systems.
- When least privilege conflicts with operability during incidents, prefer pre-approved, time-bound elevation over standing broad access; do not resolve the conflict by permanently widening grants.
- Where a law, contract or regulator specifies access controls, those requirements set the minimum and this principle refines within them.

## M. Related E2 knowledge

- Skills: [identity-access-management](../skills/identity-access-management/SKILL.md), [cloud-security](../skills/cloud-security/SKILL.md), [secrets-management](../skills/secrets-management/SKILL.md), [agent-engineering](../skills/agent-engineering/SKILL.md), [employee-onboarding-offboarding](../skills/employee-onboarding-offboarding/SKILL.md), [container-kubernetes-security](../skills/container-kubernetes-security/SKILL.md).
- References: [Permissions, approvals and budgets](../skills/agent-engineering/references/permissions-approvals-budgets.md) for agent tool tiers and delegated credentials; [Joiner-mover-leaver access controls](../skills/employee-onboarding-offboarding/references/jml-access-controls.md) for revocation timing and reconciliation; [Cloud controls reference](../skills/cloud-security/references/cloud-controls-reference.md) for the IAM review procedure.
- Workflows: [hire-to-retire](../workflows/hire-to-retire.json) (access at onboarding, role change and offboarding), [incident-to-restoration](../workflows/incident-to-restoration.json) (authorized, reversible emergency actions), [asset-to-retirement](../workflows/asset-to-retirement.json) (credential revocation at disposal).
- Sectors: [Banking and financial services](../sectors/banking-financial-services/README.md) for segregation of duties in payment and trading systems.
- Scenarios: `PRN-least-privilege-01`, `PRN-least-privilege-02`, `PRN-least-privilege-03`.
- Claims: `CLM-018` (Google Cloud baseline constraints that block service-account key creation, an example of a platform default that removes long-lived credentials).

## N. Evidence and references

- **normative-standard** (source: nist-sp-800-53) - Control AC-6 and its enhancements (privileged accounts, review of privileges, logging privileged functions), AC-5 separation of duties and AC-2 account management support the grant, review and revocation requirements here - Mandatory only for US federal systems; organizations set their own parameters such as review frequency.
- **professional-guidance** (source: owasp-llm-top10) - The excessive agency risk, covering excessive functionality, permissions and autonomy, supports the agent-specific requirements - Threat list for LLM applications, not a control standard; category numbering changes between editions.
- **official-technical-documentation** (source: kubernetes-docs) - RBAC good-practice guidance supports namespace-scoped roles, avoiding wildcards and limiting service account token use - Applies to Kubernetes clusters and changes between minor versions.
- **official-technical-documentation** (source: github-actions-security-docs) - Guidance on restricting workflow token permissions and using OIDC federation instead of stored cloud credentials supports the pipeline example - Product-specific; behavior and defaults change over time.
- **vendor-recommendation** (source: aws-well-architected) - The security pillar's permissions-management practices (least-privilege grants refined with access analysis, temporary credentials) support the usage-based trimming approach - Provider guidance using AWS terminology; not a universal requirement.
- **e2-recommendation** - The decision table, the distinction from trust-boundary enforcement, the precedence rules, the failure modes and the metrics with their misuse risks are E2's own synthesis from the sources above and from incident patterns; they should be calibrated to each organization's risk appetite.
