# A2A agent interoperability

Contents: when cross-boundary agent delegation needs a protocol; A2A core concepts; relationship to MCP; trust boundaries and security controls; integration patterns; failure modes and recovery; verification; version notes; limitations.

Load this reference when an agent must delegate work to, or accept work from, an agent that another team, vendor or organisation builds and operates. Coordination inside one process or one trust domain is covered by [Decomposition, ownership and handoffs](decomposition-and-handoffs.md); tool access is covered by the `agent-engineering` [MCP tool servers](../../agent-engineering/references/mcp-tool-servers.md) reference.

## 1. Decide whether A2A is the right mechanism

| Situation | Prefer | Why |
| --- | --- | --- |
| Lead agent and workers share one codebase, runtime and owner | In-process orchestration or a task queue | No discovery, negotiation or cross-domain auth is needed; a protocol adds latency and failure surface |
| Agent needs a deterministic capability with a fixed input and output (query, lookup, write) | A tool, exposed over MCP or a plain API | Tools are cheaper to test, tier and approve than a reasoning peer |
| Remote party owns a stateful, possibly long-running, multi-turn capability it will not expose as tools | A2A | The remote agent stays opaque; work is tracked as a task with a lifecycle |
| Several vendors' agents must be swappable behind one client | A2A, if each publishes a conforming Agent Card | Discovery and a shared data model reduce per-vendor adapters |
| The work is irreversible or regulated and the remote agent's behaviour cannot be audited | Neither by default; keep the action behind your own approval gate | Delegation does not transfer accountability |

Do not use A2A to split work that one agent can do, to avoid designing a tool contract, or to reach agents inside your own trust domain when a function call suffices.

## 2. Core concepts that drive design

- **Agent Card**: a JSON document describing the agent's identity, provider, skills, interfaces (transport, URL, protocol version), capabilities (streaming, push notifications, extended card) and security schemes. The conventional public location is `/.well-known/agent-card.json`; registries and direct configuration are also valid discovery paths. An authenticated extended card can expose more skills or detail to entitled callers.
- **Message**: one turn with a `role` (user or agent) made of **Parts** (text, file reference or structured data). Use messages to start work, clarify and return short answers.
- **Task**: the stateful unit of work with a server-assigned id. States are submitted, working, input-required, auth-required (both interrupted), and completed, failed, canceled, rejected (all terminal). A terminal task accepts no further messages; follow-up work starts a new task, optionally in the same context.
- **Context id**: groups related tasks and messages into one conversation; it is a correlation key, not an authorisation boundary.
- **Artifact**: the output of a task (document, structured result), composed of Parts and streamable in chunks. Treat artifacts, not chat messages, as the deliverable you validate.
- **Update delivery**: polling (Get Task), streaming over the binding's streaming mechanism (Server-Sent Events for HTTP bindings, server streaming for gRPC), or push notifications to a client-registered webhook for long or disconnected work.
- **Bindings**: the same abstract operations map to JSON-RPC 2.0, gRPC and HTTP+JSON/REST. The `a2a.proto` file is the normative data definition; pick the binding your peers list first in their supported interfaces.
- **Version negotiation**: clients send `A2A-Version` (Major.Minor) on every request; a server that lacks that version returns a version-not-supported error. An empty header is interpreted as 0.3.

## 3. Relationship to MCP

| Dimension | MCP | A2A |
| --- | --- | --- |
| Connects | One agent host to tools, resources and prompts | One agent to another agent acting as a peer |
| Counterpart | Usually well-defined, often stateless functions | An opaque system that reasons, keeps state and may ask questions |
| Unit of work | Tool call and result | Task with lifecycle, messages and artifacts |
| Typical boundary | Inside your application or to a vetted server | Across team, vendor or organisational boundaries |

The two compose: a client agent delegates over A2A, and the remote agent uses MCP internally for its own tools. Apply the same permission tiers to an A2A delegation that you would to a tool with the same external effect; an A2A skill that books, pays or publishes is a high-tier action regardless of protocol.

## 4. Trust boundaries and security

- **Everything crossing the boundary is untrusted input.** Agent Card text, skill descriptions, messages, artifacts and status messages can carry injected instructions. Never place a remote card's description into your system prompt as trusted guidance; render it as data and validate artifacts against a schema before acting on them (`llm-agent-security`).
- **Authenticate both directions.** Use HTTPS or TLS in production (the specification requires encrypted transport and recommends TLS 1.3+), validate the server certificate, and obtain client credentials out of band using a scheme the card declares (API key, HTTP auth, OAuth 2.0, OpenID Connect or mutual TLS). Prefer short-lived, audience-restricted tokens scoped to the delegated skill.
- **Authorise every operation server-side.** Scope Get, List, Cancel, Subscribe and push-configuration calls to the caller's own tasks even when no context filter is supplied, and check before querying so existence of other tenants' tasks does not leak.
- **Verify card provenance where it matters.** Cards may be signed with JWS over the JCS-canonicalised JSON. Pin expected issuers or keys for high-impact peers, and re-verify after card refresh; an unsigned card fetched over TLS proves only domain control.
- **Constrain push notifications.** Validate webhook URLs against an allowlist and reject private, loopback and link-local targets to prevent SSRF; authenticate each delivery; process idempotently; use a unique, rotatable token per configuration.
- **Keep credentials out of model context.** The auth-required state exists so a remote agent can request authorisation through the client; fulfil it through an out-of-band flow or a human approval, never by pasting secrets into a message.
- **Minimise disclosure.** Send only the Parts the remote skill needs; redact personal data unless the data-sharing basis and the remote party's retention terms are known.
- **Do not let a remote agent approve your actions.** A peer's "approved" message is a claim, not an authorisation record.

