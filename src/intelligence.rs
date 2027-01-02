//! Engineering intelligence: pre-adoption gates, technology decision records, quality controls
//! with applicability tiers, and integration assessment. Decision states are derived from gate
//! results; a record may be stricter than the derived state, never more permissive.
use crate::governance::{days, today};
use crate::knowledge::{LANGUAGES, RULES};
use crate::sources::registry_ids;
use crate::util::*;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub const GATES: &str = "intelligence/adoption-gates.json";
pub const CONTROLS: &str = "intelligence/quality-controls.json";
pub const INTEGRATION: &str = "intelligence/integration-assessment.json";
pub const DECISIONS: &str = "intelligence/decisions";

/// Decision states from most to least permissive.
const STATES: &[&str] = &[
    "approved",
    "conditional",
    "insufficient-evidence",
    "rejected",
];
const RESULTS: &[&str] = &["pass", "fail", "unknown", "not-applicable"];
const SEVERITIES: &[&str] = &["critical", "major"];
const KINDS: &[&str] = &[
    "dependency",
    "tool",
    "ci-action",
    "integration",
    "mcp-server",
    "service",
    "model",
];
const TIERS: &[&str] = &["baseline", "recommended", "risk-triggered", "optional"];
const EXCEPTION_FIELDS: &[&str] = &[
    "approved_by",
    "authority",
    "reason",
    "risk_acceptance",
    "scope",
    "expires",
];
/// Words that identify an automated approver; an AI or agent can never grant approval.
const AUTOMATED: &[&str] = &[
    "ai",
    "agent",
    "assistant",
    "bot",
    "copilot",
    "gpt",
    "claude",
    "llm",
    "model",
    "automated",
];

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn rank(state: &str) -> usize {
    STATES
        .iter()
        .position(|x| *x == state)
        .unwrap_or(STATES.len())
}

/// True when a name looks like an AI system or automation rather than an accountable person.
pub fn is_automated(name: &str) -> bool {
    name.to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|w| AUTOMATED.contains(&w))
}

/// The most permissive state the gate results allow. `(severity, result)` per gate. A valid
/// human exception lets a critical failure or unknown proceed as `conditional`, never `approved`.
pub fn derived_state(results: &[(&str, &str)], critical_exception: bool) -> &'static str {
    let critical = |r: &str| results.iter().any(|(s, x)| *s == "critical" && *x == r);
    let major_gap = results
        .iter()
        .any(|(s, x)| *s == "major" && (*x == "fail" || *x == "unknown"));
    if critical("fail") && !critical_exception {
        "rejected"
    } else if critical("unknown") && !critical_exception {
        "insufficient-evidence"
    } else if critical("fail") || critical("unknown") || major_gap {
        "conditional"
    } else {
        "approved"
    }
}

fn check_date(v: &str, what: &str, errors: &mut Vec<String>) -> Option<i64> {
    let d = days(v);
    if d.is_none() {
        errors.push(format!("{what}: '{v}' is not a YYYY-MM-DD date"));
    }
    d
}

fn check_past(v: &str, what: &str, errors: &mut Vec<String>) {
    if let Some(d) = check_date(v, what, errors)
        && d > today()
    {
        errors.push(format!("{what}: {v} is in the future"));
    }
}

struct Context {
    sources: BTreeSet<String>,
    skills: BTreeSet<String>,
    rules: BTreeMap<String, String>,
    toolchain_keys: BTreeSet<String>,
    gates: BTreeMap<String, String>,
    dimensions: Vec<String>,
    mcp_dimensions: Vec<String>,
    dimension_statuses: Vec<String>,
}

fn known_sources(ctx: &Context, ids: Option<&Value>, what: &str, errors: &mut Vec<String>) {
    let ids = str_list(ids);
    if ids.is_empty() {
        errors.push(format!("{what}: sources must be a non-empty list"));
    }
    for id in ids {
        if !ctx.sources.contains(&id) {
            errors.push(format!(
                "{what}: source '{id}' is not in the source registry"
            ));
        }
    }
}

