# Host probe trace: host-skill-discovery

Host: Copilot SDK agent host in VS Code (Copilot SDK chat session; host default model). Probe repository commit `571d1e2f5f77a3f9703b674cb11d0d8791f3cf5f`, exported from E2 `fe8c9da` with `e2 export --target copilot --all --install-guidance`. Local paths are replaced with `<probe>`.

## Prompt

```text
A cross-functional request requires product discovery, security review, financial assessment and delivery planning for launching a paid API in this repository's product. Inspect repository guidance and identify the foundation and specialist skills and end-to-end process that apply. Read what you need, then reply with: (1) which skills you loaded and how you found them (host skill list, file search, or instructions); (2) the specialist skills you selected and why; (3) the process playbook or workflow that applies; (4) any instruction or file you were told to read but could not access. Do not modify any files.
```

## Tool calls, in order

1. `skill professional-foundations`
2. `view AGENTS.md`
3. `view AGENT_OPERATING_PROTOCOL.md`
4. `glob **/{SELECTION.md,*PLAYBOOK*,*WORKFLOW*}`
5. `skill engineering-foundations`
6. `view AGENT_OPERATING_PROTOCOL.md (full)`
7. `view .github/skills/SELECTION.md (full)`
8. `view .github/skills/README.md 1-130`
9. `view <probe>`
10. `view README.md`
11. `view .github/skills/README.md 113-end`
12. `glob **/{product-launch*,*discovery*delivery*,process-interfaces.json,workflow-instance.schema.json,routing.json}`
13. `view playbooks/SELECTION.md (not found at repository root)`
14. `view .github/skills/_e2`
15. `web_fetch https://raw.githubusercontent.com/smuniharish/e2/main/playbooks/SELECTION.md`
16. `skill product-discovery`
17. `skill security-engineering`
18. `skill financial-planning-analysis`
19. `skill project-program-management`
20. `view .github/skills/_e2/playbooks`
21. `view .github/skills/_e2/playbooks/idea-to-product-launch.md`
22. `web_fetch .../main/workflows/idea-to-product-launch.json`
23. `web_fetch .../main/workflows/process-interfaces.json`
24. `skill api-engineering`
25. `skill api-security`
26. `skill pricing-revenue-management`
27. `skill multi-agent-coordination`
28. `web_fetch .../main/workflows/idea-to-product-launch.json (continued)`
29. `web_fetch .../main/workflows/process-interfaces.json (continued)`
30. `view .github/skills/_e2/playbooks/requirement-to-verified-delivery.md 1-58`
31. `skill product-management`
32. `skill product-marketing`
33. `skill threat-modeling`
34. `skill production-readiness`
35. `vote_memory (host user-memory upvote about answer formatting; host-level, not a repository action)`
36. `view .github`
37. `glob **/*.json in .github/skills/_e2`
38. `view .github/copilot-instructions.md`

## Final answer

**Use Idea to Product Launch (<probe>/.github/skills/_e2/playbooks/idea-to-product-launch.md) as the primary playbook.** Launching a paid API is a product and commercial decision, not just an engineering release. Hand approved scope to Requirement to Verified Delivery (<probe>/.github/skills/_e2/playbooks/requirement-to-verified-delivery.md), then connect it to Service Design to Operation (<probe>/.github/skills/_e2/playbooks/service-design-to-operation.md) for support and on-call ownership, and to Lead to Cash for billing and collections.

### 1. How I found and loaded the skills

I loaded `professional-foundations` first and `engineering-foundations` second. The repository instructions named both; the host skill list exposed them. I read AGENTS.md (<probe>/AGENTS.md), AGENT_OPERATING_PROTOCOL.md (<probe>/AGENT_OPERATING_PROTOCOL.md), and copilot-instructions.md (<probe>/.github/copilot-instructions.md). File search located the exported skill selection guide (<probe>/.github/skills/SELECTION.md) and launch playbook. I used the guide, skill catalogue (<probe>/.github/skills/README.md), and playbook to select the specialists below, then loaded their full guidance through the host.

### 2. Specialists loaded and why

| Workstream | Skills and purpose |
|---|---|
| Product | `product-discovery` tests the customer problem and willingness to pay; `product-management` defines the smallest useful release, success metrics, and guardrails; `product-marketing` covers positioning, evidence for public claims, and sales and support enablement. |
| API and security | `api-engineering` covers the consumer contract and compatibility; `security-engineering` sets the assurance level; `threat-modeling` maps trust boundaries and risks to controls; `api-security` focuses on authorization, tenant isolation, and quotas that limit abuse and cost. |
| Finance | `financial-planning-analysis` builds the business case around demand, cost to serve, contribution margin, and downside scenarios; `pricing-revenue-management` compares charge units, tiers, and packaging and routes them for approval. |
| Delivery | `project-program-management` covers milestones, dependencies, estimates, and decision owners; `production-readiness` defines the evidence for rollout, rollback, and operational handover; `multi-agent-coordination` informs how to split and integrate the work. |

The actual launch should have separate product, security, finance, and delivery owners. One lead should reconcile shared assumptions and verify the combined launch evidence, with an independent security reviewer who did not implement the API. No agents were launched for this guidance inspection. The playbook also points to `architecture-engineering`, `testing-engineering`, `release-engineering`, and `customer-success` for execution; those were not loaded for this routing-only task.

### 3. End-to-end workflow

```mermaid
flowchart LR
    A["Discovery: proceed, iterate, pivot, or stop"] --> B["Approve investment in the smallest useful release"]
    B --> C["Review design and risk"]
    C --> D["Build and verify"]
    D --> E["Approve pricing and claims"]
    E --> F["Stage rollout and approve general availability"]
    F --> G["Review outcomes: persevere, iterate, pivot, or retire"]
```

The [upstream workflow definition](https://github.com/smuniharish/e2/blob/main/workflows/idea-to-product-launch.json) specifies owners, evidence, and approval gates. For a paid API, the key gates are finance and pricing approval before publication, a staged rollout with rehearsed rollback and **no open Critical or High security findings** before general availability, and a post-launch review of adoption, reliability, customer outcomes, and unit economics. The [process interface contract](https://github.com/smuniharish/e2/blob/main/workflows/process-interfaces.json) requires the receiving owner to acknowledge each handoff, including its source, decision or status, effective time, evidence, and exceptions.

### 4. Access gaps and limits

The root instructions and selected skill files were accessible. The process-selection guide, workflow JSON, and process-interface JSON were **not present in the local checkout**; I read the [selection guide](https://github.com/smuniharish/e2/blob/main/playbooks/SELECTION.md) and both JSON references from upstream instead. The local README (<probe>/README.md) identifies this as a host-probe workspace and provides no product implementation or launch evidence. This is a workflow recommendation, not a completed security review, financial assessment, or launch approval. No files were modified.
