# Security at trust boundaries

## A. Principle definition

**Definition:** Wherever data, requests, instructions or control pass from a less trusted context into a more trusted one, the receiving side authenticates the source, authorizes the specific action on the specific object, validates the input against an explicit contract, and constrains what the input can cause, using controls it owns and the sender cannot bypass.

**Requires:** An explicit map of trust boundaries and the flows that cross them; server-side (receiver-side) enforcement for every crossing; allow-list validation of structure, type, size and range; object-level and function-level authorization using identity from a verified source; context-appropriate encoding or parameterization before data reaches an interpreter; limits on volume and cost; and logging of rejected crossings.

**Prohibits or discourages:** Treating client-side checks, hidden form fields, UI restrictions or network location as authorization; trusting data because it came from an internal service, a partner API or a database row another user wrote; letting model output, retrieved documents or tool results act as instructions; denylist filtering as the primary injection control; validating once at the edge and assuming every internal hop is safe.

**Boundaries:** This principle covers what happens at the moment of crossing. How much authority each identity should hold in the first place is governed by [Least privilege](least-privilege.md). The precise obligations each side of an interface accepts are a matter for [Explicit contracts](explicit-contracts.md); this principle demands that the receiver enforce them rather than assume them.

**Does not mean:** Re-validating the same data at every function call inside one trusted component, encrypting everything regardless of threat, building a perimeter and trusting everything inside it, or rejecting all unusual input in ways that break legitimate users (names with apostrophes, non-Latin scripts, long addresses).

## B. Rationale and foundations

Most serious security failures share one shape: something on the less trusted side controlled a value, and something on the more trusted side acted on it without checking. SQL injection, cross-site scripting, server-side request forgery, insecure deserialization, broken object-level authorization, mass assignment and indirect prompt injection are all instances. The attacker does not need to break cryptography or compromise a server; they need one place where the receiver assumes the sender behaved. Placing controls at boundaries is efficient because the number of boundaries in a system is far smaller than the number of code paths, and each boundary is a natural place to put a policy decision, a schema and a log entry.

The approach is reflected across authoritative sources. NIST SP 800-53 Rev. 5 includes access enforcement (AC-3), information flow enforcement (AC-4), boundary protection (SC-7) and information input validation (SI-10). OWASP ASVS organizes verifiable requirements around validation, encoding, authorization and API handling, and the OWASP API Security Top 10 places object-level authorization failures at the top of its list. Threat-modeling practice draws data flow diagrams with explicit trust boundaries because that is where threats concentrate. For language-model systems, the OWASP Top 10 for LLM Applications treats prompt injection and improper output handling as boundary failures: content that crossed in as data was later treated as instruction or executed as code.

**Short-term risks of ignoring it:** injection and authorization flaws exploitable by any authenticated user; cross-tenant data exposure; account takeover through tampered requests; agents performing actions instructed by a web page or email they read.

**Long-term risks:** an architecture whose security depends on every caller behaving, which degrades each time a new client, partner or integration is added; "internal" services exposed later without their assumptions being revisited; inability to reason about blast radius because no one knows where trust changes; costly retrofits once the system is large.

## C. Scope and applicability

**Applies:** Public and partner APIs; browser-to-server and mobile-to-server traffic; service-to-service calls across teams, tenants or security zones; message queues and webhooks; file uploads and imports; CI runners touching production; administration consoles; data received from third-party APIs; LLM prompts assembled from user input, retrieved documents and tool output; model output passed to renderers, shells, query engines or other tools; physical and business boundaries such as supplier-submitted bank details or customer-supplied documents entering a payment or onboarding process.

**Does not apply:** Calls inside one process or component where all inputs have already been validated by that component and no trust change occurs; static content with no interpreter on the receiving side; decisions about who should be granted what authority (use least-privilege).

**High-risk contexts:** Multi-tenant platforms; payment, refund and payout flows; identity and session endpoints; file parsers and deserializers; outbound fetches with user-influenced URLs; agents that combine access to private data with exposure to untrusted content and an outbound channel; supplier master-data changes; any boundary into a safety-related control system.

**Requires qualified human judgment:** Deciding that a network zone or partner may be treated as trusted; accepting residual risk where a boundary cannot be fully enforced (legacy protocols, third-party systems); choosing the verification level for a high-impact application; approving designs where model output can trigger consequential actions.

