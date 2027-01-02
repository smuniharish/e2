# MCP tool servers

Load this reference when building, reviewing or securing a Model Context Protocol (MCP) server that exposes tools, resources or prompts to an agent host. It covers protocol-independent design choices and the security rules that matter most. It does not replace the specification: the protocol changes between dated revisions, so confirm the revision your host and SDK implement before relying on any message-level detail.

## Version awareness

- Record the specification revision and SDK version the server targets. Revision 2026-07-28 removed protocol-level sessions and the `initialize` handshake from the core flow and moved server-to-client interactions (sampling, elicitation, roots) into results; servers written against 2025 revisions behave differently.
- HTTP+SSE (2024-11-05) is superseded by Streamable HTTP. Do not build new servers on the old transport; support it only where a named client requires it, and test the compatibility path.
- When a host supports several revisions, test each one the server claims to support rather than assuming backward compatibility.

## Tool design

| Decision | Guidance |
|---|---|
| Granularity | One tool per user-meaningful action. Avoid a generic `execute` or `query` tool that accepts arbitrary commands; it defeats permission tiers and approval gates. |
| Names and descriptions | Use stable, specific names. Describe when to use the tool, what it changes and what it returns. Treat descriptions as part of the security surface: they are read by the model. |
| Input schema | Typed, bounded fields with per-field descriptions, enums for closed sets and limits on lengths, counts and ranges. Validate on the server; the schema advertised to the client is not enforcement. |
| Output | Return structured content when the consumer parses it, with a concise text rendering for models. Paginate large lists and cap response size; an unbounded result can exhaust the host's context. |
| Side-effect hints | Mark tools as read-only, destructive, idempotent or open-world where the protocol supports annotations. Hints help hosts choose approval prompts; they are advisory and never replace server-side authorization. |
| Errors | Report execution failures (invalid arguments, upstream failure, not found) inside the tool result so the model can see and react to them. Reserve protocol-level errors for malformed requests or unknown methods. Never put secrets or stack traces in either. |
| Cancellation and time limits | Honour cancellation (a cancel notification on stdio; a closed response stream on Streamable HTTP) and enforce your own timeouts on upstream calls. |

## Transport choice

- **stdio** suits a single local client that launches the server. Stdout is the protocol channel: write only protocol messages there and send all logs to stderr. One stray print corrupts the stream.
- **Streamable HTTP** suits shared or remote servers. It needs everything an HTTP API needs: authentication, authorization per tool and per resource, TLS, rate limits, request size limits and audit logs.
- For local HTTP servers, bind to loopback rather than all interfaces, and validate the `Origin` header on every request, rejecting invalid origins with HTTP 403. Without this, a web page can reach the server through DNS rebinding.

## Trust boundaries

- Treat everything the server returns as untrusted input to the model: fetched web pages, documents, issue comments and database rows can contain injected instructions. Label or isolate third-party content and keep it out of tool descriptions.
- Treat the client's self-reported identity and capabilities as claims, not authentication. Authorize with credentials the server verifies.
- Give the server the narrowest upstream credentials that its tools need. Do not pass the user's broad token through to every tool; scope tokens per tool or per action where the upstream API allows it.
- Do not collect secrets through free-form model-visible prompts or form elicitation. Use an out-of-band authorization flow so credentials never enter the model context.
- Advertise only the capabilities the server implements. A server that claims to send change notifications it never sends misleads clients.
- Pin and review third-party MCP servers like any other dependency: provenance, maintainer, permissions requested and update policy. A server update can change tool descriptions and behaviour without any change on the client.

## Build workflow

1. **Define the tasks first.** Write down the user tasks the server must enable and the upstream API or data behind each. Design tools around those tasks, not around the upstream endpoint list.
2. **Confirm the revision.** Read the current specification and changelog and the SDK release notes, and record the revision targeted. Under 2026-07-28 that includes answering `server/discover`, handling each request without relying on a protocol session, returning input requests in results rather than sending server-initiated requests, and listing tools in a deterministic order.
3. **Design the tool surface** using the table above: names, descriptions, bounded input schemas, structured output, annotations, error results and pagination. Start with the smallest set of tools and capabilities that covers the tasks.
4. **Implement with least privilege**: per-tool upstream scopes, server-side validation and authorisation, time limits and size caps.
5. **Test the contract and transports** (Verification items 1 to 4).
6. **Build a task-specific evaluation set**: 10 or more realistic, independent questions or tasks that need several tool calls, each with a single verifiable answer or end state, run read-only where possible. Include tasks that need pagination, an error recovery and a refusal of an out-of-scope request. Record which tools the model called, whether it reached the expected answer and where it went wrong.
7. **Iterate** on names, descriptions and output shape using evaluation failures, then rerun the same set. Keep it as a regression suite for later revisions.

## Verification

1. Contract tests per tool: valid input, each invalid-input class, upstream failure, empty result and oversized result.
2. A real client over each transport the server supports, plus a protocol inspector, to confirm framing, error shape and cancellation.
3. For stdio, a test that fails if anything other than protocol messages reaches stdout.
4. For HTTP, tests for a missing or forged `Origin`, missing credentials, a valid credential for the wrong tenant, and a request over the size limit.
5. An evaluation set of realistic tasks run read-only first, checking that the model picks the right tool and recovers from tool errors.
6. A permission review that maps each tool to its side effects and approval tier in `permissions-approvals-budgets.md`.

## Common failure modes

- Logging to stdout from a stdio server, or a dependency that prints a banner on import.
- A tool that "succeeds" with an empty result on upstream failure, so the model reports a confident wrong answer.
- Relying on annotations or client-side confirmation as the only control on destructive tools.
- Exposing an HTTP server on all interfaces during development with no origin check or authentication.
- Copying SDK examples from an older revision without checking what changed.