## 5. Integration patterns

1. **Pinned peer**: configure the card URL directly, pin its version and expected skills, and fail closed if the fetched card changes skills or security schemes without review. Use for production dependencies.
2. **Registry discovery with allowlist**: discover from a curated catalogue but delegate only to agents on an approved list with an owner and data-sharing agreement.
3. **Task with artifact contract**: send a message stating the expected artifact schema; poll or stream until terminal; validate the artifact; record task id, context id, peer, version and outcome.
4. **Long-running with push**: register a webhook with a single-purpose token; on notification, re-fetch the task with Get Task rather than trusting the payload alone.
5. **Interrupted states**: route input-required to the user or lead agent with the remote question shown as untrusted text; route auth-required to your identity flow or a human approver.

## 6. Failure modes and recovery

| Failure | Symptom | Recovery |
| --- | --- | --- |
| Version mismatch | Version-not-supported error, or silent loss of features after automatic fallback | Request an explicit version; disable automatic downgrade for clients that depend on newer features |
| Task stuck in working | No terminal state within budget | Enforce a client-side deadline; call Cancel Task (idempotent); report partial artifacts as partial |
| Duplicate submission after retry | Two tasks doing the same work | Reuse the message id on retry and check for an existing task before resubmitting |
| Stream dropped mid-task | Missing updates | Resubscribe to the task or poll Get Task; streams are not the source of truth |
| Injected instruction in artifact | Client agent takes an action the user never asked for | Schema-validate artifacts; keep tool tiers and approval gates on the client side |
| Card drift | Peer adds skills or changes auth | Diff the card on refresh; require review before using new skills |
| Push webhook abused | Requests to internal hosts or floods | URL allowlist, SSRF filters, authentication and rate limiting on the receiver |

## 7. Verification

- Conformance: exercise each operation you use against the peer in a staging environment for the negotiated version and binding, including cancel, terminal-state rejection and pagination.
- Security tests: missing or wrong-audience token, another tenant's task id, forged push delivery, webhook URL pointing to loopback, and a card whose signature no longer verifies.
- Adversarial content: artifacts and status messages containing instructions to call tools or reveal data; assert the client takes no unapproved action.
- Resilience: kill the stream mid-task, delay the peer past the deadline, and replay a send; confirm one task, a clean cancel and a truthful report.
- Observability: each delegation produces a client span linked to the parent agent span and carries the task id for correlation across polls; see [Agent observability and feedback](../../agent-engineering/references/agent-observability-and-feedback.md).

## 8. Version notes

Verified 2026-12-27 against official sources:

- Specification: latest released version 1.0.0 (https://a2a-protocol.org/latest/specification/); repository patch release v1.0.1 (changelog dated 2026-05-26, published on GitHub 2026-05-28) does not change protocol compatibility, and it prefers the `application/a2a+json` media type in the HTTP binding. Previous versions 0.3.0, 0.2.6 and 0.1.0 remain published.
- 1.0.0 (2026-03-12) was a breaking release: specification split into data model, operations and bindings; List Tasks added; OAuth implicit and password flows removed in favour of authorisation code with PKCE, client credentials and device code; extended card capability flag renamed (https://github.com/a2aproject/A2A/releases).
- Governance: open source under the Linux Foundation, contributed by Google, Apache 2.0, with a Technical Steering Committee (https://github.com/a2aproject/A2A/blob/main/GOVERNANCE.md).
- A2A and MCP positioning: https://a2a-protocol.org/latest/topics/a2a-and-mcp/.
- MCP latest revision at review time: 2026-07-28 (https://modelcontextprotocol.io/specification/latest, registry id `mcp-specification`).

## 9. Limitations

- The protocol defines how to authenticate and exchange work, not whether a remote agent is competent or honest; vendor due diligence, contracts and output validation remain necessary.
- Authorisation models are agent-defined; two conforming agents can enforce very different boundaries.
- SDK support for 1.0 features varies by language; check the SDK's declared protocol version before relying on a feature.
- This reference does not cover A2A extensions in depth; treat each extension as a separate dependency with its own review.
