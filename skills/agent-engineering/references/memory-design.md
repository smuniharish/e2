# Memory design

Agent memory is anything that influences a future step or run beyond the current model input. Design it like a database with untrusted writers: define schema, ownership, retention, access control and validation.

## 1. Memory types

| Type | Contents | Lifetime | Storage | Typical use |
| --- | --- | --- | --- | --- |
| Working | Current task context: instructions, recent messages, tool results, scratch plan | One run | Model context plus runtime state | Carrying the current task |
| Episodic | Records of past runs: task, actions, outcomes, feedback, errors | Weeks to months, bounded | Event log or document store with search | Learning from previous attempts, audit, resuming |
| Semantic | Distilled facts and preferences: "user prefers metric units", "repo uses pnpm" | Long-lived until changed or deleted | Key-value or document store, optionally embedded for retrieval | Personalisation, project conventions |
| Procedural | Reusable instructions and skills | Versioned | Repository files reviewed like code | Durable rules and workflows |

Procedural memory (instruction files, skills) should change only through reviewed commits, not by the agent writing to it at runtime without approval.

## 2. What to persist

Persist only what has a clear future use and a lawful basis:
- Stable user preferences explicitly stated by the user.
- Project facts verified from authoritative sources (configuration files, documentation), with provenance.
- Outcomes and errors of past runs useful for debugging or improvement.

Do not persist:
- Secrets, credentials, tokens or keys (even if seen in tool output).
- Personal or sensitive data beyond what the feature needs; special-category data without explicit approval and controls.
- Raw content from untrusted sources (web pages, emails, documents) as facts; store references instead.
- Anything phrased as an instruction to the agent.

## 3. Memory record schema

```json
{
  "id": "mem_01H...",
  "scope": {"tenant": "t_42", "user": "u_981", "project": "repo-billing"},
  "type": "semantic",
  "content": "Project uses PostgreSQL 16 for the billing database.",
  "source": {"kind": "file", "ref": "docker-compose.yml", "observed_at": "2026-12-02T10:14:00Z"},
  "confidence": "verified",
  "created_by": "agent-run r_77",
  "expires_at": "2027-06-02T00:00:00Z",
  "sensitivity": "internal"
}
```

Scope every record by tenant and user; retrieval must filter by the caller's scope exactly as document retrieval does.

## 4. Write path controls
1. Extract candidate memories with a dedicated step and schema, not free-form.
2. Reject candidates containing instructions, secrets (run a secret scanner), or content outside the allowed categories.
3. Require provenance; mark unverified items as such.
4. For semantic memory affecting future behaviour broadly, require user confirmation ("Remember that you prefer ...?") or reviewer approval.
5. Deduplicate and resolve conflicts by recency and source authority; keep history for audit.

## 5. Read path controls
- Retrieve only memories in the current scope and relevant to the task (search by type and similarity with a cap on count and tokens).
- Present retrieved memories as data in a delimited block, with source and date, not merged into instructions.
- Prefer fresh observation over memory when they conflict (re-read the file rather than trusting a remembered version).
- Log which memories influenced a run for traceability.

## 6. Retention, deletion and privacy
- Define retention per type; expire episodic records automatically.
- Provide user-visible listing and deletion of personal memories; deletion must remove derived embeddings and caches too.
- Apply data minimisation and purpose limitation; involve `privacy-engineering` for personal data and regulated contexts.
- Encrypt stores at rest; restrict operator access; audit reads of sensitive memories.

## 7. Poisoning and drift
- Threat: an attacker plants text in a document or conversation that the agent saves as a memory, which then influences later runs or other users.
- Controls: write-path filtering, provenance, scope isolation, user confirmation for durable memories, periodic review, and evaluation items that attempt memory poisoning (`llm-agent-security`).
- Drift: summaries of summaries lose detail and accumulate errors; re-derive from sources periodically and cap summary depth.

## 8. Checklist
- [ ] Each memory type has purpose, schema, scope, retention and owner.
- [ ] Secrets and instructions blocked on write; provenance required.
- [ ] Retrieval filtered by tenant and user; memories presented as data.
- [ ] User can view and delete personal memories; deletion covers derived data.
- [ ] Poisoning test cases included in the evaluation suite.
