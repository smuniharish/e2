//! Workflow spec generation and validation of recorded workflow executions.
use crate::util::{KEBAB, disp, list, read, read_json, section, truthy};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::Path;

/// Regenerates `workflows/<process>.json` from the playbook catalogue and playbooks.
pub fn build(root: &Path) -> Result<(), String> {
    let specs = generate(root)?;
    for (pid, text) in &specs {
        let path = root.join("workflows").join(format!("{pid}.json"));
        fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    }
    println!("Generated {} workflow specifications", specs.len());
    Ok(())
}

/// Builds every workflow spec in memory as `(process_id, pretty JSON text)` without writing.
pub fn generate(root: &Path) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::new();
    let catalog = read_json(&root.join("playbooks/catalog.json"))?;
    let bullet = Regex::new(r"^\s*-\s*\*\*(.+?):\*\*\s*(.+)").unwrap();
    let step = Regex::new(r"^\s*(\d+)\.\s+(.+)").unwrap();
    let processes = catalog["processes"].as_array().cloned().unwrap_or_default();
    for p in &processes {
        let pid = disp(p.get("id"));
        if !KEBAB.is_match(&pid) {
            return Err(format!("invalid process id: {pid}"));
        }
        let body = read(&root.join("playbooks").join(format!("{pid}.md")))?;
        let part = |heading: &str| section(&body, heading, true).unwrap_or("").to_string();
        let steps: Vec<Value> = part("## End-to-end workflow")
            .lines()
            .filter_map(|l| step.captures(l))
            .map(|c| {
                json!({
                    "step": c[1].parse::<u64>().unwrap_or(0),
                    "activity": c[2].trim(),
                    "completion_criteria": "Activity completed; output and evidence reference recorded; exceptions documented."
                })
            })
            .collect();
        let gates: Vec<Value> = part("## Decision gates and human approvals")
            .lines()
            .filter_map(|l| bullet.captures(l))
            .map(|c| {
                json!({
                    "gate": c[1].trim(),
                    "criterion": c[2].trim(),
                    "approval_required": true,
                    "approver": "Named accountable human with delegated authority"
                })
            })
            .collect();
        let roles: Vec<Value> = part("## Accountable roles")
            .lines()
            .filter_map(|l| bullet.captures(l))
            .map(|c| json!({"role": c[1].trim(), "accountability": c[2].trim()}))
            .collect();
        let spec = json!({
            "schema_version": "1.0",
            "process_id": pid,
            "title": p["title"],
            "lifecycle_status": "reference_workflow",
            "trigger": p["trigger"],
            "outcome": p["outcome"],
            "applicability": "Select only after confirming entity, jurisdiction, sector, scope, policy and risk tier.",
            "required_inputs": ["request_or_trigger", "process_owner", "decision_authority", "scope_and_boundary", "jurisdiction_and_sector", "risk_tier", "applicable_policy_and_contracts", "known_constraints", "evidence_access"],
            "roles": roles,
            "steps": steps,
            "decision_gates": gates,
            "specialist_skills": p["skills"],
            "expected_artifacts": p["artifacts"],
            "measures": p["metrics"],
            "handoff_contract": {
                "required_fields": ["source_record_id", "decision_or_status", "owner", "effective_at", "evidence_location", "exceptions", "receiving_acknowledgement"],
                "rule": "A receiving process must acknowledge ownership, validate completeness and reject or quarantine ambiguous/incomplete handoffs."
            },
            "exception_handling": [
                "Pause affected work when a hard constraint, safety concern, authority gap, material data issue or control failure is detected.",
                "Record the exception, impact, owner, containment, due date and escalation route.",
                "Do not invent missing approvals or evidence. Resume only after the authorized owner resolves or explicitly accepts the exception."
            ],
            "agent_permissions": {
                "may": ["classify and summarize evidence", "draft artifacts", "identify gaps and options", "run reversible checks within granted permissions", "prepare bounded work packages"],
                "must_not": ["self-approve high-impact gates", "make reserved professional determinations", "fabricate evidence or approvals", "execute external, destructive, costly or production-impacting actions without authorization"]
            },
            "completion_record": ["outcome", "decisions", "artifacts_and_locations", "accountable_owners", "evidence_reviewed", "controls_checked", "metrics_and_baseline", "exceptions_and_residual_risks", "assumptions", "not_performed"]
        });
        let text = serde_json::to_string_pretty(&spec).map_err(|e| e.to_string())? + "\n";
        out.push((pid, text));
    }
    Ok(out)
}