## D. Preconditions and required context

- A data flow diagram or equivalent inventory showing entry points, data stores, outbound calls and the boundaries between them, checked against code and configuration.
- For each crossing: who or what is on the less trusted side, what they control, and what the receiving side does with it.
- A verified identity mechanism on each boundary, so authorization decisions use authenticated claims rather than caller-supplied identifiers.
- An authorization model per operation covering function, object and property level.
- Input contracts (schemas, formats, size limits) for each crossing, including third-party responses.
- Knowledge of every interpreter (sink) the data can reach: SQL, shell, HTML, templates, URL fetchers, deserializers, model prompts, payment instructions.
- A chosen verification baseline, such as an ASVS level, matched to the system's risk.

## E. Decision framework

1. Identify the crossing: name the less trusted source, the receiving component and the trust change between them.
2. Ask what the source controls: every field, header, file, URL, document or model output that can be influenced from the less trusted side.
3. Authenticate the source using a mechanism the receiver verifies (session, signed token, mutual TLS, webhook signature), not a caller-asserted identifier.
4. Authorize the exact function and object for that identity, server-side, close to the resource, deny by default.
5. Validate the input against an allow-list contract: type, structure, size, range and permitted fields; reject unknown fields where the contract allows.
6. Constrain effects at each sink: parameterize queries, encode for the output context, allow-list outbound destinations, sandbox execution, cap volume and spend, and never let untrusted content select tools or destinations.
7. Decide treatment for any residual risk and record who accepted it.
8. Log rejections and anomalous crossings with enough context for detection, and add negative tests that attempt to violate each control.

```
Does data or a request cross from a less trusted to a more trusted context?
|-- No  -> rely on the component's internal invariants; no new boundary control
`-- Yes -> Is the caller's identity verified by the receiver?
          |-- No  -> add authentication or treat the input as anonymous
          `-- Yes -> Is the action on this object authorized server-side?
                    |-- No  -> add object/function authorization before anything else
                    `-- Yes -> Can the input reach an interpreter or consequential action?
                              |-- Yes -> validate + encode/parameterize/sandbox + limit;
                              |          gate irreversible effects (human approval)
                              `-- No  -> validate shape and size; log rejections
```

**Escalate when:** a boundary cannot authenticate its caller; authorization depends on data the receiver cannot verify; untrusted content can trigger irreversible, financial or permission-changing actions; a third-party system must be trusted without contractual or technical assurance; a "trusted internal network" assumption is the only control; a finding crosses tenant or regulatory boundaries.

**Record:** the boundary map with version, each crossing's controls and their tests, residual risks with named acceptance, assumptions about upstream controls with an owner who will verify them, and the verification baseline used.

## F. Implementation and execution guidance

- **Responsibilities:** The team that owns the receiving component owns its boundary controls; it may reuse a gateway or library but cannot delegate the decision to the caller. Architects maintain the boundary map; security engineering sets baselines and reviews high-risk crossings; product owners decide business-logic limits (refund caps, rate limits) with security input.
- **Documentation:** Keep the data flow diagram and boundary list next to the code; document each API's authorization model and schema; record assumptions such as "the payment gateway signs webhooks" with a verification method.
- **Review and approval:** Require security review for new entry points, new external integrations, new interpreters reached by external data, and any change that merges or removes a boundary; require sign-off for accepted residual risks.
- **Monitoring:** Alert on authorization denials across sequential identifiers, schema rejections spikes, webhook signature failures, egress to unexpected destinations, and agent tool calls that originate from retrieved content.
- **Centralize policy, enforce locally:** Express authorization rules in one place and evaluate them at an enforcement point next to the resource; gateways handle coarse checks but cannot see object ownership.
- **Prefer structural controls:** Parameterized queries, typed APIs, allow-listed destinations and separate request/response schemas remove whole classes of flaws; filters and classifiers are defence in depth only.
- **Re-check after transformation:** Canonicalize before validating and re-validate when data is decoded, concatenated or handed to a different parser.

## G. Real-world examples

**Correct application:** A SaaS invoicing API accepts an invoice ID in the URL. The handler loads the invoice with a query that includes the tenant ID derived from the verified access token, returns 404 if no row matches, and serializes only fields allowed for the caller's role. A negative test suite iterates over every role pair and tenant pair. A later attempt to enumerate other tenants' invoices yields only 404s and triggers an enumeration alert.

