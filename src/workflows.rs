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
///
/// Step activities, gate names/criteria and roles come from the playbook; process-specific
/// semantics (owners, completion criteria, failure handling, transitions, risk-based gates)
/// come from `playbooks/semantics/<process>.json`. Consistency is checked by [`semantics_errors`].
pub fn generate(root: &Path) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::new();
    let catalog = read_json(&root.join("playbooks/catalog.json"))?;
    let processes = catalog["processes"].as_array().cloned().unwrap_or_default();
    for p in &processes {
        let pid = disp(p.get("id"));
        if !KEBAB.is_match(&pid) {
            return Err(format!("invalid process id: {pid}"));
        }
        let body = read(&root.join("playbooks").join(format!("{pid}.md")))?;
        let parsed = parse_playbook(&body);
        let sem = read_json(&root.join("playbooks/semantics").join(format!("{pid}.json")))
            .map_err(|e| format!("{pid}: process semantics required: {e}"))?;
        let sem_steps = sem["steps"].as_array().cloned().unwrap_or_default();
        let steps: Vec<Value> = parsed
            .steps
            .iter()
            .map(|(n, activity)| {
                let s = sem_steps
                    .iter()
                    .find(|s| s["step"].as_u64() == Some(*n))
                    .cloned()
                    .unwrap_or(Value::Null);
                json!({
                    "step": n,
                    "activity": activity,
                    "owner_role": s["owner_role"],
                    "inputs": s["inputs"],
                    "outputs": s["outputs"],
                    "completion_criteria": s["completion_criteria"],
                    "on_failure": s["on_failure"],
                    "next": s["next"],
                })
            })
            .collect();
        let sem_gates = sem["gates"].as_array().cloned().unwrap_or_default();
        let gates: Vec<Value> = parsed
            .gates
            .iter()
            .map(|(name, criterion)| {
                let g = sem_gates
                    .iter()
                    .find(|g| disp(g.get("gate")) == *name)
                    .cloned()
                    .unwrap_or(Value::Null);
                json!({
                    "gate": name,
                    "criterion": criterion,
                    "after_step": g["after_step"],
                    "risk_tier": g["risk_tier"],
                    "approval_required": g["approval_required"],
                    "approver": g["approver"],
                    "rationale": g["rationale"],
                    "conditions": g["conditions"],
                    "on_reject": g["on_reject"],
                })
            })
            .collect();
        let roles: Vec<Value> = parsed
            .roles
            .iter()
            .map(|(r, a)| json!({"role": r, "accountability": a}))
            .collect();
        let spec = json!({
            "schema_version": "2.0",
            "process_id": pid,
            "title": p["title"],
            "lifecycle_status": "reference_workflow",
            "trigger": p["trigger"],
            "outcome": p["outcome"],
            "applicability": "Select only after confirming entity, jurisdiction, sector, scope, policy and risk tier.",
            "required_inputs": sem["required_inputs"],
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
            "exception_handling": sem["exception_handling"],
            "agent_permissions": sem["agent_permissions"],
            "completion_record": sem["completion_record"]
        });
        let text = serde_json::to_string_pretty(&spec).map_err(|e| e.to_string())? + "\n";
        out.push((pid, text));
    }
    Ok(out)
}

/// Steps, gates and roles parsed from a playbook's Markdown sections.
pub struct Playbook {
    pub steps: Vec<(u64, String)>,
    pub gates: Vec<(String, String)>,
    pub roles: Vec<(String, String)>,
}

pub fn parse_playbook(body: &str) -> Playbook {
    let bullet = Regex::new(r"^\s*-\s*\*\*(.+?):\*\*\s*(.+)").unwrap();
    let step = Regex::new(r"^\s*(\d+)\.\s+(.+)").unwrap();
    let part = |heading: &str| section(body, heading, true).unwrap_or("").to_string();
    let pairs = |heading: &str| -> Vec<(String, String)> {
        part(heading)
            .lines()
            .filter_map(|l| bullet.captures(l))
            .map(|c| (c[1].trim().to_string(), c[2].trim().to_string()))
            .collect()
    };
    Playbook {
        steps: part("## End-to-end workflow")
            .lines()
            .filter_map(|l| step.captures(l))
            .map(|c| (c[1].parse().unwrap_or(0), c[2].trim().to_string()))
            .collect(),
        gates: pairs("## Decision gates and human approvals"),
        roles: pairs("## Accountable roles"),
    }
}

const FAILURE_ACTIONS: &[&str] = &[
    "rework",
    "retry",
    "escalate",
    "compensate",
    "block",
    "abort",
];
const RISK_TIERS: &[&str] = &["low", "medium", "high"];

