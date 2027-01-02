# Control Checklist for LLM Applications and Agents

Mark each control Implemented, Partial, Not applicable (with reason) or Missing, and attach evidence. Evidence is a test result, configuration, or code reference, not a statement of intent.

## 1. Prompt injection and untrusted content
| Control | Evidence |
|---|---|
| All non-owner content (user, retrieved, tool output, files, web, email, repository text) treated as data and labelled as such in prompt assembly | Prompt template review |
| Hidden text, zero-width and bidirectional control characters, and active content stripped or neutralised before model input | Unit test with sample payloads |
| Untrusted content cannot choose tools, destinations, recipients or file paths without validation against allow-lists | Integration test |
| Quarantine pattern used where untrusted content and privileged tools coexist (reader output limited to typed fields) | Design document |
| Injection classifiers, if used, are documented as defence in depth, and the system stays safe when they fail | Test with classifier disabled |
| Filters and guardrails tested in every supported language and with encoded variants | Test report |

## 2. Excessive agency and tool security
| Control | Evidence |
|---|---|
| Tool inventory with purpose, owner, scopes, rate limit and approval rule | Inventory file |
| No open-ended tools in privileged contexts (shell, arbitrary HTTP, raw SQL); otherwise sandboxed without credentials and with egress allow-list | Sandbox config |
| Strict parameter schemas (`additionalProperties: false`, length limits, enums, formats) | Schema files, tests |
| Tool calls run with end-user delegated, short-lived, minimally scoped credentials | Token issuance code |
| Downstream services enforce authorization independently of the agent | Negative authorization test |
| Human approval for consequential actions displays exact parameters and cannot be satisfied by model output | Approval flow test |
| Step, recursion and tool-call count limits | Config and test |
| Third-party tool servers and plugins reviewed, pinned and permission-scoped; tool descriptions treated as untrusted | Review record |
| Tool-server transports secured: stdio servers write only protocol messages to stdout; HTTP servers authenticate every request, authorise per tool, validate `Origin` and bind local servers to loopback (see `agent-engineering` MCP tool servers reference) | Transport tests for stdout purity, forged `Origin`, missing and wrong-tenant credentials |
| Skill, plugin and instruction bundles reviewed read-only before install or merge ([Skill bundles and inter-agent messaging](skill-bundle-and-agent-messaging-review.md)) | Review report with verdict and coverage |

## 3. Output handling and exfiltration
| Control | Evidence |
|---|---|
| Output encoded for its sink (HTML, Markdown, shell, SQL, file path, URL) | Code review |
| Raw HTML disabled in rendered output; Markdown sanitised | Renderer config |
| Images only from allow-listed hosts or via proxy; no auto-loading of arbitrary URLs with query strings | Exfiltration test |
| Links display full destination; no auto-follow | UI test |
| Model output never passed to eval, exec, shell or dynamic code loaders | Static search |
| Structured outputs validated against schemas before use | Tests |
| Generated code executed only in sandbox and reviewed before merge | Pipeline config |

## 4. Sensitive information and system prompt
| Control | Evidence |
|---|---|
| No credentials, keys or connection strings in system prompts, context or few-shot examples | Secret scan of prompts |
| System prompt contains no security-critical logic; authorization enforced elsewhere | Design review |
| Context limited to data the current user is entitled to | Authorization test |
| Prompts, completions and retrieved content logged with redaction and retention limits | Logging config |
| Training or fine-tuning data reviewed for personal and secret data; opt-outs honoured | Data review record |

## 5. Retrieval, vectors and memory
| Control | Evidence |
|---|---|
| Permission or tenant filters applied in every retrieval query | Cross-tenant test |
| High-sensitivity tenants or classifications isolated in separate indexes | Architecture |
| Ingestion validates source, records provenance and scans for hidden instructions | Ingestion pipeline |
| Embeddings treated as sensitive as their source text (inversion risk) | Classification record |
| Persistent memory scoped per user, reviewable and deletable; writes from untrusted content restricted | Memory design |

## 6. Consumption and abuse
| Control | Evidence |
|---|---|
| Input size, output token and wall-clock limits per request | Config |
| Rate limits and spend quotas per user, key and tenant | Gateway config |
| Alerts on cost spikes and anomalous query patterns | Alert definitions |
| Logprobs and logits not exposed unless required | API config |
| Model extraction indicators monitored (systematic high-volume querying) | Detection rule |

## 7. Model and dataset supply chain
| Control | Evidence |
|---|---|
| Weights in non-executable tensor formats; pickle-based formats rejected or loaded only in isolation | Loader config |
| Model and adapter revisions pinned by immutable hash; file hashes verified | Lock file |
| Remote code loading disabled unless reviewed and pinned | Loader flags |
| Licence, origin and intended use recorded for models and datasets | Model inventory |
| Dataset provenance and poisoning checks for fine-tuning data | Data pipeline |
| Model evaluation repeated after any model, adapter or quantisation change | Evaluation report |

## 8. Monitoring and response
| Control | Evidence |
|---|---|
| Tool calls, approvals, denials and retrieved sources logged with correlation ids | Log sample (redacted) |
| Alerts on approval bypass attempts, blocked egress and unusual tool sequences | Alert rules |
| Incident playbook for AI-specific incidents (injection-driven action, data leak, model compromise) | Runbook link |
| Kill switch to disable tools or the agent quickly | Runbook test |

Response when an injection-driven action, leak or model compromise is suspected:
1. Contain: trigger the kill switch for the affected tools or agent, revoke the delegated tokens and any agent credentials in use, and block the egress destinations seen.
2. Preserve: snapshot prompts, retrieved sources, tool-call and approval logs for the affected sessions before retention jobs run; keep redaction in place.
3. Scope: reconstruct every tool call from the correlation ids, list affected users, tenants and records, and find the injected content source (document, page, email, tool server).
4. Reverse what can be reversed: roll back writes, restore deleted records from backup, remove poisoned documents or memory entries and re-index. Sent messages, external calls, payments and data already exfiltrated cannot be recalled; hand them to the security incident and privacy owners, who decide on notification.
5. Re-enable only after the capability that made the injection harmful is removed or gated, and the attack is added to the adversarial suite as a regression case.