**Incorrect application:** A procurement portal lets suppliers update their bank details through a form, and the form's JavaScript checks that changes come from the registered contact. The backend accepts any authenticated supplier session and updates whichever supplier ID is posted. An attacker with one supplier account redirects payments for a different supplier. The check existed, but on the wrong side of the boundary.

**Borderline situation:** Two microservices owned by the same team in the same cluster exchange messages over an internal queue. Full re-authorization of every message on the consumer side adds latency and duplicates the producer's checks. A defensible design validates the message schema and verifies a service identity on the queue, but relies on the producer for user-level authorization, recording that assumption and revisiting it if another producer is ever added.

**High-risk situation:** A coding assistant reads issues and pull-request comments from a public repository and can run shell commands and push branches. A comment contains hidden text telling the agent to print environment variables into a new commit. The owners treat all repository content as untrusted data, run the agent in a sandbox with no secrets and no network egress except to an allow-list, and require human approval before any push, so the injected instruction has nothing to steal and no channel to leak it.

**Conflicting principles:** A customer-support team wants agents to paste screenshots and logs from customers directly into an internal knowledge base so solutions are searchable. Security at the boundary requires scanning, stripping active content and validating file types; [Privacy by minimization](privacy-by-minimization.md) requires removing personal data before storage. Both apply: uploads pass through a sanitizing pipeline that removes scripts and metadata and redacts identifiers, with a short delay accepted by the support lead.

**Harmful mechanical application:** A government benefits portal applies a strict allow-list to name fields (letters A-Z only) "to prevent injection". Applicants with hyphens, apostrophes or non-Latin names cannot apply and some give false names to get through, corrupting records. Injection was already prevented by parameterized queries; the validation rule should have enforced length and character classes appropriate to real names, not an English-only alphabet.

## H. Trade-offs and limitations

**Benefits:** Eliminates the most common exploitable flaw classes; makes security independent of client behavior; scales as new clients and partners are added; gives clear places for policy, logging and testing; contains prompt-injection and supply-chain effects in agent systems.

**Costs:** Extra latency and compute for validation and authorization calls; schema and policy maintenance; more complex testing (authorization matrices, negative tests); friction with partners when contracts are enforced strictly; engineering effort to retrofit boundaries into systems designed around a trusted perimeter.

**Overapplication:** Re-validating within a single component until the code becomes unreadable; blocking legitimate but unusual input; treating every internal call as hostile so that teams cannot ship; adding classifiers and filters instead of fixing the structural cause; refusing all third-party integrations rather than constraining them.

**Justified exceptions:** Legacy protocols that cannot carry identity, compensated by network isolation and monitoring; tightly coupled components in one deployment unit where a boundary would be artificial; performance-critical paths where validation is moved to an upstream component that the team also owns, with the assumption documented and tested.

**Exception approval and record:** Any decision to omit or weaken a control at a recognized boundary is approved by the system owner and the security function, recorded with the crossing, the reason, the compensating control, the assumption being relied on, the owner who will verify it, and a review date.

## I. Failure modes

### Failure mode: Client-side enforcement
- **Description:** Checks exist only in the browser, mobile app or calling service, and the receiving server trusts the request.
- **Root cause:** Validation added for user experience and mistaken for security; frontend and backend owned by different teams.
- **Warning signs:** Server code that reads role, price, user ID or tenant from the request body; APIs that work differently when called directly than through the UI.
- **Consequences:** Privilege escalation, price tampering, cross-tenant access by anyone with a proxy tool.
- **Prevention:** Derive identity and authority from verified tokens server-side; separate request schemas that exclude server-controlled fields.
- **Detection:** Authorization-matrix tests and direct API testing that bypasses the client.
- **Recovery:** Move checks to the server, review logs for tampered requests, and notify affected customers if data was exposed.

