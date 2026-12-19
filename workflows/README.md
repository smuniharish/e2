# Machine-readable process workflows

This directory turns each of the 20 human-readable playbooks into a structured workflow definition. Each JSON file carries its trigger, outcome, required inputs, accountable roles, ordered steps, approval gates, skill bundle, artifacts, measures, exception behavior, agent permission boundaries and completion report contract.

## Use

1. Select a process with `playbooks/SELECTION.md`; do not assume every process applies.
2. Read the corresponding `playbooks/<process-id>.md` and `workflows/<process-id>.json`.
3. Resolve the entity, sector, jurisdiction, policy, contract, risk tier and approval authority before execution.
4. Create an execution record using `schemas/workflow-instance.schema.json`. Record evidence references, not sensitive payloads, wherever possible.
5. Validate the record:

```bash
python scripts/validate_workflow_instance.py --workflow requirement-to-verified-delivery --instance path/to/instance.json
```

6. Use `workflows/process-interfaces.json` to identify upstream/downstream handoffs. A receiving owner must acknowledge and validate each handoff.

## Runtime boundary

These are orchestration-ready reference specifications, not a workflow engine, scheduler, BPMN model or connector. They define states, gates and contracts for an orchestrator to implement. The validator checks structural integrity and approval-record completeness; it cannot authenticate evidence, verify delegated authority, enforce access controls or execute external actions. Integrators must add durable state, idempotency, retries, timeout/compensation, audit logging, access control and human approval UX appropriate to the deployment.