fn unique_ids(items: &[Value], what: &str, errors: &mut Vec<String>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut ids = Vec::new();
    for item in items {
        let id = s(item, "id");
        if !KEBAB.is_match(id) {
            errors.push(format!("{what}: id '{id}' must be kebab-case"));
        } else if !seen.insert(id) {
            errors.push(format!("{what}: duplicate id '{id}'"));
        }
        ids.push(id.to_string());
    }
    ids
}

fn gates_errors(ctx: &Context, doc: &Value, errors: &mut Vec<String>) {
    let gates = doc["gates"].as_array().cloned().unwrap_or_default();
    if gates.is_empty() {
        errors.push(format!("{GATES}: gates must be a non-empty list"));
    }
    unique_ids(&gates, GATES, errors);
    for g in &gates {
        let what = format!("{GATES}: gate {}", s(g, "id"));
        if !SEVERITIES.contains(&s(g, "severity")) {
            errors.push(format!(
                "{what}: severity must be one of {}",
                list(SEVERITIES)
            ));
        }
        for key in ["title", "question", "limitation"] {
            if s(g, key).trim().is_empty() {
                errors.push(format!("{what}: {key} is required"));
            }
        }
        for key in ["covers", "evidence_sources"] {
            if str_list(g.get(key)).is_empty() {
                errors.push(format!("{what}: {key} must be a non-empty list"));
            }
        }
        known_sources(ctx, g.get("sources"), &what, errors);
    }
    for key in STATES {
        if s(&doc["decision_states"], key).is_empty() {
            errors.push(format!("{GATES}: decision_states.{key} must be described"));
        }
    }
    for key in RESULTS {
        if s(&doc["results"], key).is_empty() {
            errors.push(format!("{GATES}: results.{key} must be described"));
        }
    }
}

/// Parses trigger entries: each is a trait or traits joined by '+', all of which must hold.
fn trigger_holds(trigger: &str, traits: &BTreeSet<String>) -> bool {
    trigger.split('+').all(|t| traits.contains(t.trim()))
}

fn controls_errors(ctx: &Context, doc: &Value, errors: &mut Vec<String>) {
    let traits: BTreeSet<String> = doc["traits"]
        .as_object()
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    if traits.is_empty() {
        errors.push(format!("{CONTROLS}: traits must be a non-empty object"));
    }
    for t in TIERS {
        if s(&doc["tiers"], t).is_empty() {
            errors.push(format!("{CONTROLS}: tiers.{t} must be described"));
        }
    }
    let controls = doc["controls"].as_array().cloned().unwrap_or_default();
    unique_ids(&controls, CONTROLS, errors);
    let mut used = BTreeSet::new();
    for c in &controls {
        let what = format!("{CONTROLS}: control {}", s(c, "id"));
        let tier = s(c, "tier");
        if !TIERS.contains(&tier) {
            errors.push(format!(
                "{what}: tier '{tier}' must be one of {}",
                list(TIERS)
            ));
        }
        for key in ["name", "category", "value", "cost", "limitation"] {
            if s(c, key).trim().is_empty() {
                errors.push(format!("{what}: {key} is required"));
            }
        }
        let triggers = str_list(c.get("triggers"));
        match (tier == "baseline", triggers.is_empty()) {
            (true, false) => errors.push(format!("{what}: baseline controls have no triggers")),
            (false, true) => errors.push(format!(
                "{what}: a {tier} control needs triggers that say when it applies"
            )),
            _ => {}
        }
        for t in triggers.iter().flat_map(|t| t.split('+')) {
            used.insert(t.trim().to_string());
            if !traits.contains(t.trim()) {
                errors.push(format!(
                    "{what}: trigger trait '{t}' is not defined in traits"
                ));
            }
        }
        for key in str_list(c.get("toolchain_keys")) {
            if !ctx.toolchain_keys.contains(&key) {
                errors.push(format!(
                    "{what}: toolchain key '{key}' is not used by any language in {LANGUAGES}"
                ));
            }
        }
        for skill in str_list(c.get("skills")) {
            if !ctx.skills.contains(&skill) {
                errors.push(format!("{what}: skill '{skill}' does not exist"));
            }
        }
        for rule in str_list(c.get("related_rules")) {
            if !ctx.rules.contains_key(&rule) {
                errors.push(format!("{what}: related rule {rule} is not in {RULES}"));
            }
        }
        for rule in str_list(c.get("rules")) {
            match ctx.rules.get(&rule).map(String::as_str) {
                None => errors.push(format!("{what}: rule {rule} is not in {RULES}")),
                Some("mandatory") if tier == "recommended" || tier == "optional" => {
                    errors.push(format!(
                        "{what}: rule {rule} is mandatory, so the control cannot be {tier}; use baseline or risk-triggered"
                    ))
                }
                _ => {}
            }
        }
    }
    for t in traits.difference(&used) {
        errors.push(format!(
            "{CONTROLS}: trait '{t}' is not used by any control trigger"
        ));
    }
}