/// Checks a process semantics file against its playbook: every step and gate is covered,
/// transitions resolve, failure handling is explicit and high-risk gates need approval.
pub fn semantics_errors(pid: &str, playbook: &Playbook, sem: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    let at = |m: String| format!("{pid} semantics: {m}");
    let steps = sem["steps"].as_array().cloned().unwrap_or_default();
    let numbers: Vec<u64> = steps.iter().filter_map(|s| s["step"].as_u64()).collect();
    let expected: Vec<u64> = playbook.steps.iter().map(|(n, _)| *n).collect();
    if numbers != expected {
        errors.push(at(format!(
            "steps {numbers:?} must match the playbook's numbered steps {expected:?}"
        )));
    }
    if sem["process_id"].as_str() != Some(pid) {
        errors.push(at("process_id mismatch".into()));
    }
    if crate::util::len_of(sem.get("required_inputs")) < 2 {
        errors.push(at(
            "needs at least two process-specific required_inputs".into()
        ));
    }
    let valid: BTreeSet<u64> = expected.iter().copied().collect();
    let mut criteria = BTreeSet::new();
    let mut conditional = 0;
    let duration = Regex::new(r"^P(\d+[YMWD])*(T(\d+[HMS])+)?$").unwrap();
    for s in &steps {
        let n = s["step"].as_u64().unwrap_or(0);
        // Role names can be short acronyms (CFO); criteria must be observable statements.
        for (key, min) in [("owner_role", 2), ("completion_criteria", 20)] {
            if s[key].as_str().is_none_or(|v| v.trim().len() < min) {
                errors.push(at(format!("step {n}: missing {key}")));
            }
        }
        if !criteria.insert(disp(s.get("completion_criteria"))) {
            errors.push(at(format!(
                "step {n}: completion_criteria duplicates another step"
            )));
        }
        if !truthy(s.get("outputs")) {
            errors.push(at(format!("step {n}: missing outputs")));
        }
        let f = &s["on_failure"];
        let action = f["action"].as_str().unwrap_or("");
        if !FAILURE_ACTIONS.contains(&action) {
            errors.push(at(format!(
                "step {n}: on_failure.action must be one of {FAILURE_ACTIONS:?}"
            )));
        }
        if action == "compensate" && !truthy(f.get("compensation")) {
            errors.push(at(format!(
                "step {n}: compensate requires a compensation action"
            )));
        }
        if matches!(action, "escalate" | "block") && !truthy(f.get("escalate_to")) {
            errors.push(at(format!("step {n}: {action} requires escalate_to")));
        }
        if let Some(t) = f["timeout"].as_str()
            && !duration.is_match(t)
        {
            errors.push(at(format!(
                "step {n}: timeout must be an ISO 8601 duration"
            )));
        }
        let next = s["next"].as_array().cloned().unwrap_or_default();
        if next.is_empty() {
            errors.push(at(format!("step {n}: missing next transition")));
        }
        for t in &next {
            let ok = match &t["to"] {
                Value::String(v) => v == "end",
                Value::Number(v) => v.as_u64().is_some_and(|v| valid.contains(&v)),
                _ => false,
            };
            if !ok {
                errors.push(at(format!(
                    "step {n}: transition to unknown step {}",
                    t["to"]
                )));
            }
            if t["when"].as_str().is_some_and(|w| w != "always") {
                conditional += 1;
            }
        }
    }
    if conditional == 0 {
        errors.push(at(
            "no conditional transition; model rework, rejection or exit paths".into(),
        ));
    }
    let gates = sem["gates"].as_array().cloned().unwrap_or_default();
    let sem_names: BTreeSet<String> = gates.iter().map(|g| disp(g.get("gate"))).collect();
    let playbook_names: BTreeSet<String> = playbook.gates.iter().map(|(g, _)| g.clone()).collect();
    if sem_names != playbook_names {
        errors.push(at(format!(
            "gates {} must match the playbook gates {}",
            list(&sem_names),
            list(&playbook_names)
        )));
    }
    for g in &gates {
        let name = disp(g.get("gate"));
        let tier = g["risk_tier"].as_str().unwrap_or("");
        if !RISK_TIERS.contains(&tier) {
            errors.push(at(format!(
                "gate {name}: risk_tier must be low, medium or high"
            )));
        }
        if !g["after_step"].as_u64().is_some_and(|s| valid.contains(&s)) {
            errors.push(at(format!("gate {name}: after_step must name a step")));
        }
        let approval = g["approval_required"].as_bool();
        if approval.is_none() {
            errors.push(at(format!(
                "gate {name}: approval_required must be true or false"
            )));
        }
        if tier == "high" && approval != Some(true) {
            errors.push(at(format!(
                "gate {name}: a high-risk gate requires human approval"
            )));
        }
        if approval == Some(true) && !truthy(g.get("approver")) {
            errors.push(at(format!(
                "gate {name}: approval requires an approver role"
            )));
        }
        for key in ["criterion", "rationale"] {
            if !truthy(g.get(key)) {
                errors.push(at(format!("gate {name}: missing {key}")));
            }
        }
    }
    for key in ["exception_handling", "completion_record"] {
        if crate::util::len_of(sem.get(key)) < 2 {
            errors.push(at(format!("{key} needs process-specific entries")));
        }
    }
    if crate::util::len_of(sem["agent_permissions"].get("must_not")) < 2 {
        errors.push(at(
            "agent_permissions.must_not needs process-specific prohibitions".into(),
        ));
    }
    errors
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
    // A skipped step (a branch not taken) closes its position in the sequence but must say why.
    for row in step_records {
        if row.get("status").and_then(Value::as_str) == Some("skipped")
            && !truthy(row.get("evidence"))
        {
            errors.push(format!(
                "step {}: skipped step requires evidence of the branch decision",
                disp(row.get("step"))
            ));
        }
    }
    let completed: Vec<Option<i64>> = step_records
        .iter()
        .filter(|r| {
            matches!(
                r.get("status").and_then(Value::as_str),
                Some("completed" | "skipped")
            )
        })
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
        let high_risk = workflow["decision_gates"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|g| disp(g.get("gate")) == name && g["risk_tier"] == "high");
        if decision == Some("not_applicable") && high_risk && !truthy(row.get("rationale")) {
            errors.push(format!(
                "{name}: a high-risk gate marked not_applicable requires a rationale"
            ));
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
            errors.push(
                "completed instance must have every workflow step completed or skipped".into(),
            );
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