### Failure mode: Implicit internal trust
- **Description:** Services accept any request from inside the network or from another internal service without authenticating or authorizing it.
- **Root cause:** Perimeter-based design; assumption that only the edge faces attackers.
- **Warning signs:** Internal endpoints without authentication; SSRF findings that reach admin APIs; flat networks.
- **Consequences:** One compromised component or one SSRF flaw grants access to everything internal.
- **Prevention:** Service identities with mutual authentication, authorization per call, segmentation, and allow-listed egress.
- **Detection:** Threat-model reviews that list each internal caller; penetration tests from an internal foothold.
- **Recovery:** Add authentication at the most exposed internal services first, rotate credentials reachable from the compromised zone, and redraw the boundary map.

### Failure mode: Data promoted to instruction
- **Description:** Content that entered as data - retrieved documents, emails, tool output, filenames - is interpreted as commands by a model, template engine, shell or workflow.
- **Root cause:** Mixing instruction and data channels; no distinction between owner-authored and externally sourced content.
- **Warning signs:** Agents that can choose destinations or tools based on retrieved text; templates rendered from stored user content; dynamic evaluation of configuration.
- **Consequences:** Indirect prompt injection, template injection, remote code execution, data exfiltration.
- **Prevention:** Keep untrusted content in data-only positions, constrain output to typed fields, remove exfiltration channels, and gate consequential actions.
- **Detection:** Adversarial test suites with injected instructions in every untrusted source; monitoring of tool calls that follow retrieval.
- **Recovery:** Disable the affected capability, review action logs for injected effects, and redesign the flow to separate data from instruction.

### Failure mode: Validation drift after transformation
- **Description:** Input is checked in one form and becomes dangerous after decoding, normalization, concatenation or parsing by a different parser.
- **Root cause:** Validation placed before canonicalization; multiple parsers with different rules.
- **Warning signs:** Double-decoding, path checks before resolution, URL allow-lists checked on strings rather than parsed hosts.
- **Consequences:** Path traversal, SSRF, filter bypass and request smuggling despite apparent validation.
- **Prevention:** Canonicalize first, validate the canonical form, and validate again at the sink in the sink's own terms.
- **Detection:** Fuzzing with alternative encodings; secure code review tracing transformations between source and sink.
- **Recovery:** Patch the ordering, search for the same pattern elsewhere, and add regression tests with the bypass payloads.

## J. Verification and acceptance

- Is there a current boundary map that matches the deployed code and configuration?
- For each crossing, is authentication verified by the receiver rather than asserted by the caller?
- Is object-level and function-level authorization enforced server-side for every operation that takes an identifier?
- Are inputs validated against allow-list schemas, including responses from third parties?
- Does every interpreter reached by external data use parameterization, encoding or sandboxing appropriate to it?
- In agent systems, can untrusted content select tools, destinations or recipients, and are irreversible actions gated?
- Do negative tests attempt each control and fail as expected?

**Evidence required:** The boundary map or data flow diagram with its revision, API authorization model, schemas, negative and authorization-matrix test results, secure code review or scanner triage notes, adversarial test results for agent flows, and the residual-risk register.

**Accept when:**
- Every external and cross-zone entry point is on the map with named controls.
- Authorization-matrix and negative tests pass for all roles and tenants in scope.
- Sinks reached by external data use structural controls, not only filters.
- Residual risks have named acceptance and review dates.

**Reject when:**
- Any authorization decision relies on client-side checks or caller-supplied identity.
- Untrusted content can trigger irreversible effects without a gate.
- New entry points were added without updating the map or tests.
- "Internal network" is the only control on a sensitive service.

## K. Metrics and indicators

- **Boundary coverage:** Proportion of mapped entry points with documented authentication, authorization, validation and a passing negative test, measured from the boundary inventory and test reports. **Misuse risk:** Coverage of an incomplete map looks perfect; reconcile the inventory against gateway routes, code and infrastructure regularly.
- **Authorization-class findings:** Count and age of open findings in object-, function- and property-level authorization and injection classes from reviews, tests and bug bounty, tracked by severity. **Misuse risk:** Falling counts may reflect less testing; report alongside testing effort and coverage.
- **Rejected crossings:** Rates of schema rejections, authorization denials and signature failures per boundary, used as anomaly signals. **Misuse risk:** These are not success measures - a rise can mean an attack or a broken client; investigate rather than target them.

**Limitations:** Metrics show presence of controls and known findings, not absence of flaws; business-logic abuse often passes every validation rule; metrics cannot judge whether a "trusted" designation is justified.

## L. Relationships with other principles