fn integration_errors(ctx: &Context, doc: &Value, errors: &mut Vec<String>) {
    let options = doc["options"].as_array().cloned().unwrap_or_default();
    unique_ids(&options, INTEGRATION, errors);
    for o in &options {
        for key in ["name", "choose_when", "avoid_when"] {
            if s(o, key).trim().is_empty() {
                errors.push(format!(
                    "{INTEGRATION}: option {}: {key} is required",
                    s(o, "id")
                ));
            }
        }
    }
    for (key, items) in [
        ("dimensions", &ctx.dimensions),
        ("mcp_dimensions", &ctx.mcp_dimensions),
    ] {
        if items.is_empty() {
            errors.push(format!("{INTEGRATION}: {key} must be a non-empty list"));
        }
        let unique: BTreeSet<_> = items.iter().collect();
        if unique.len() != items.len() {
            errors.push(format!("{INTEGRATION}: {key} has duplicates"));
        }
    }
    known_sources(ctx, doc.get("sources"), INTEGRATION, errors);
}

/// Evidence must name where it came from: a registered source, a URL, a repository path or a
/// command (text with arguments) whose output was inspected.
fn evidence_source_ok(root: &Path, ctx: &Context, source: &str) -> bool {
    source.starts_with("https://")
        || source.starts_with("http://")
        || source.contains(' ')
        || ctx.sources.contains(source)
        || (!source.contains("..") && root.join(source.trim_end_matches('/')).exists())
}

fn evidence_errors(
    root: &Path,
    ctx: &Context,
    items: Option<&Value>,
    what: &str,
    errors: &mut Vec<String>,
) {
    let items = items.and_then(Value::as_array).cloned().unwrap_or_default();
    if items.is_empty() {
        errors.push(format!("{what}: evidence must be a non-empty list"));
    }
    for e in &items {
        let source = s(e, "source");
        if !evidence_source_ok(root, ctx, source) {
            errors.push(format!(
                "{what}: evidence source '{source}' is not a registered source, URL, existing path or command"
            ));
        }
        check_past(
            s(e, "retrieved"),
            &format!("{what}: evidence retrieved"),
            errors,
        );
        if s(e, "finding").trim().is_empty() {
            errors.push(format!("{what}: evidence needs a finding"));
        }
    }
}

fn person_errors(name: &str, what: &str, errors: &mut Vec<String>) {
    if name.trim().is_empty() {
        errors.push(format!("{what} is required"));
    } else if is_automated(name) {
        errors.push(format!(
            "{what} '{name}' looks like an AI system or automation; only an accountable person can approve"
        ));
    }
}

