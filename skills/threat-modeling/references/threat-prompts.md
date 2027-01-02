# Threat prompts by element and boundary

Use these prompts while walking a data flow diagram. They are questions, not findings: a threat is only recorded when you can name the actor, the flow or element, the precondition and the consequence.

## Prompts per DFD element type
### External entity (user, partner, payment provider, IdP, CI system)
- How does the system know this entity is who it claims? What happens if the credential is stolen, replayed or issued for a different audience?
- Can one entity act on behalf of another (delegation, impersonation, support tools)? Is that recorded?
- Can the entity deny having performed an action? Are actions signed or logged with a stable identity and time?

### Process (service, function, worker, agent)
- Spoofing: does it accept calls without authenticating the caller, or trust a header (X-User-Id, X-Forwarded-For) set by a less-trusted hop?
- Tampering: which inputs are attacker-influenced, including indirect ones (queue messages, file contents, database rows written by other tenants, model output)?
- Repudiation: are security-relevant decisions (login, permission change, payout, export) logged with actor, target, result and correlation id?
- Information disclosure: do errors, debug endpoints, stack traces, timing or response size reveal data? Does it log secrets or tokens?
- Denial of service: which inputs scale cost (size, count, nesting, regex, decompression, fan-out to paid APIs)? Is there a per-caller limit?
- Elevation of privilege: where is authorization decided, and is it decided for every object and every function? Can a caller influence role, tenant or ownership fields?

### Data store (database, cache, object storage, queue, log store)
- Who can write to it, and does any reader trust its contents more than the writer was trusted?
- Is tenant or owner isolation enforced at query level, row-level security, separate schemas or separate stores?
- Are backups, snapshots, replicas and exports protected equally?
- Can logs or analytics copies contain data the primary store protects?
- What happens if it is full, slow or unavailable?

### Data flow
- Is it encrypted and authenticated in transit with verified certificates? Is downgrade possible?
- Can it be replayed? Are messages idempotent or carrying unique ids and timestamps?
- Does it cross a boundary where the receiver parses with different rules from the sender (URL parsing, Unicode normalisation, JSON duplicate keys, path canonicalisation)?

## Boundary-specific prompts
| Boundary | Characteristic threats to consider |
|---|---|
| Internet to edge | credential stuffing, injection, SSRF triggers, oversized payloads, bot-driven business-flow abuse, header spoofing behind proxies |
| Edge to internal service | trust in forwarded identity headers, missing service-to-service authentication, internal endpoints exposed by routing mistakes |
| Tenant to shared service | object-level authorization, noisy neighbour exhaustion, cache key collisions across tenants, shared search indexes leaking |
| Application to database | injection, overly privileged DB user, unbounded queries |
| Application to third-party API | unvalidated responses, redirects followed to internal hosts, secrets leaked to the third party, dependency outage |
| Application to LLM or agent tools | prompt injection from retrieved content, tool invocation with excessive privilege, output rendered or executed unsafely |
| CI/CD to production | poisoned dependencies, mutable tags, over-scoped deploy credentials, untrusted pull-request code running with secrets |
| Operator/admin to production | missing MFA, no dual control for destructive actions, unaudited break-glass |

## Attack pattern families to seed attack trees
- Parameter and identifier tampering (IDOR, mass assignment, price manipulation).
- Authentication abuse (credential stuffing, session fixation, token replay, recovery-flow abuse, MFA fatigue).
- Injection into interpreters (SQL, shell, template, LDAP, XPath, expression languages, prompts).
- Request forgery (CSRF, SSRF, confused-deputy calls).
- Resource exhaustion (algorithmic complexity, decompression bombs, unbounded pagination, paid-API amplification).
- Supply-chain compromise (dependency confusion, typosquatting, compromised build step).
- Path and file manipulation (traversal, symlink races, archive extraction outside target directory).

## Adversary tactic checklist
For each High or Medium threat, name the tactic it serves so detection can be planned: Reconnaissance, Resource Development, Initial Access, Execution, Persistence, Privilege Escalation, Defense Evasion, Credential Access, Discovery, Lateral Movement, Collection, Command and Control, Exfiltration, Impact. If no detection data source exists for a tactic that applies to a High threat, record it as a gap.

## Rating scale anchors
| Score | Likelihood anchor | Impact anchor |
|---|---|---|
| 5 | Any anonymous or authenticated user, no special conditions, public technique | Cross-tenant or mass disclosure of regulated data; direct financial loss; full system compromise |
| 4 | Any authenticated user, or anonymous with modest effort | Disclosure or modification of one tenant's sensitive data; privilege escalation to admin |
| 3 | Requires a specific role, timing or partial knowledge | Limited data disclosure; service degradation for many users |
| 2 | Requires insider access, a prior compromise, or chained conditions | Degradation for a single tenant; low-sensitivity disclosure |
| 1 | Requires multiple unlikely conditions | Nuisance, no data or availability effect |

State the preconditions next to each rating. Re-rate when a precondition changes (for example ids switched from sequential integers to random UUIDs reduces enumeration likelihood but does not remove the need for an authorization check).

## Treatment decisions
- **Mitigate**: add or strengthen a control; record the requirement and verification.
- **Avoid**: remove the feature, data or flow.
- **Transfer**: contractual or insurance transfer; still record residual operational risk.
- **Accept**: only with a named accountable approver, expiry date and the evidence considered.

## Maintenance triggers
Update the model when any of the following happen: new entry point or consumer; new data classification stored or processed; identity, session or token format changes; new third-party integration or outbound fetch; new tenant isolation mechanism; infrastructure topology change (new network zone, new cluster, new account); a security incident or High finding; a major dependency or framework migration; scheduled review interval elapses for High-impact systems. Keep the model in version control and review its diff with the architecture change.

## Reusing an existing model
A model is reusable only for the system version it describes. Record on the model the repository revision or release, the date, the authors and the policy inputs it assumed.

Reuse after confirming none of these changed since that revision; any change forces a revision of at least the affected part:
- A new or removed trust boundary, external entity, data store or data flow.
- A change in authentication, authorisation, session or key management.
- New data classes (personal, payment, secrets) or a new jurisdiction.
- A new deployment environment, tenant model or network exposure.
- Dependencies or services that handle untrusted input.
- A security incident or finding that the model did not predict.

Keep per-review working copies separate from the shared model: a scan or review writes its findings to its own record, and changes reach the shared model only through review, so one review's assumptions do not leak into others.

## Policy precedence
When a user, owner or repository security policy states scope, trust assumptions, accepted risks or exclusions, those statements take precedence over assumptions the modeller inferred. Record each inferred assumption separately, mark where a stated policy overrode it, and keep the source (document and revision, or who said it and when). If a stated policy appears to conflict with observed code or architecture, record the conflict and ask the owner rather than choosing silently.

## Repository security policy outline
Keep a short policy file alongside the code (many hosts read `SECURITY.md` for reporting instructions; the sections below can live there or in a linked file):
1. Scope: components, supported versions and deployment modes covered.
2. Trust boundaries and the assumed attacker positions.
3. Security invariants that must always hold (for example "tenant data is never returned across tenants", "secrets never leave the key vault").
4. Reportable findings: classes of issue the project treats as vulnerabilities.
5. Exclusions: classes not treated as vulnerabilities (for example issues requiring an already-compromised host), each with a reason.
6. Accepted risks: each with owner, rationale, compensating controls and expiry or review date.
7. How to report and the expected response.

Exclusions and accepted risks take effect only after the named owner confirms them; an exclusion proposed by a reviewer or tool is pending until then.