- [Least privilege](least-privilege.md) limits what a compromised or confused caller can do once it passes a boundary.
- [Explicit contracts](explicit-contracts.md) define the schemas and obligations that boundary validation enforces.
- [Privacy by minimization](privacy-by-minimization.md) decides which personal data may cross boundaries at all.
- [Test risk, not lines](test-risk-not-lines.md) directs test effort to boundary controls and negative cases.
- [Human oversight for high-impact decisions](human-oversight-for-high-impact.md) supplies the gate for consequential actions triggered across a boundary.

**Distinction:** Security at trust boundaries is about enforcement at the moment of crossing: authenticate, authorize this action on this object, validate, constrain. [Least privilege](least-privilege.md) is about the size and lifetime of the authority each identity holds, set when access is granted and revisited over time. The two meet at the authorization check: the boundary consults the grant, and the grant is only as effective as the boundary that enforces it. A correct boundary with an over-broad grant permits too much; a narrow grant with no enforcing boundary protects nothing. Reviews should test both: that grants are narrow, and that every crossing enforces them.

**Precedence:**
- Boundary enforcement is not traded away for delivery speed on any externally reachable or cross-tenant interface.
- Where an explicit contract and the receiver's validation disagree, the receiver's stricter check wins and the contract is corrected.
- When boundary controls would block legitimate users, fix the rule to match real data rather than removing the control.
- Legal and safety requirements on data handling at a boundary (for example sector rules on payment data) set the minimum; this principle cannot be used to justify weaker handling.

## M. Related E2 knowledge

- Skills: [threat-modeling](../skills/threat-modeling/SKILL.md), [api-security](../skills/api-security/SKILL.md), [web-application-security](../skills/web-application-security/SKILL.md), [secure-code-review](../skills/secure-code-review/SKILL.md), [llm-agent-security](../skills/llm-agent-security/SKILL.md), [security-engineering](../skills/security-engineering/SKILL.md).
- References: [Threat prompts by element and boundary](../skills/threat-modeling/references/threat-prompts.md); [API authorization and abuse controls](../skills/api-security/references/api-controls.md); [Control checklist for LLM applications and agents](../skills/llm-agent-security/references/control-checklist.md); [Vulnerability classes](../skills/web-application-security/references/vulnerability-classes.md).
- Workflows: [requirement-to-verified-delivery](../workflows/requirement-to-verified-delivery.json) (security constraints and verification), [service-design-to-operation](../workflows/service-design-to-operation.json) (threat-modeling step before pilot).
- Sectors: [Software and SaaS](../sectors/software-saas/README.md) for multi-tenant isolation.
- Scenarios: `PRN-security-at-trust-boundaries-01`, `PRN-security-at-trust-boundaries-02`, `PRN-security-at-trust-boundaries-03`.
- Claims: `CLM-002` (choose an explicit ASVS verification level from application risk).

## N. Evidence and references

- **normative-standard** (source: owasp-asvs) - Verifiable requirements for validation, encoding, authorization and API handling support the per-crossing controls and the use of a risk-based verification level - Pin the version used; requirement identifiers change between major versions.
- **normative-standard** (source: nist-sp-800-53) - Access enforcement (AC-3), information flow enforcement (AC-4), boundary protection (SC-7) and information input validation (SI-10) support enforcement at the receiver - Organization-defined parameters must be set; mandatory only for US federal systems.
- **professional-guidance** (source: owasp-api-security) - Places object-level authorization failures first and covers property-level exposure, resource consumption and unsafe consumption of third-party APIs - Awareness ranking, not a test standard.
- **professional-guidance** (source: owasp-llm-top10) - Prompt injection and improper output handling risks support treating retrieved content and model output as untrusted at boundaries - LLM threat list; check the current edition.
- **professional-guidance** (source: owasp-cheat-sheets) - Input validation, injection prevention and authorization cheat sheets support allow-list validation and structural sink controls - Community-maintained; individual sheets vary in currency.
- **professional-guidance** (source: mitre-capec) - Catalogued attack patterns (parameter tampering, injection, SSRF) support enumerating what a less trusted caller can attempt - Pattern catalogue, not a control set.
- **e2-recommendation** - The decision tree, the distinction from least privilege, the precedence rules, the failure modes and the metric cautions are E2's own synthesis; the placement of controls must be validated against each system's threat model.