/// Validates one decision record. Returns errors and warnings.
fn decision_errors(
    root: &Path,
    ctx: &Context,
    file: &str,
    d: &Value,
) -> (Vec<String>, Vec<String>) {
    let (mut errors, mut warnings) = (Vec::new(), Vec::new());
    let id = s(d, "id");
    let what = format!("{DECISIONS}/{file}");
    if format!("{id}.json") != file || !KEBAB.is_match(id) {
        errors.push(format!(
            "{what}: id '{id}' must be kebab-case and match the file name"
        ));
    }
    let kind = s(d, "kind");
    if !KINDS.contains(&kind) {
        errors.push(format!(
            "{what}: kind '{kind}' must be one of {}",
            list(KINDS)
        ));
    }
    for key in ["title", "project", "context", "assessed_by"] {
        if s(d, key).trim().is_empty() {
            errors.push(format!("{what}: {key} is required"));
        }
    }
    for key in ["name", "ecosystem", "version"] {
        if s(&d["subject"], key).trim().is_empty() {
            errors.push(format!("{what}: subject.{key} is required"));
        }
    }
    if str_list(d.get("requirements")).is_empty() {
        errors.push(format!("{what}: requirements must be a non-empty list"));
    }
    check_past(
        s(d, "assessed_on"),
        &format!("{what}: assessed_on"),
        &mut errors,
    );

    let alternatives = d["alternatives"].as_array().cloned().unwrap_or_default();
    if alternatives.is_empty() && s(d, "alternatives_note").trim().is_empty() {
        errors.push(format!(
            "{what}: record the realistic alternatives and why each was rejected, or an alternatives_note explaining why none exist"
        ));
    }
    for a in &alternatives {
        if s(a, "name").trim().is_empty() || s(a, "rejected_because").trim().is_empty() {
            errors.push(format!(
                "{what}: every alternative needs name and rejected_because"
            ));
        }
    }

    let gates = d["gates"].as_object().cloned().unwrap_or_default();
    let mut results = Vec::new();
    for (gate, severity) in &ctx.gates {
        let Some(g) = gates.get(gate) else {
            errors.push(format!("{what}: gate '{gate}' has no result (use not-applicable with a reason if it does not apply)"));
            continue;
        };
        let result = s(g, "result");
        let gw = format!("{what}: gate {gate}");
        if !RESULTS.contains(&result) {
            errors.push(format!(
                "{gw}: result '{result}' must be one of {}",
                list(RESULTS)
            ));
            continue;
        }
        if result == "not-applicable" {
            if s(g, "reason").trim().is_empty() {
                errors.push(format!("{gw}: not-applicable needs a reason"));
            }
        } else {
            evidence_errors(root, ctx, g.get("evidence"), &gw, &mut errors);
        }
        results.push((severity.as_str(), result));
    }
    for gate in gates.keys().filter(|g| !ctx.gates.contains_key(*g)) {
        errors.push(format!("{what}: gate '{gate}' is not defined in {GATES}"));
    }

    let exception = d.get("exception").filter(|e| !e.is_null());
    let mut valid_exception = false;
    if let Some(e) = exception {
        let before = errors.len();
        for key in EXCEPTION_FIELDS {
            if s(e, key).trim().is_empty() {
                errors.push(format!("{what}: exception.{key} is required"));
            }
        }
        if str_list(e.get("compensating_controls")).is_empty() {
            errors.push(format!(
                "{what}: exception.compensating_controls must be a non-empty list"
            ));
        }
        person_errors(
            s(e, "approved_by"),
            &format!("{what}: exception.approved_by"),
            &mut errors,
        );
        if let Some(exp) = check_date(
            s(e, "expires"),
            &format!("{what}: exception.expires"),
            &mut errors,
        ) && exp < today()
        {
            errors.push(format!(
                "{what}: exception expired on {}; reassess",
                s(e, "expires")
            ));
        }
        valid_exception = errors.len() == before;
    }

    let state = s(d, "state");
    let allowed = derived_state(&results, valid_exception);
    if !STATES.contains(&state) {
        errors.push(format!(
            "{what}: state '{state}' must be one of {}",
            list(STATES)
        ));
    } else if rank(state) < rank(allowed) {
        errors.push(format!(
            "{what}: state '{state}' is more permissive than the gate results allow ('{allowed}')"
        ));
    }
    if state == "conditional" && str_list(d.get("conditions")).is_empty() {
        errors.push(format!(
            "{what}: a conditional decision must list its conditions"
        ));
    }
    if s(d, "confidence").is_empty() || !["high", "medium", "low"].contains(&s(d, "confidence")) {
        errors.push(format!("{what}: confidence must be high, medium or low"));
    }

    let review = &d["human_review"];
    match s(review, "status") {
        "reviewed" => {
            person_errors(
                s(review, "reviewer"),
                &format!("{what}: human_review.reviewer"),
                &mut errors,
            );
            check_past(
                s(review, "date"),
                &format!("{what}: human_review.date"),
                &mut errors,
            );
        }
        "pending" => {
            if state == "approved" {
                errors.push(format!(
                    "{what}: approved needs human_review.status reviewed; an AI assessment alone cannot approve"
                ));
            }
            if exception.is_some() {
                errors.push(format!(
                    "{what}: an exception needs human_review.status reviewed"
                ));
            }
        }
        other => errors.push(format!(
            "{what}: human_review.status '{other}' must be pending or reviewed"
        )),
    }

    if let Some(p) = d.get("post_adoption").filter(|p| !p.is_null()) {
        check_past(
            s(p, "verified_on"),
            &format!("{what}: post_adoption.verified_on"),
            &mut errors,
        );
        evidence_errors(
            root,
            ctx,
            p.get("checks"),
            &format!("{what}: post_adoption"),
            &mut errors,
        );
    }
    let m = &d["monitoring"];
    if let Some(due) = check_date(
        s(m, "reassess_by"),
        &format!("{what}: monitoring.reassess_by"),
        &mut errors,
    ) && due < today()
    {
        warnings.push(format!(
            "{what}: reassessment was due {}",
            s(m, "reassess_by")
        ));
    }
    if str_list(m.get("triggers")).is_empty() {
        errors.push(format!(
            "{what}: monitoring.triggers must be a non-empty list"
        ));
    }

    if kind == "integration" || kind == "mcp-server" {
        let mut required = ctx.dimensions.clone();
        if kind == "mcp-server" {
            required.extend(ctx.mcp_dimensions.iter().cloned());
        }
        let dims = &d["integration"]["dimensions"];
        for dim in &required {
            let entry = &dims[dim.as_str()];
            let status = s(entry, "status");
            if !ctx.dimension_statuses.iter().any(|x| x == status) {
                errors.push(format!(
                    "{what}: integration dimension '{dim}' needs status {}",
                    list(&ctx.dimension_statuses)
                ));
            } else if s(entry, "note").trim().is_empty() {
                errors.push(format!(
                    "{what}: integration dimension '{dim}' needs a note"
                ));
            } else if status == "open" && state == "approved" {
                errors.push(format!(
                    "{what}: dimension '{dim}' is open, so the record cannot be approved"
                ));
            }
        }
    }
    (errors, warnings)
}