/// Checks a recorded execution against its workflow. `Err` is a usage problem; `Ok(false)` is a failed check.
pub fn validate_instance(
    root: &Path,
    workflow_name: &str,
    instance_path: &Path,
) -> Result<bool, String> {
    // Same name rule as skill export: rejects separators and `..`, so the path stays inside workflows/.
    if !KEBAB.is_match(workflow_name) {
        return Err(format!("invalid workflow name: '{workflow_name}'"));
    }
    let workflow_path = root.join("workflows").join(format!("{workflow_name}.json"));
    if !workflow_path.is_file() {
        return Err(format!("unknown workflow: {workflow_name}"));
    }
    let workflow = read_json(&workflow_path)?;
    let instance = read_json(instance_path)?;
    let mut errors: Vec<String> = Vec::new();
    if instance.get("process_id") != workflow.get("process_id") {
        errors.push("process_id does not match workflow".into());
    }
    if !truthy(instance.get("instance_id")) {
        errors.push("instance_id is required".into());
    }
    let status = instance.get("status").and_then(Value::as_str);
    if !matches!(
        status,
        Some("not_started" | "in_progress" | "blocked" | "completed" | "cancelled")
    ) {
        errors.push("invalid status".into());
    }

    let step_ids: BTreeSet<i64> = workflow["steps"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| s["step"].as_i64())
        .collect();
    let empty = Vec::new();
    let step_records = instance
        .get("step_records")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let mut seen: Vec<i64> = Vec::new();
    for row in step_records {
        let n = row
            .get("step")
            .and_then(Value::as_i64)
            .filter(|n| step_ids.contains(n));
        let Some(n) = n else {
            errors.push(format!("unknown step: {}", disp(row.get("step"))));
            continue;
        };
        if seen.contains(&n) {
            errors.push(format!("duplicate step record: {n}"));
        }
        seen.push(n);
        let step_status = row.get("status").and_then(Value::as_str);
        if !matches!(
            step_status,
            Some("pending" | "in_progress" | "completed" | "blocked" | "skipped")
        ) {
            errors.push(format!("step {n}: invalid status"));
        }
        if step_status == Some("completed")
            && (!truthy(row.get("owner")) || !truthy(row.get("evidence")))
        {
            errors.push(format!(
                "step {n}: completed step requires owner and evidence"
            ));
        }
    }
    if !seen.is_sorted() {
        errors.push("step records must be ordered".into());
    }
    let completed: Vec<Option<i64>> = step_records
        .iter()
        .filter(|r| r.get("status").and_then(Value::as_str) == Some("completed"))
        .map(|r| r.get("step").and_then(Value::as_i64))
        .collect();
    if !completed.is_empty() {
        let max = completed.iter().flatten().max().copied().unwrap_or(0);
        if completed != (1..=max).map(Some).collect::<Vec<_>>() {
            errors.push("cannot complete a later step while an earlier step is incomplete".into());
        }
    }

    let gates: BTreeSet<String> = workflow["decision_gates"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|g| disp(g.get("gate")))
        .collect();
    let gate_records = instance
        .get("gate_records")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let mut recorded: HashMap<String, ()> = HashMap::new();
    for row in gate_records {
        let name = disp(row.get("gate"));
        if !gates.contains(&name) {
            errors.push(format!("unknown gate: {name}"));
            continue;
        }
        if recorded.insert(name.clone(), ()).is_some() {
            errors.push(format!("duplicate gate record: {name}"));
        }
        let decision = row.get("decision").and_then(Value::as_str);
        if !matches!(
            decision,
            Some("approved" | "rejected" | "deferred" | "not_applicable")
        ) {
            errors.push(format!("{name}: invalid decision"));
        }
        if decision == Some("approved")
            && !["approver", "evidence", "decided_at"]
                .iter()
                .all(|k| truthy(row.get(*k)))
        {
            errors.push(format!(
                "{name}: approval requires approver, evidence and decided_at"
            ));
        }
    }
    if status == Some("completed") {
        let done: BTreeSet<i64> = completed.iter().flatten().copied().collect();
        if done != step_ids {
            errors.push("completed instance must have every workflow step completed".into());
        }
        let missing: Vec<&String> = gates
            .iter()
            .filter(|g| !recorded.contains_key(*g))
            .collect();
        if !missing.is_empty() {
            errors.push(format!(
                "completed instance missing gate records: {}",
                list(missing)
            ));
        }
        if gate_records.iter().any(|g| {
            matches!(
                g.get("decision").and_then(Value::as_str),
                Some("rejected" | "deferred")
            )
        }) {
            errors.push("cannot mark completed with rejected/deferred gate".into());
        }
        // Every completion field must be present; `not_performed` may legitimately be empty.
        let record = instance.get("completion_record");
        for key in workflow["completion_record"]
            .as_array()
            .into_iter()
            .flatten()
        {
            let key = disp(Some(key));
            let field = record.and_then(|r| r.get(&key));
            if field.is_none() || (key != "not_performed" && !truthy(field)) {
                errors.push(format!(
                    "completed instance missing completion_record.{key}"
                ));
            }
        }
    }
    let required: Vec<String> = workflow["handoff_contract"]["required_fields"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|v| disp(Some(v)))
        .collect();
    for (i, handoff) in instance
        .get("handoffs")
        .and_then(Value::as_array)
        .unwrap_or(&empty)
        .iter()
        .enumerate()
    {
        let missing: Vec<&String> = required
            .iter()
            .filter(|k| *k != "exceptions" && !truthy(handoff.get(k.as_str())))
            .collect();
        if !missing.is_empty() || handoff.get("exceptions").is_none() {
            errors.push(format!(
                "handoff {}: incomplete contract, missing {}",
                i + 1,
                list(missing)
            ));
        }
    }
    if !errors.is_empty() {
        println!("FAIL");
        for e in &errors {
            println!("ERROR: {e}");
        }
        return Ok(false);
    }
    println!(
        "PASS: {} ({}) conforms to {workflow_name}",
        disp(instance.get("instance_id")),
        disp(instance.get("status"))
    );
    println!(
        "NOTE: structural validation does not prove evidence authenticity, approval authority or outcome quality."
    );
    Ok(true)
}