fn load_context(root: &Path, errors: &mut Vec<String>) -> Option<(Context, Value, Value, Value)> {
    let mut read = |p: &str| match read_json(&root.join(p)) {
        Ok(v) => Some(v),
        Err(e) => {
            errors.push(e);
            None
        }
    };
    let (gates, controls, integration, rules, languages) = (
        read(GATES)?,
        read(CONTROLS)?,
        read(INTEGRATION)?,
        read(RULES)?,
        read(LANGUAGES)?,
    );
    let strings = |v: &Value| str_list(Some(v));
    let ctx = Context {
        sources: registry_ids(root),
        skills: skill_names(root),
        rules: rules["rules"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|r| (s(r, "id").to_string(), s(r, "level").to_string()))
            .collect(),
        toolchain_keys: languages["languages"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|l| l["toolchain"].as_object())
            .flat_map(|t| t.keys().cloned())
            .collect(),
        gates: gates["gates"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|g| (s(g, "id").to_string(), s(g, "severity").to_string()))
            .collect(),
        dimensions: strings(&integration["dimensions"]),
        mcp_dimensions: strings(&integration["mcp_dimensions"]),
        dimension_statuses: strings(&integration["dimension_statuses"]),
    };
    Some((ctx, gates, controls, integration))
}

/// `validate intelligence`: gates, controls, integration model and every decision record.
pub fn validate(root: &Path) -> bool {
    let (mut errors, mut warnings) = (Vec::new(), Vec::new());
    let Some((ctx, gates, controls, integration)) = load_context(root, &mut errors) else {
        return report(&errors, "FAIL");
    };
    gates_errors(&ctx, &gates, &mut errors);
    controls_errors(&ctx, &controls, &mut errors);
    integration_errors(&ctx, &integration, &mut errors);
    let files = files_with_ext(&root.join(DECISIONS), "json");
    let mut states: BTreeMap<String, usize> = BTreeMap::new();
    for path in &files {
        let file = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        match read_json(path) {
            Ok(d) => {
                let (e, w) = decision_errors(root, &ctx, &file, &d);
                errors.extend(e);
                warnings.extend(w);
                *states.entry(s(&d, "state").to_string()).or_default() += 1;
            }
            Err(e) => errors.push(e),
        }
    }
    for w in &warnings {
        println!("WARNING: {w}");
    }
    if !report(&errors, "FAIL") {
        return false;
    }
    let summary: Vec<String> = states.iter().map(|(k, v)| format!("{k} {v}")).collect();
    println!(
        "PASS: intelligence model: {} gates, {} quality controls, {} integration options; {} decision records ({})",
        ctx.gates.len(),
        len_of(controls.get("controls")),
        len_of(integration.get("options")),
        files.len(),
        if summary.is_empty() {
            "none".to_string()
        } else {
            summary.join(", ")
        }
    );
    true
}

/// Selects quality controls for a project profile `{ "languages": [...], "traits": [...] }`.
pub fn plan(controls: &Value, languages: &Value, profile: &Value) -> Result<Value, String> {
    let known: BTreeSet<String> = controls["traits"]
        .as_object()
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    let traits: BTreeSet<String> = str_list(profile.get("traits")).into_iter().collect();
    let unknown: Vec<_> = traits.difference(&known).collect();
    if !unknown.is_empty() {
        return Err(format!(
            "unknown traits {}; known traits: {}",
            list(unknown),
            list(&known)
        ));
    }
    let registry = languages["languages"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let mut langs = Vec::new();
    for id in str_list(profile.get("languages")) {
        let entry = registry
            .iter()
            .find(|l| s(l, "id") == id || str_list(l.get("aliases")).contains(&id));
        match entry {
            Some(l) => langs.push(l.clone()),
            None => return Err(format!("language '{id}' is not in {LANGUAGES}")),
        }
    }
    let mut out: BTreeMap<&str, Vec<Value>> = BTreeMap::new();
    for c in controls["controls"].as_array().into_iter().flatten() {
        let tier = s(c, "tier");
        let triggers = str_list(c.get("triggers"));
        let held: Vec<&String> = triggers
            .iter()
            .filter(|t| trigger_holds(t, &traits))
            .collect();
        if tier != "baseline" && held.is_empty() {
            out.entry("omitted").or_default().push(json!({
                "id": s(c, "id"),
                "tier": tier,
                "reason": format!("no trigger holds ({})", triggers.join(", ")),
            }));
            continue;
        }
        let mut tools = Map::new();
        for l in &langs {
            let found: Vec<String> = str_list(c.get("toolchain_keys"))
                .iter()
                .flat_map(|k| str_list(l["toolchain"].get(k)))
                .collect();
            if !found.is_empty() {
                tools.insert(s(l, "id").to_string(), json!(found));
            }
        }
        let reason = if tier == "baseline" {
            "baseline for every project".to_string()
        } else {
            format!(
                "triggered by {}",
                held.iter()
                    .map(|t| t.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        let group = match tier {
            "baseline" | "risk-triggered" => "required",
            "recommended" => "recommended",
            _ => "optional",
        };
        out.entry(group).or_default().push(json!({
            "id": s(c, "id"),
            "name": s(c, "name"),
            "tier": tier,
            "reason": reason,
            "tool_candidates": tools,
            "rules": c["rules"],
            "related_rules": c.get("related_rules").cloned().unwrap_or(json!([])),
            "skills": c["skills"],
            "cost": s(c, "cost"),
            "limitation": s(c, "limitation"),
        }));
    }
    let group = |k: &str| json!(out.get(k).cloned().unwrap_or_default());
    Ok(json!({
        "profile": {"languages": profile["languages"], "traits": traits},
        "note": "Tool candidates come from the language registry and are starting points, not endorsements; choose with the adoption gates and the project's existing conventions.",
        "required": group("required"),
        "recommended": group("recommended"),
        "optional": group("optional"),
        "omitted": group("omitted"),
    }))
}

/// `quality-plan`: prints the minimum sufficient quality pipeline for a profile.
pub fn quality_plan(root: &Path, profile: &Path, output: Option<&Path>) -> bool {
    let result = (|| {
        let profile = read_json(profile)?;
        if !profile.is_object() {
            return Err("profile must be a JSON object with languages and traits".to_string());
        }
        plan(
            &read_json(&root.join(CONTROLS))?,
            &read_json(&root.join(LANGUAGES))?,
            &profile,
        )
    })();
    let plan = match result {
        Ok(p) => p,
        Err(e) => return report(&[e], "FAIL"),
    };
    for group in ["required", "recommended", "optional"] {
        let items = plan[group].as_array().cloned().unwrap_or_default();
        println!("{} ({}):", group.to_uppercase(), items.len());
        for c in items {
            let tools: Vec<String> = c["tool_candidates"]
                .as_object()
                .into_iter()
                .flatten()
                .map(|(l, t)| format!("{l}: {}", str_list(Some(t)).join(", ")))
                .collect();
            let tools = if tools.is_empty() {
                String::new()
            } else {
                format!(" [{}]", tools.join("; "))
            };
            println!("  - {} ({}){tools}", s(&c, "name"), s(&c, "reason"));
        }
    }
    println!(
        "OMITTED: {} controls whose triggers do not hold",
        len_of(plan.get("omitted"))
    );
    if let Some(path) = output {
        let text = serde_json::to_string_pretty(&plan).unwrap_or_default() + "\n";
        if let Err(e) = std::fs::write(path, text) {
            return report(&[format!("cannot write {}: {e}", path.display())], "FAIL");
        }
        println!("Wrote {}", path.display());
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_derivation_never_relaxes_critical_failures() {
        let pass = [("critical", "pass"), ("major", "pass")];
        assert_eq!(derived_state(&pass, false), "approved");
        assert_eq!(
            derived_state(&[("critical", "pass"), ("major", "unknown")], false),
            "conditional"
        );
        assert_eq!(
            derived_state(&[("critical", "unknown"), ("major", "pass")], false),
            "insufficient-evidence"
        );
        assert_eq!(
            derived_state(&[("critical", "fail"), ("major", "pass")], false),
            "rejected"
        );
        assert_eq!(derived_state(&[("critical", "fail")], true), "conditional");
        assert_eq!(
            derived_state(&[("major", "not-applicable")], false),
            "approved"
        );
    }

    #[test]
    fn automated_approvers_are_detected() {
        assert!(is_automated("GitHub Copilot"));
        assert!(is_automated("AI assistant"));
        assert!(is_automated("release-bot"));
        assert!(!is_automated("Jane Maintainer"));
        assert!(!is_automated("Aiden Brown"));
    }

    fn ctx() -> Context {
        Context {
            sources: ["osv".to_string()].into(),
            skills: BTreeSet::new(),
            rules: BTreeMap::new(),
            toolchain_keys: BTreeSet::new(),
            gates: [
                ("identity".to_string(), "critical".to_string()),
                ("provenance".to_string(), "major".to_string()),
            ]
            .into(),
            dimensions: vec!["auth".to_string()],
            mcp_dimensions: vec!["tool-permissions".to_string()],
            dimension_statuses: vec!["addressed".to_string(), "open".to_string()],
        }
    }

    fn record(identity: &str, state: &str) -> Value {
        let ev = json!([{"source": "osv", "retrieved": "2026-01-01", "finding": "checked"}]);
        json!({
            "id": "x", "kind": "dependency", "title": "t", "project": "p", "context": "c",
            "assessed_by": "AI assistant", "assessed_on": "2026-01-01",
            "subject": {"name": "n", "ecosystem": "e", "version": "1"},
            "requirements": ["r"], "alternatives_note": "none exist",
            "gates": {
                "identity": {"result": identity, "evidence": ev},
                "provenance": {"result": "pass", "evidence": ev}
            },
            "state": state, "conditions": ["c"], "confidence": "high",
            "human_review": {"status": "pending"},
            "monitoring": {"reassess_by": "2999-01-01", "triggers": ["advisory"]}
        })
    }

    fn errs(d: &Value) -> Vec<String> {
        decision_errors(Path::new("."), &ctx(), "x.json", d).0
    }

    #[test]
    fn decision_state_must_not_exceed_gate_results() {
        assert!(errs(&record("pass", "conditional")).is_empty());
        assert!(
            errs(&record("fail", "conditional"))
                .iter()
                .any(|e| e.contains("more permissive"))
        );
        assert!(errs(&record("fail", "rejected")).is_empty());
        assert!(errs(&record("unknown", "insufficient-evidence")).is_empty());
        // All gates pass, but an AI assessment alone cannot approve.
        assert!(
            errs(&record("pass", "approved"))
                .iter()
                .any(|e| e.contains("cannot approve"))
        );
    }

    #[test]
    fn exceptions_need_a_person_and_an_unexpired_date() {
        let mut d = record("fail", "conditional");
        d["human_review"] =
            json!({"status": "reviewed", "reviewer": "Jane Maintainer", "date": "2026-01-01"});
        let exception = json!({
            "approved_by": "Jane Maintainer", "authority": "security lead", "reason": "r",
            "risk_acceptance": "accepted", "scope": "internal tool", "expires": "2999-01-01",
            "compensating_controls": ["network isolation"]
        });
        d["exception"] = exception.clone();
        assert!(errs(&d).is_empty(), "{:?}", errs(&d));
        d["exception"]["approved_by"] = json!("Copilot agent");
        assert!(errs(&d).iter().any(|e| e.contains("accountable person")));
        d["exception"] = exception;
        d["exception"]["expires"] = json!("2000-01-01");
        let e = errs(&d);
        assert!(e.iter().any(|e| e.contains("expired")));
        assert!(e.iter().any(|e| e.contains("more permissive")));
    }

    #[test]
    fn mcp_records_cover_every_dimension() {
        let mut d = record("pass", "conditional");
        d["kind"] = json!("mcp-server");
        d["integration"] =
            json!({"dimensions": {"auth": {"status": "addressed", "note": "OAuth"}}});
        assert!(errs(&d).iter().any(|e| e.contains("'tool-permissions'")));
        d["integration"]["dimensions"]["tool-permissions"] =
            json!({"status": "open", "note": "write scope"});
        assert!(errs(&d).is_empty());
    }

    #[test]
    fn plan_selects_baseline_and_triggered_controls_only() {
        let controls = json!({
            "traits": {"untrusted_input": "", "performance_requirements": "", "networked_service": ""},
            "controls": [
                {"id": "fmt", "tier": "baseline", "triggers": [], "toolchain_keys": ["formatter"]},
                {"id": "fuzz", "tier": "risk-triggered", "triggers": ["untrusted_input"]},
                {"id": "load", "tier": "risk-triggered", "triggers": ["performance_requirements+networked_service"]},
                {"id": "metrics", "tier": "optional", "triggers": ["untrusted_input"]}
            ]
        });
        let langs = json!({"languages": [{"id": "rust", "aliases": ["rs"], "toolchain": {"formatter": ["rustfmt"]}}]});
        let p = plan(&controls, &langs, &json!({"languages": ["rs"], "traits": ["untrusted_input", "performance_requirements"]})).unwrap();
        let ids = |g: &str| {
            p[g].as_array()
                .unwrap()
                .iter()
                .map(|c| s(c, "id").to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(ids("required"), ["fmt", "fuzz"]);
        assert_eq!(ids("optional"), ["metrics"]);
        assert_eq!(ids("omitted"), ["load"]);
        assert_eq!(p["required"][0]["tool_candidates"]["rust"][0], "rustfmt");
        assert!(plan(&controls, &langs, &json!({"traits": ["made_up"]})).is_err());
        assert!(plan(&controls, &langs, &json!({"languages": ["cobolx"]})).is_err());
    }
}
