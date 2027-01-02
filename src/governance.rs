//! Governance metadata checks: routing graph, external knowledge audit, claim evidence,
//! source freshness, expert reviews, gap/coverage registers and generated documentation counts.
use crate::util::*;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};
use std::sync::LazyLock;

static DATE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{4}-\d{2}-\d{2}$").unwrap());
static SHA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9a-f]{7,40}$").unwrap());
/// Paths counted as skill-like in an external inventory (must match `inventory.method`).
static SKILL_LIKE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(SKILL\.md|\.instructions\.md|\.agent\.md|\.prompt\.md|AGENTS\.md)$").unwrap()
});

/// Instruction entry points that must state the foundation routing rule.
const ENTRY_POINTS: &[&str] = &[
    "AGENTS.md",
    "AGENT_OPERATING_PROTOCOL.md",
    "skills/README.md",
    "skills/SELECTION.md",
    "CLAUDE.md",
    ".github/copilot-instructions.md",
    "adapters/README.md",
    "adapters/instructions/AGENTS.md",
    "adapters/instructions/CLAUDE.md",
    "adapters/instructions/GEMINI.md",
    "adapters/instructions/copilot-instructions.md",
];

/// Installed instruction files must state that skills do not enforce anything.
const HOST_INSTRUCTIONS: &[&str] = &[
    "CLAUDE.md",
    ".github/copilot-instructions.md",
    "adapters/instructions/AGENTS.md",
    "adapters/instructions/CLAUDE.md",
    "adapters/instructions/GEMINI.md",
    "adapters/instructions/copilot-instructions.md",
];

pub const AUDIT_DECISIONS: &[&str] = &[
    "integrated",
    "covered-by-existing",
    "deferred-roadmap",
    "excluded-out-of-scope",
    "excluded-vendor-specific",
    "excluded-licence",
    "duplicate-or-superseded",
    "pending-review",
];

/// Audit inspection stages, in order; computed stages are checked against the records.
pub const INSPECTION_STAGES: &[&str] = &[
    "repository_discovered",
    "inventory_collected",
    "file_metadata_inspected",
    "skill_content_inspected",
    "supporting_references_inspected",
    "scripts_and_assets_inspected",
    "capabilities_identified",
    "licence_assessed",
    "mapping_decided",
    "verification_completed",
];
const STAGE_STATES: &[&str] = &["complete", "partial", "not-started", "needs-human-review"];

/// `path#Heading` resolves when the file exists and has a Markdown heading with exactly that text.
pub fn anchor_resolves(root: &Path, anchor: &str) -> bool {
    let Some((file, heading)) = anchor.split_once('#') else {
        return false;
    };
    if !safe_rel(file) || heading.trim().is_empty() {
        return false;
    }
    read(&root.join(file)).is_ok_and(|text| {
        text.lines().any(|l| {
            let t = l.trim_start();
            t.starts_with('#') && t.trim_start_matches('#').trim() == heading.trim()
        })
    })
}

const REVIEW_STATES: &[&str] = &[
    "not-reviewed",
    "awaiting-review",
    "in-review",
    "changes-required",
    "reviewed-with-limitations",
    "approved",
    "superseded",
];

/// Days since 1970-01-01 for a `YYYY-MM-DD` date (proleptic Gregorian).
pub fn days(date: &str) -> Option<i64> {
    if !DATE.is_match(date) {
        return None;
    }
    let y: i64 = date[0..4].parse().ok()?;
    let m: i64 = date[5..7].parse().ok()?;
    let d: i64 = date[8..10].parse().ok()?;
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let month_days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    if !(1..=month_days).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

pub fn today() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| (d.as_secs() / 86_400) as i64)
        .unwrap_or(0)
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

/// A repository-relative path that cannot escape the checkout.
fn safe_rel(path: &str) -> bool {
    let p = Path::new(path);
    !path.is_empty()
        && !path.contains('\\')
        && p.components().all(|c| matches!(c, Component::Normal(_)))
}

fn load(root: &Path, rel: &str, errors: &mut Vec<String>) -> Option<Value> {
    match read_json(&root.join(rel)) {
        Ok(v) => Some(v),
        Err(e) => {
            errors.push(e);
            None
        }
    }
}

fn jsonl(root: &Path, rel: &str, errors: &mut Vec<String>) -> Vec<Value> {
    let text = match read(&root.join(rel)) {
        Ok(t) => t,
        Err(e) => {
            errors.push(e);
            return Vec::new();
        }
    };
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str(line) {
            Ok(v) => out.push(v),
            Err(e) => errors.push(format!("{rel}:{}: invalid JSON: {e}", n + 1)),
        }
    }
    out
}

/// `skill -> [source ids]` from `evidence/skill-source-map.yaml`: the union of the core `map:`
/// section and the `supporting:` section.
pub fn source_map(root: &Path) -> BTreeMap<String, Vec<String>> {
    let line_re = Regex::new(r"^  ([a-z0-9-]+): \[(.*?)\]$").unwrap();
    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for c in read(&root.join("evidence/skill-source-map.yaml"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| line_re.captures(l))
    {
        map.entry(c[1].to_string()).or_default().extend(
            c[2].split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from),
        );
    }
    map
}

fn skills_citing(root: &Path, source: &str) -> Vec<String> {
    source_map(root)
        .into_iter()
        .filter(|(_, ids)| ids.iter().any(|i| i == source))
        .map(|(k, _)| k)
        .collect()
}

fn finish(errors: &[String], warnings: &[String], pass: &str, note: &str) -> bool {
    for w in warnings {
        println!("WARNING: {w}");
    }
    if !report(errors, "FAIL") {
        return false;
    }
    println!("PASS: {pass}");
    if !note.is_empty() {
        println!("NOTE: {note}");
    }
    true
}

// ---------------------------------------------------------------- routing

pub fn routing_errors(root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    let Some(graph) = load(root, "skills/routing.json", &mut errors) else {
        return errors;
    };
    let skills = skill_names(root);
    let entries = graph["skills"].as_object().cloned().unwrap_or_default();
    let routed: BTreeSet<String> = entries.keys().cloned().collect();
    for missing in skills.difference(&routed) {
        errors.push(format!("routing: skill {missing} has no routing entry"));
    }
    for unknown in routed.difference(&skills) {
        errors.push(format!("routing: entry for unknown skill {unknown}"));
    }
    let entry = &graph["mandatory_entry"];
    if s(entry, "always") != "professional-foundations"
        || s(entry, "engineering_heavy") != "engineering-foundations"
    {
        errors.push("routing: mandatory_entry must be professional-foundations, then engineering-foundations for engineering-heavy work".into());
    }
    let mut last = 0;
    let mut layer_ids = BTreeSet::new();
    for layer in graph["layers"].as_array().into_iter().flatten() {
        let id = s(layer, "id");
        let order = layer["order"].as_i64().unwrap_or(0);
        if order != last + 1 {
            errors.push(format!("routing: layer {id} order must be {}", last + 1));
        }
        last = order;
        if !layer_ids.insert(id.to_string()) {
            errors.push(format!("routing: duplicate layer {id}"));
        }
        let loc = s(layer, "location");
        if !safe_rel(loc) || !root.join(loc).exists() {
            errors.push(format!("routing: layer {id} location not found: {loc}"));
        }
        if s(layer, "load_when").is_empty() {
            errors.push(format!("routing: layer {id} missing load_when"));
        }
    }
    if last != 9 {
        errors.push("routing: expected the nine documented layers".into());
    }
    let selection = read(&root.join("skills/SELECTION.md")).unwrap_or_default();
    let index = read(&root.join("skills/README.md")).unwrap_or_default();
    let mut parents: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (name, e) in &entries {
        let layer = s(e, "layer");
        let ticked = format!("`{name}`");
        if !selection.contains(&ticked) {
            errors.push(format!(
                "routing: {name} is not selectable from skills/SELECTION.md"
            ));
        }
        if !index.contains(&format!("| {ticked} |")) {
            errors.push(format!("routing: {name} is missing from skills/README.md"));
        }
        let ps = str_list(e.get("parents"));
        match layer {
            "foundation" => {
                if !["professional-foundations", "engineering-foundations"].contains(&name.as_str())
                {
                    errors.push(format!("routing: {name} is not a foundation skill"));
                }
            }
            "domain" => {}
            "specialist" => {
                if ps.is_empty() {
                    errors.push(format!("routing: specialist {name} needs a parent"));
                }
                if str_list(e.get("signals")).is_empty() {
                    errors.push(format!(
                        "routing: specialist {name} needs selection signals"
                    ));
                }
                let own =
                    read(&root.join("skills").join(name).join("SKILL.md")).unwrap_or_default();
                for p in &ps {
                    if !skills.contains(p) {
                        errors.push(format!("routing: {name} has unknown parent {p}"));
                        continue;
                    }
                    if s(&entries[p.as_str()], "layer") == "foundation" {
                        errors.push(format!(
                            "routing: {name} must not use a foundation as parent"
                        ));
                    }
                    let parent =
                        read(&root.join("skills").join(p).join("SKILL.md")).unwrap_or_default();
                    if !parent.contains(&ticked) {
                        errors.push(format!(
                            "routing: parent {p} does not delegate to specialist {name}"
                        ));
                    }
                    if !own.contains(&format!("`{p}`")) {
                        errors.push(format!(
                            "routing: specialist {name} does not name its parent {p}"
                        ));
                    }
                }
            }
            other => errors.push(format!("routing: {name} has invalid layer '{other}'")),
        }
        if layer != "specialist" && !ps.is_empty() {
            errors.push(format!(
                "routing: only specialist skills declare parents ({name})"
            ));
        }
        parents.insert(name.clone(), ps);
    }
    // Cycle detection over parent edges (0 = unvisited, 1 = on stack, 2 = done).
    fn visit(
        n: &str,
        g: &BTreeMap<String, Vec<String>>,
        state: &mut BTreeMap<String, u8>,
        path: &mut Vec<String>,
        errors: &mut Vec<String>,
    ) {
        match state.get(n).copied().unwrap_or(0) {
            1 => {
                errors.push(format!(
                    "routing: circular parent chain {} -> {n}",
                    path.join(" -> ")
                ));
                return;
            }
            2 => return,
            _ => {}
        }
        state.insert(n.to_string(), 1);
        path.push(n.to_string());
        for p in g.get(n).into_iter().flatten() {
            visit(p, g, state, path, errors);
        }
        path.pop();
        state.insert(n.to_string(), 2);
    }
    let mut state = BTreeMap::new();
    for n in parents.keys() {
        visit(n, &parents, &mut state, &mut Vec::new(), &mut errors);
    }
    for rel in ENTRY_POINTS {
        let Ok(text) = read(&root.join(rel)) else {
            errors.push(format!("routing: entry point missing: {rel}"));
            continue;
        };
        match (
            text.find("`professional-foundations`"),
            text.find("`engineering-foundations`"),
        ) {
            (Some(p), Some(e)) if p < e => {}
            _ => errors.push(format!(
                "routing: {rel} must name `professional-foundations` before `engineering-foundations`"
            )),
        }
        if text.contains("For engineering tasks in this repository") {
            errors.push(format!(
                "routing: {rel} scopes the protocol to engineering tasks only"
            ));
        }
    }
    for rel in HOST_INSTRUCTIONS {
        if !read(&root.join(rel))
            .unwrap_or_default()
            .contains("Host enforcement:")
        {
            errors.push(format!(
                "routing: {rel} must state the host-enforcement limitation"
            ));
        }
    }
    errors
}

pub fn routing(root: &Path) -> bool {
    let errors = routing_errors(root);
    println!("Routed skills: {}", skill_names(root).len());
    finish(
        &errors,
        &[],
        "routing graph, foundation entry points and specialist delegation are consistent",
        "routing is advisory; the host decides which skills it loads.",
    )
}

// ---------------------------------------------------------------- external audit

fn norm_url(u: &str) -> String {
    u.trim_end_matches('/')
        .trim_end_matches(".git")
        .to_lowercase()
}

pub fn external_errors(root: &Path) -> (Vec<String>, usize) {
    let mut errors = Vec::new();
    let registry: BTreeMap<String, Option<String>> = crate::sources::registry(root)
        .into_iter()
        .map(|r| (r.id, r.url))
        .collect();
    let map = source_map(root);
    let skills = skill_names(root);
    let dir = root.join("evidence/external-audit");
    let files = files_with_ext(&dir, "json");
    if files.is_empty() {
        errors.push("external-audit: no audit records in evidence/external-audit".into());
    }
    let mut total = 0;
    for path in &files {
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let Ok(doc) = read_json(path) else {
            errors.push(format!("external-audit/{name}: invalid JSON"));
            continue;
        };
        let id = s(&doc, "source_id");
        if format!("{id}.json") != name {
            errors.push(format!(
                "external-audit/{name}: file name must equal source_id"
            ));
        }
        match registry.get(id) {
            None => errors.push(format!(
                "external-audit/{name}: source {id} is not registered"
            )),
            Some(url) => {
                if url.as_deref().map(norm_url) != Some(norm_url(s(&doc, "url"))) {
                    errors.push(format!(
                        "external-audit/{name}: url differs from the registry"
                    ));
                }
            }
        }
        if !SHA.is_match(s(&doc, "commit")) {
            errors.push(format!("external-audit/{name}: commit must be a git SHA"));
        }
        if days(s(&doc, "inspected_on")).is_none() {
            errors.push(format!(
                "external-audit/{name}: inspected_on must be YYYY-MM-DD"
            ));
        }
        let lic = &doc["licence"];
        let licence = s(lic, "licence").to_lowercase();
        if licence.is_empty() || s(lic, "evidence").is_empty() {
            errors.push(format!(
                "external-audit/{name}: licence and licence evidence required"
            ));
        }
        let uncertain = ["unknown", "none", "no ", "mixed", "per-", "unclear"]
            .iter()
            .any(|w| licence.contains(w));
        if uncertain && lic["human_review_required"] != json!(true) {
            errors.push(format!(
                "external-audit/{name}: uncertain licence must set human_review_required"
            ));
        }
        let inv = &doc["inventory"];
        if s(inv, "method").is_empty() || !inv["total_files"].is_u64() {
            errors.push(format!(
                "external-audit/{name}: inventory method and total_files required"
            ));
        }
        let status = s(&doc, "status");
        if !["complete", "partial"].contains(&status) {
            errors.push(format!(
                "external-audit/{name}: status must be complete or partial"
            ));
        }
        let records = doc["records"].as_array().cloned().unwrap_or_default();
        if records.is_empty() {
            errors.push(format!("external-audit/{name}: no per-file records"));
        }
        let mut paths = BTreeSet::new();
        let mut pending = 0;
        for r in &records {
            total += 1;
            let p = s(r, "path");
            let at = format!("external-audit/{name}: {p}");
            if !safe_rel(p) {
                errors.push(format!("{at}: path must be repository-relative"));
            }
            if !paths.insert(p.to_string()) {
                errors.push(format!("{at}: duplicate record"));
            }
            let depth = s(r, "depth");
            if !["content", "metadata", "listing"].contains(&depth) {
                errors.push(format!("{at}: depth must be content, metadata or listing"));
            }
            let decision = s(r, "decision");
            if !AUDIT_DECISIONS.contains(&decision) {
                errors.push(format!("{at}: invalid decision '{decision}'"));
            }
            if decision == "pending-review" {
                pending += 1;
            }
            if s(r, "rationale").is_empty() {
                errors.push(format!("{at}: rationale required"));
            }
            let targets = str_list(r.get("e2_skills"));
            for t in &targets {
                if !skills.contains(t) {
                    errors.push(format!("{at}: unknown E2 skill {t}"));
                }
            }
            for f in str_list(r.get("e2_references")) {
                if !safe_rel(&f) || !root.join(&f).is_file() {
                    errors.push(format!("{at}: E2 reference not found: {f}"));
                }
            }
            match decision {
                "integrated" => {
                    if depth != "content" {
                        errors.push(format!(
                            "{at}: integration requires content-depth inspection"
                        ));
                    }
                    if targets.is_empty() || s(r, "capability").is_empty() {
                        errors.push(format!("{at}: integration needs capability and e2_skills"));
                    }
                    for t in &targets {
                        if !map.get(t).is_some_and(|ids| ids.iter().any(|i| i == id)) {
                            errors.push(format!(
                                "{at}: integrated into {t}, but {t} does not cite {id} in skill-source-map"
                            ));
                        }
                    }
                }
                "covered-by-existing" | "deferred-roadmap" if targets.is_empty() => {
                    errors.push(format!("{at}: {decision} must name the relevant E2 skills"));
                }
                _ => {}
            }
            if decision == "covered-by-existing" {
                if depth != "content" {
                    errors.push(format!(
                        "{at}: covered-by-existing requires content-depth inspection, not {depth}"
                    ));
                }
                let sections = str_list(r.get("e2_sections"));
                if sections.is_empty() {
                    errors.push(format!(
                        "{at}: covered-by-existing must cite the exact E2 sections (e2_sections)"
                    ));
                }
                for a in &sections {
                    if !anchor_resolves(root, a) {
                        errors.push(format!("{at}: E2 section anchor does not resolve: {a}"));
                    }
                }
            }
            if decision == "deferred-roadmap" {
                if !["P1", "P2", "P3"].contains(&s(r, "priority")) {
                    errors.push(format!(
                        "{at}: deferred-roadmap needs priority P1, P2 or P3"
                    ));
                }
                for key in ["why_it_matters", "owner_role"] {
                    if s(r, key).is_empty() {
                        errors.push(format!("{at}: deferred-roadmap needs {key}"));
                    }
                }
                if str_list(r.get("acceptance_criteria")).is_empty() {
                    errors.push(format!("{at}: deferred-roadmap needs acceptance_criteria"));
                }
                if !r["dependencies"].is_array() {
                    errors.push(format!("{at}: deferred-roadmap needs a dependencies list"));
                }
            }
            if decision == "duplicate-or-superseded" {
                let by = s(r, "superseded_by");
                let exists = records.iter().any(|o| s(o, "path") == by);
                if by.is_empty() || by == p || !exists {
                    errors.push(format!(
                        "{at}: duplicate-or-superseded must name another recorded path in superseded_by"
                    ));
                }
            }
        }
        if status == "complete" && pending > 0 {
            errors.push(format!(
                "external-audit/{name}: {pending} pending record(s); status cannot be complete"
            ));
        }
        let count = |key: &str| inv[key].as_u64().map(|n| n as usize);
        let skill_like = records
            .iter()
            .filter(|r| SKILL_LIKE.is_match(s(r, "path")))
            .count();
        let content = records
            .iter()
            .filter(|r| s(r, "depth") == "content")
            .count();
        for (key, actual) in [
            ("records", records.len()),
            ("skill_like_files_recorded", skill_like),
            ("content_depth_records", content),
        ] {
            if count(key) != Some(actual) {
                errors.push(format!(
                    "external-audit/{name}: inventory.{key} must equal {actual} (counted from records)"
                ));
            }
        }
        let nested = lic["nested"].as_array();
        match nested {
            None => errors.push(format!(
                "external-audit/{name}: licence.nested must list licence files below the root (may be empty)"
            )),
            Some(n) if !n.is_empty() && lic["human_review_required"] != json!(true) => {
                errors.push(format!(
                    "external-audit/{name}: nested licences found; the root licence does not cover every file, set human_review_required"
                ))
            }
            _ => {}
        }
        let skill_records: Vec<&Value> = records
            .iter()
            .filter(|r| SKILL_LIKE.is_match(s(r, "path")))
            .collect();
        let content_skill = skill_records
            .iter()
            .filter(|r| s(r, "depth") == "content")
            .count();
        let expected = |stage: &str| -> Option<&str> {
            Some(match stage {
                "repository_discovered" => "complete",
                "inventory_collected" => {
                    if inv["total_files"].is_u64() {
                        "complete"
                    } else {
                        "not-started"
                    }
                }
                "file_metadata_inspected" => {
                    if count("skill_like_files") == Some(skill_like) {
                        "complete"
                    } else {
                        "partial"
                    }
                }
                "skill_content_inspected" => match content_skill {
                    0 => "not-started",
                    n if n == skill_records.len() => "complete",
                    _ => "partial",
                },
                "mapping_decided" => {
                    if pending == 0 && status == "complete" {
                        "complete"
                    } else {
                        "partial"
                    }
                }
                "licence_assessed" => {
                    if lic["human_review_required"] == json!(true) {
                        "needs-human-review"
                    } else {
                        "complete"
                    }
                }
                _ => return None,
            })
        };
        let stages = &doc["inspection_stages"];
        for stage in INSPECTION_STAGES {
            let got = s(stages, stage);
            if !STAGE_STATES.contains(&got) {
                errors.push(format!(
                    "external-audit/{name}: inspection_stages.{stage} must be one of {STAGE_STATES:?}"
                ));
                continue;
            }
            if let Some(want) = expected(stage)
                && got != want
            {
                errors.push(format!(
                    "external-audit/{name}: inspection_stages.{stage} is {got} but the records show {want}"
                ));
            }
        }
        if s(stages, "verification_completed") == "complete"
            && (s(&doc["independent_review"], "reviewer").is_empty()
                || days(s(&doc["independent_review"], "date")).is_none())
        {
            errors.push(format!(
                "external-audit/{name}: verification_completed requires an independent_review with reviewer and date"
            ));
        }
        if status == "complete" && count("skill_like_files") != Some(skill_like) {
            errors.push(format!(
                "external-audit/{name}: status complete requires a record for every skill-like file ({skill_like} of {} recorded)",
                count("skill_like_files").unwrap_or(0)
            ));
        }
    }
    (errors, total)
}

/// Rows of `External source -> file -> capability -> E2 skill -> reference -> scenarios`.
pub fn coverage_matrix(root: &Path) -> Result<Value, String> {
    let mut scenarios: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in read(&root.join("evaluations/scenarios.jsonl"))?.lines() {
        if let Ok(v) = serde_json::from_str::<Value>(line) {
            scenarios
                .entry(s(&v, "skill").to_string())
                .or_default()
                .push(s(&v, "id").to_string());
        }
    }
    let mut rows = Vec::new();
    let mut by_decision: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_skill: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for path in files_with_ext(&root.join("evidence/external-audit"), "json") {
        let doc = read_json(&path)?;
        let id = s(&doc, "source_id");
        for r in doc["records"].as_array().into_iter().flatten() {
            let decision = s(r, "decision");
            *by_decision.entry(decision.to_string()).or_default() += 1;
            if !["integrated", "covered-by-existing", "deferred-roadmap"].contains(&decision) {
                continue;
            }
            for skill in str_list(r.get("e2_skills")) {
                if decision != "deferred-roadmap" {
                    by_skill
                        .entry(skill.clone())
                        .or_default()
                        .insert(format!("{id}:{}", s(r, "path")));
                }
                rows.push(json!({
                    "source_id": id,
                    "source_commit": s(&doc, "commit"),
                    "external_path": s(r, "path"),
                    "capability": s(r, "capability"),
                    "decision": decision,
                    "inspection_depth": s(r, "depth"),
                    "e2_skill": skill,
                    "e2_references": r.get("e2_references").cloned().unwrap_or(json!([])),
                    "e2_sections": r.get("e2_sections").cloned().unwrap_or(json!([])),
                    "scenarios": scenarios.get(&skill).cloned().unwrap_or_default(),
                    "licence_state": if doc["licence"]["human_review_required"] == json!(true) { "needs-human-review" } else { "assessed" },
                    "reviewer_status": if s(&doc["independent_review"], "reviewer").is_empty() { "not-independently-reviewed" } else { "independently-reviewed" },
                }));
            }
        }
    }
    let overlapping: BTreeMap<String, usize> = by_skill
        .into_iter()
        .filter(|(_, v)| v.len() >= 5)
        .map(|(k, v)| (k, v.len()))
        .collect();
    Ok(json!({
        "generated_by": "e2 build-coverage-matrix",
        "note": "Generated from evidence/external-audit; do not edit by hand. Rows marked deferred-roadmap are known missing capabilities. Skills listed under overlap_review receive many external capabilities and should be checked for duplication.",
        "decision_counts": by_decision,
        "overlap_review": overlapping,
        "rows": rows,
    }))
}

pub const MATRIX: &str = "evidence/external-coverage-matrix.json";

pub fn build_matrix(root: &Path) -> Result<(), String> {
    let text = serde_json::to_string_pretty(&coverage_matrix(root)?).unwrap() + "\n";
    std::fs::write(root.join(MATRIX), text).map_err(|e| format!("cannot write {MATRIX}: {e}"))?;
    println!("Wrote {MATRIX}");
    Ok(())
}

const DISCOVERY: &str = "evidence/external-discovery.json";

/// Discovered candidates are tree-level only; they must never be presented as inspected.
pub fn discovery_errors(root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    let path = root.join(DISCOVERY);
    if !path.exists() {
        return errors;
    }
    let Ok(doc) = read_json(&path) else {
        return vec![format!("{DISCOVERY}: invalid JSON")];
    };
    let audited: BTreeSet<String> = files_with_ext(&root.join("evidence/external-audit"), "json")
        .iter()
        .filter_map(|p| read_json(p).ok())
        .map(|d| s(&d, "repository").to_lowercase())
        .collect();
    let Some(candidates) = doc["candidates"].as_array() else {
        return vec![format!("{DISCOVERY}: candidates must be a list")];
    };
    let mut seen = BTreeSet::new();
    for c in candidates {
        let repo = s(c, "repository");
        let at = format!("{DISCOVERY}: {repo}");
        if !repo.contains('/') || !seen.insert(repo.to_lowercase()) {
            errors.push(format!("{at}: repository must be a unique owner/name"));
        }
        if !SHA.is_match(s(c, "commit")) {
            errors.push(format!("{at}: commit must be a git SHA"));
        }
        if !c["total_files"].is_u64() || !c["skill_like_files"].is_u64() {
            errors.push(format!("{at}: total_files and skill_like_files required"));
        }
        if !["high", "medium", "low"].contains(&s(c, "relevance"))
            || s(c, "recommended_next_step").is_empty()
        {
            errors.push(format!(
                "{at}: relevance (high|medium|low) and recommended_next_step required"
            ));
        }
        let licence = s(c, "licence_spdx");
        let restrictive = licence.is_empty()
            || ["NOASSERTION", "CC-BY-SA", "MPL", "GPL"]
                .iter()
                .any(|w| licence.contains(w));
        let nested = c["nested_licence_files"]
            .as_array()
            .is_some_and(|n| !n.is_empty());
        if (restrictive || nested) && c["licence_human_review_required"] != json!(true) {
            errors.push(format!(
                "{at}: unclear, share-alike, copyleft or nested licences require licence_human_review_required"
            ));
        }
        match s(c, "state") {
            "discovered-not-inspected" if audited.contains(&repo.to_lowercase()) => errors.push(
                format!("{at}: has an inspection record; set state to promoted"),
            ),
            "discovered-not-inspected" => {}
            "promoted" if !audited.contains(&repo.to_lowercase()) => errors.push(format!(
                "{at}: promoted requires an evidence/external-audit record for the repository"
            )),
            "promoted" => {}
            _ => errors.push(format!(
                "{at}: state must be discovered-not-inspected or promoted"
            )),
        }
    }
    errors
}

pub fn external(root: &Path) -> bool {
    let (mut errors, total) = external_errors(root);
    errors.extend(discovery_errors(root));
    match (coverage_matrix(root), read_json(&root.join(MATRIX))) {
        (Ok(fresh), Ok(committed)) if fresh == committed => {}
        (Err(e), _) => errors.push(e),
        _ => errors.push(format!(
            "{MATRIX} is missing or out of date; run `e2 build-coverage-matrix`"
        )),
    }
    let sources = files_with_ext(&root.join("evidence/external-audit"), "json").len();
    println!("External audit sources: {sources} | Per-file records: {total}");
    finish(
        &errors,
        &[],
        "external audit records, decisions and coverage matrix are consistent",
        "records describe what was inspected and decided; they are not a licence grant.",
    )
}

// ---------------------------------------------------------------- claims

pub fn claims_errors(root: &Path) -> (Vec<String>, Vec<String>, usize) {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let claims = jsonl(root, "evidence/claims.jsonl", &mut errors);
    let classes = match crate::sources::evidence_classes(root) {
        Ok(c) => c,
        Err(e) => {
            errors.push(e);
            BTreeMap::new()
        }
    };
    let declared: BTreeSet<String> = read_json(&root.join("evidence/source-types.json"))
        .ok()
        .and_then(|v| {
            v["classes"]
                .as_object()
                .map(|o| o.keys().cloned().collect())
        })
        .unwrap_or_default();
    let skills = skill_names(root);
    let ids: BTreeSet<String> = claims.iter().map(|c| s(c, "id").to_string()).collect();
    let mut seen = BTreeSet::new();
    let now = today();
    let id_re = Regex::new(r"^CLM-\d{3,}$").unwrap();
    for c in &claims {
        let id = s(c, "id");
        let at = format!("claims: {id}");
        if !id_re.is_match(id) {
            errors.push(format!("{at}: id must match CLM-NNN"));
        }
        if !seen.insert(id.to_string()) {
            errors.push(format!("{at}: duplicate claim id"));
        }
        if s(c, "statement").len() < 20 {
            errors.push(format!("{at}: statement too short"));
        }
        let strength = s(c, "strength");
        if !["Must", "Should", "Consider"].contains(&strength) {
            errors.push(format!("{at}: strength must be Must, Should or Consider"));
        }
        let class = s(c, "class");
        if !declared.contains(class) {
            errors.push(format!("{at}: unknown evidence class '{class}'"));
        }
        let cs = str_list(c.get("skills"));
        if cs.is_empty() {
            errors.push(format!("{at}: must name at least one skill"));
        }
        for k in &cs {
            if !skills.contains(k) {
                errors.push(format!("{at}: unknown skill {k}"));
            }
        }
        for f in str_list(c.get("references")) {
            if !safe_rel(&f) || !root.join(&f).is_file() {
                errors.push(format!("{at}: reference not found: {f}"));
            }
        }
        let version_sensitive = c["version_sensitive"] == json!(true);
        let sources = c["sources"].as_array().cloned().unwrap_or_default();
        if sources.is_empty() && class != "e2-recommendation" {
            errors.push(format!("{at}: needs at least one source"));
        }
        if class == "e2-recommendation" && s(c, "rationale").is_empty() {
            errors.push(format!(
                "{at}: an E2 recommendation must state its rationale"
            ));
        }
        let mut source_classes = BTreeSet::new();
        for src in &sources {
            let sid = s(src, "id");
            match classes.get(sid) {
                None => errors.push(format!("{at}: unregistered source {sid}")),
                Some(k) => {
                    source_classes.insert(k.clone());
                }
            }
            if s(src, "document").is_empty() {
                errors.push(format!("{at}: source {sid} needs the exact document"));
            }
            if version_sensitive && s(src, "version").is_empty() {
                errors.push(format!(
                    "{at}: version-sensitive claim needs a version for {sid}"
                ));
            }
            if days(s(src, "accessed")).is_none() {
                errors.push(format!("{at}: source {sid} needs an accessed date"));
            }
        }
        if class != "e2-recommendation" && !sources.is_empty() && !source_classes.contains(class) {
            errors.push(format!(
                "{at}: class {class} does not match any cited source's class"
            ));
        }
        let verification = s(c, "verification");
        if ![
            "verified",
            "awaiting-verification",
            "conflicting",
            "superseded",
        ]
        .contains(&verification)
        {
            errors.push(format!("{at}: invalid verification '{verification}'"));
        }
        if verification == "verified" && s(c, "verification_basis").len() < 20 {
            errors.push(format!(
                "{at}: a verified claim must document its verification_basis"
            ));
        }
        if strength == "Must" && class == "e2-recommendation" {
            // E2's own mandatory rule: reasoned, supported and honest about verification.
            if sources.is_empty() {
                errors.push(format!(
                    "{at}: an E2 Must recommendation needs at least one supporting source"
                ));
            }
            if verification != "verified" {
                warnings.push(format!(
                    "{at}: E2 Must recommendation whose supporting sources are not yet verified"
                ));
            }
        } else if strength == "Must" {
            let backed = source_classes.contains("legal-regulatory")
                || source_classes.contains("normative-standard")
                || (version_sensitive
                    && source_classes.contains("official-technical-documentation"));
            if !backed {
                errors.push(format!(
                    "{at}: Must claim lacks legal, normative or versioned official backing"
                ));
            }
            if verification != "verified" {
                errors.push(format!(
                    "{at}: unsupported Must claim (verification is {verification})"
                ));
            }
        }
        if !s(c, "reviewer").is_empty() && days(s(c, "review_date")).is_none() {
            errors.push(format!("{at}: a reviewed claim needs review_date"));
        }
        for key in ["applicability", "limitations"] {
            if s(c, key).is_empty() {
                errors.push(format!("{at}: missing {key}"));
            }
        }
        if !["high", "medium", "low"].contains(&s(c, "confidence")) {
            errors.push(format!("{at}: confidence must be high, medium or low"));
        }
        let conflicts = str_list(c.get("conflicts_with"));
        for other in &conflicts {
            if !ids.contains(other) || other == id {
                errors.push(format!("{at}: conflicts_with unknown claim {other}"));
            }
        }
        if verification == "conflicting" {
            let res = &c["resolution"];
            if conflicts.is_empty() {
                errors.push(format!("{at}: conflicting claim must name conflicts_with"));
            }
            match s(res, "status") {
                "resolved" | "escalated" if !s(res, "rationale").is_empty() => {}
                _ => errors.push(format!(
                    "{at}: unresolved conflict; record resolution status resolved|escalated with rationale"
                )),
            }
        }
        if verification == "superseded" {
            let by = s(c, "superseded_by");
            if !ids.contains(by) || by == id {
                errors.push(format!("{at}: superseded_by must name another claim"));
            }
        }
        let hr = &c["human_review"];
        if !hr["required"].is_boolean() {
            errors.push(format!("{at}: human_review.required must be true or false"));
        }
        if class == "legal-regulatory" && hr["required"] != json!(true) {
            errors.push(format!("{at}: legal claims require qualified human review"));
        }
        match days(s(c, "review_due")) {
            None => errors.push(format!("{at}: review_due must be YYYY-MM-DD")),
            Some(d) if d < now && verification != "superseded" => warnings.push(format!(
                "{at}: evidence review overdue since {}",
                s(c, "review_due")
            )),
            _ => {}
        }
    }
    errors.extend(practice_errors(root, &claims));
    (errors, warnings, claims.len())
}

/// Every `- **Must:**` practice in a SKILL.md must be traced to a claim whose `practice`
/// is the exact text and whose `skills` include that skill; stale traces are errors too.
fn practice_errors(root: &Path, claims: &[Value]) -> Vec<String> {
    let mut errors = Vec::new();
    let must = Regex::new(r"(?m)^\s*- \*\*Must:\*\* (.*\S)\s*$").unwrap();
    let mut stated: BTreeSet<(String, String)> = BTreeSet::new();
    for path in skill_files(root) {
        let skill = path
            .parent()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let text = read(&path).unwrap_or_default();
        for c in must.captures_iter(&text) {
            stated.insert((skill.clone(), c[1].to_string()));
        }
    }
    let mut traced: BTreeSet<(String, String)> = BTreeSet::new();
    for c in claims {
        let practice = s(c, "practice");
        if practice.is_empty() {
            continue;
        }
        if s(c, "strength") != "Must" {
            errors.push(format!(
                "claims: {}: a Must practice needs a Must claim",
                s(c, "id")
            ));
        }
        for skill in str_list(c.get("skills")) {
            let key = (skill.clone(), practice.to_string());
            if !stated.contains(&key) {
                errors.push(format!(
                    "claims: {}: practice text no longer appears as a Must in {skill}",
                    s(c, "id")
                ));
            }
            traced.insert(key);
        }
    }
    for (skill, text) in stated.difference(&traced) {
        let short: String = text.chars().take(70).collect();
        errors.push(format!(
            "skills/{skill}: Must practice has no traced claim: \"{short}\""
        ));
    }
    errors
}

pub fn claims(root: &Path) -> bool {
    let (errors, warnings, n) = claims_errors(root);
    println!("Evidence claims: {n}");
    finish(
        &errors,
        &warnings,
        "claim identifiers, sources, versions, strengths and conflicts are consistent",
        "claims are traced to sources; the validator does not re-read the sources.",
    )
}

// ---------------------------------------------------------------- freshness

const LIFECYCLE: &[&str] = &[
    "discovered",
    "inspected",
    "version-recorded",
    "monitored",
    "change-detected",
    "impact-assessed",
    "review-assigned",
    "update-approved",
    "retired",
];
pub const VERSION_KINDS: &[&str] = &[
    "git-commit",
    "release",
    "edition",
    "etag",
    "last-modified",
    "content-hash",
    "none",
];

pub fn freshness_errors(root: &Path) -> (Vec<String>, Vec<String>, usize) {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let Some(doc) = load(root, "evidence/source-freshness.json", &mut errors) else {
        return (errors, warnings, 0);
    };
    let ids = crate::sources::registry_ids(root);
    let records = doc["records"].as_array().cloned().unwrap_or_default();
    let mut seen = BTreeSet::new();
    let now = today();
    for r in &records {
        let id = s(r, "source_id");
        let at = format!("freshness: {id}");
        if !ids.contains(id) {
            errors.push(format!("{at}: not in the source registry"));
        }
        if !seen.insert(id.to_string()) {
            errors.push(format!("{at}: duplicate record"));
        }
        let state = s(r, "lifecycle_state");
        if !LIFECYCLE.contains(&state) {
            errors.push(format!("{at}: invalid lifecycle_state '{state}'"));
        }
        let kind = s(r, "version_kind");
        if !VERSION_KINDS.contains(&kind) {
            errors.push(format!("{at}: invalid version_kind '{kind}'"));
        }
        if kind != "none" && s(r, "recorded_version").is_empty() {
            errors.push(format!("{at}: recorded_version required for {kind}"));
        }
        if kind == "none" && s(r, "version_note").is_empty() {
            errors.push(format!(
                "{at}: explain why no stable version metadata exists"
            ));
        }
        if days(s(r, "recorded_on")).is_none() {
            errors.push(format!("{at}: recorded_on must be YYYY-MM-DD"));
        }
        let interval = r["check_interval_days"].as_i64().unwrap_or(0);
        if !(1..=730).contains(&interval) {
            errors.push(format!("{at}: check_interval_days must be 1-730"));
        }
        let last = s(r, "last_checked");
        if !last.is_empty() {
            match days(last) {
                None => errors.push(format!("{at}: last_checked must be YYYY-MM-DD")),
                Some(d) if d + interval < now => {
                    warnings.push(format!("{at}: freshness check overdue (last {last})"))
                }
                _ => {}
            }
        }
        if matches!(
            state,
            "change-detected" | "impact-assessed" | "review-assigned" | "update-approved"
        ) {
            let review = &r["review"];
            if s(review, "reason").is_empty() {
                errors.push(format!("{at}: {state} requires review.reason"));
            }
            if state != "change-detected" && str_list(review.get("affected_skills")).is_empty() {
                errors.push(format!("{at}: {state} requires review.affected_skills"));
            }
            if matches!(state, "review-assigned" | "update-approved")
                && s(review, "assignee").is_empty()
            {
                errors.push(format!("{at}: {state} requires review.assignee"));
            }
            if state == "update-approved"
                && (s(review, "decision").is_empty() || days(s(review, "decided_on")).is_none())
            {
                errors.push(format!(
                    "{at}: update-approved requires decision and decided_on"
                ));
            }
        }
    }
    for r in &records {
        let at = format!("freshness: {}", s(r, "source_id"));
        let c = &r["classification"];
        let level = |k: &str| ["high", "medium", "low"].contains(&s(c, k));
        if !level("risk") || !level("volatility") {
            errors.push(format!(
                "{at}: classification.risk and classification.volatility must be high, medium or low"
            ));
            continue;
        }
        for k in ["version_sensitive", "legal_significance"] {
            if !c[k].is_boolean() {
                errors.push(format!("{at}: classification.{k} must be true or false"));
            }
        }
        if s(c, "rationale").is_empty() {
            errors.push(format!("{at}: classification.rationale required"));
        }
        let max = max_interval(c);
        let interval = r["check_interval_days"].as_i64().unwrap_or(0);
        if interval > max {
            errors.push(format!(
                "{at}: check_interval_days {interval} exceeds {max} allowed for its risk class"
            ));
        }
    }
    // Every registered source is tracked so that a change can be traced to its impact.
    for id in &ids {
        if !seen.contains(id) {
            errors.push(format!(
                "freshness: registered source {id} has no freshness record"
            ));
        }
    }
    // Every externally audited source must be tracked.
    for path in files_with_ext(&root.join("evidence/external-audit"), "json") {
        let id = path.file_stem().unwrap().to_string_lossy().to_string();
        if !seen.contains(&id) {
            errors.push(format!(
                "freshness: audited source {id} has no freshness record"
            ));
        }
    }
    (errors, warnings, records.len())
}

/// Longest review interval permitted by a source's risk classification.
pub fn max_interval(c: &Value) -> i64 {
    let mut max = 730;
    if c["risk"] == "high" {
        max = max.min(365);
    }
    if c["volatility"] == "medium" || c["version_sensitive"] == json!(true) {
        max = max.min(180);
    }
    if c["legal_significance"] == json!(true) {
        max = max.min(180);
    }
    if c["volatility"] == "high" {
        max = max.min(90);
    }
    max
}

/// Everything in E2 that depends on a source: claims, skills, references, workflows,
/// evaluations, sectors, jurisdictions and principles. Used to plan human review of a change.
pub fn impact(root: &Path, source: &str) -> Value {
    let skills = skills_citing(root, source);
    let mut claims = Vec::new();
    let mut references = BTreeSet::new();
    for line in read(&root.join("evidence/claims.jsonl"))
        .unwrap_or_default()
        .lines()
    {
        let Ok(c) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if c["sources"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|x| s(x, "id") == source)
        {
            claims.push(s(&c, "id").to_string());
            references.extend(str_list(c.get("references")));
        }
    }
    let token = format!("(source: {source})");
    let principles: Vec<String> = files_with_ext(&root.join("principles"), "md")
        .into_iter()
        .filter(|p| read(p).is_ok_and(|t| t.contains(&token)))
        .map(|p| p.file_stem().unwrap().to_string_lossy().to_string())
        .collect();
    let skill_set: BTreeSet<&String> = skills.iter().collect();
    let workflows: Vec<String> = read_json(&root.join("playbooks/catalog.json"))
        .ok()
        .and_then(|c| c["processes"].as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter(|p| {
            str_list(p.get("skills"))
                .iter()
                .any(|k| skill_set.contains(k))
        })
        .map(|p| s(p, "id").to_string())
        .collect();
    let sectors: Vec<String> = read_json(&root.join("sectors/catalog.json"))
        .ok()
        .and_then(|c| c["sectors"].as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter(|x| {
            str_list(x.get("discovery_sources"))
                .iter()
                .any(|i| i == source)
                || str_list(x.get("skills"))
                    .iter()
                    .any(|k| skill_set.contains(k))
        })
        .map(|x| s(x, "id").to_string())
        .collect();
    let jurisdictions: Vec<String> = files_with_ext(&root.join("jurisdiction"), "json")
        .into_iter()
        .filter(|p| read(p).is_ok_and(|t| t.contains(&format!("\"{source}\""))))
        .map(|p| rel(root, &p))
        .collect();
    let evaluations: Vec<String> = read(&root.join("evaluations/scenarios.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| skill_set.contains(&s(v, "skill").to_string()))
        .map(|v| s(&v, "id").to_string())
        .collect();
    json!({
        "claims": claims,
        "skills": skills,
        "references": references,
        "workflows": workflows,
        "evaluations": evaluations,
        "sectors": sectors,
        "jurisdictions": jurisdictions,
        "principles": principles,
    })
}

/// Prints the impact of a source change and the review work items it creates.
pub fn impact_report(root: &Path, source: &str) -> bool {
    if !crate::sources::registry_ids(root).contains(source) {
        println!("ERROR: {source} is not in the source registry");
        return false;
    }
    let i = impact(root, source);
    let work: Vec<String> = work_items(source, &i);
    let out = json!({"source_id": source, "impact": i, "work_items": work,
        "note": "Impact is derived from recorded mappings. Knowledge is never rewritten automatically; each item needs review and approval."});
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
    true
}

fn work_items(source: &str, i: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for c in str_list(i.get("claims")) {
        out.push(format!("Re-verify claim {c} against the changed {source}"));
    }
    for k in str_list(i.get("skills")) {
        out.push(format!("Review skills/{k} guidance derived from {source}"));
    }
    for p in str_list(i.get("principles")) {
        out.push(format!("Review principles/{p}.md evidence section"));
    }
    for j in str_list(i.get("jurisdictions")) {
        out.push(format!("Qualified review of {j}"));
    }
    out
}

pub fn freshness(root: &Path) -> bool {
    let (errors, warnings, n) = freshness_errors(root);
    println!("Freshness records: {n}");
    finish(
        &errors,
        &warnings,
        "source lifecycle and version metadata are consistent",
        "offline check; run `e2 check-freshness --network` to compare recorded versions with live sources.",
    )
}

/// Compares recorded version metadata with live sources. Never edits records.
pub fn check_freshness(
    root: &Path,
    network: bool,
    timeout: f64,
    report_path: Option<&Path>,
) -> bool {
    if network && let Some(error) = crate::sources::network_settings_error(timeout, 1) {
        println!("ERROR: {error}");
        return false;
    }
    let (errors, _, _) = freshness_errors(root);
    if !report(&errors, "FAIL") {
        return false;
    }
    let doc = read_json(&root.join("evidence/source-freshness.json")).unwrap_or_default();
    let registry: BTreeMap<String, Option<String>> = crate::sources::registry(root)
        .into_iter()
        .map(|r| (r.id, r.url))
        .collect();
    let mut results = Vec::new();
    let mut changed = 0;
    for r in doc["records"].as_array().into_iter().flatten() {
        let id = s(r, "source_id");
        let kind = s(r, "version_kind");
        let recorded = s(r, "recorded_version");
        let url = r
            .get("check_url")
            .and_then(Value::as_str)
            .map(String::from)
            .or_else(|| registry.get(id).cloned().flatten())
            .unwrap_or_default();
        let (status, observed, detail) = if !network {
            (
                "not-checked",
                String::new(),
                "network checks disabled".to_string(),
            )
        } else {
            probe(kind, &url, recorded, timeout)
        };
        if status == "changed" {
            changed += 1;
        }
        println!("{status:<12} {id} ({kind}) {detail}");
        results.push(json!({
            "source_id": id,
            "version_kind": kind,
            "recorded_version": recorded,
            "observed_version": observed,
            "status": status,
            "detail": detail,
            "impact": if status == "unchanged" || status == "not-checked" { Value::Null } else { impact(root, id) },
            "work_items": if status == "changed" { json!(work_items(id, &impact(root, id))) } else { json!([]) },
        }));
    }
    let summary = json!({
        "generated_by": "e2 check-freshness",
        "network": network,
        "note": "changed means review is required and work_items list what to re-review; removed-or-moved, access-restricted, rate-limited, unavailable and unknown mean the check could not establish freshness (network, rate limit, authentication or missing metadata) and is not evidence that the source changed or is invalid. Records are never edited automatically.",
        "changed": changed,
        "results": results,
    });
    if let Some(path) = report_path {
        let text = serde_json::to_string_pretty(&summary).unwrap() + "\n";
        if let Err(e) = std::fs::write(path, text) {
            println!("ERROR: cannot write {}: {e}", path.display());
            return false;
        }
    }
    println!(
        "Freshness: {changed} changed source(s) need review; unknown results are not failures."
    );
    true
}

/// Drops the weak-validator prefix and content-encoding suffixes that CDNs add
/// to the same representation, so compression alone does not read as a change.
fn normalise_etag(v: &str) -> String {
    let v = v.trim();
    let v = v.strip_prefix("W/").unwrap_or(v).trim_matches('"');
    let v = ["-gzip", "-br", "-zstd", "-deflate", ";gzip", ";br"]
        .iter()
        .find_map(|sfx| v.strip_suffix(sfx))
        .unwrap_or(v);
    v.to_string()
}

fn probe(kind: &str, url: &str, recorded: &str, timeout: f64) -> (&'static str, String, String) {
    if url.is_empty() {
        return ("unknown", String::new(), "no URL".into());
    }
    match kind {
        "git-commit" => {
            let out = std::process::Command::new("git")
                .args(["ls-remote", url, "HEAD"])
                .env("GIT_TERMINAL_PROMPT", "0")
                .output();
            match out {
                Ok(o) if o.status.success() => {
                    let sha = String::from_utf8_lossy(&o.stdout)
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .to_string();
                    if sha.is_empty() {
                        ("unknown", sha, "empty ls-remote response".into())
                    } else if sha.starts_with(recorded) {
                        ("unchanged", sha, "HEAD matches recorded commit".into())
                    } else {
                        (
                            "changed",
                            sha.clone(),
                            format!("HEAD {sha} differs from {recorded}"),
                        )
                    }
                }
                Ok(o) => (
                    "unknown",
                    String::new(),
                    format!(
                        "git ls-remote failed: {}",
                        String::from_utf8_lossy(&o.stderr).trim()
                    ),
                ),
                Err(e) => ("unknown", String::new(), format!("git unavailable: {e}")),
            }
        }
        "etag" | "last-modified" => {
            // Same trust store as `check-sources`: the operating system's, not only bundled roots.
            let tls = ureq::tls::TlsConfig::builder()
                .root_certs(ureq::tls::RootCerts::PlatformVerifier)
                .build();
            let agent = ureq::Agent::config_builder()
                .timeout_global(Some(std::time::Duration::from_secs_f64(timeout)))
                .tls_config(tls)
                .http_status_as_error(false)
                .build()
                .new_agent();
            match agent.head(url).call() {
                Ok(resp) if resp.status().is_success() => {
                    let header = if kind == "etag" {
                        "etag"
                    } else {
                        "last-modified"
                    };
                    match resp.headers().get(header).and_then(|h| h.to_str().ok()) {
                        Some(v)
                            if v == recorded
                                || (kind == "etag"
                                    && normalise_etag(v) == normalise_etag(recorded)) =>
                        {
                            ("unchanged", v.into(), format!("{header} matches"))
                        }
                        Some(v) => (
                            "changed",
                            v.into(),
                            format!("{header} differs from recorded value"),
                        ),
                        None => ("unknown", String::new(), format!("server sent no {header}")),
                    }
                }
                Ok(resp) => {
                    let code = resp.status().as_u16();
                    let status = match code {
                        404 | 410 => "removed-or-moved",
                        401 | 403 => "access-restricted",
                        429 => "rate-limited",
                        500..=599 => "unavailable",
                        _ => "unknown",
                    };
                    (
                        status,
                        String::new(),
                        format!("HTTP {code}; not evidence that the source is invalid"),
                    )
                }
                Err(e) => ("unavailable", String::new(), format!("request failed: {e}")),
            }
        }
        _ => (
            "unknown",
            String::new(),
            format!("{kind} versions need manual review against the publisher"),
        ),
    }
}

// ---------------------------------------------------------------- expert reviews

pub fn reviews_errors(root: &Path) -> (Vec<String>, usize) {
    let mut errors = Vec::new();
    let Some(doc) = load(root, "evidence/expert-reviews.json", &mut errors) else {
        return (errors, 0);
    };
    let skills = skill_names(root);
    let sector_ids: BTreeSet<String> = read_json(&root.join("sectors/catalog.json"))
        .ok()
        .and_then(|v| {
            v["sectors"]
                .as_array()
                .map(|a| a.iter().map(|x| s(x, "id").to_string()).collect())
        })
        .unwrap_or_default();
    let records = doc["records"].as_array().cloned().unwrap_or_default();
    let mut covered = BTreeSet::new();
    let mut ids = BTreeSet::new();
    for r in &records {
        let id = s(r, "id");
        let at = format!("expert-reviews: {id}");
        if !ids.insert(id.to_string()) {
            errors.push(format!("{at}: duplicate id"));
        }
        for sector in str_list(r.get("sectors")) {
            if !sector_ids.contains(&sector) {
                errors.push(format!("{at}: unknown sector {sector}"));
            }
        }
        for k in str_list(r.get("skills")) {
            if !skills.contains(&k) {
                errors.push(format!("{at}: unknown skill {k}"));
            }
            covered.insert(k);
        }
        for key in ["domain", "required_expertise", "review_scope"] {
            if s(r, key).is_empty() {
                errors.push(format!("{at}: missing {key}"));
            }
        }
        let status = s(r, "status");
        if !REVIEW_STATES.contains(&status) {
            errors.push(format!("{at}: invalid status '{status}'"));
        }
        let reviewer = &r["reviewer"];
        let reviewed = matches!(
            status,
            "in-review"
                | "changes-required"
                | "reviewed-with-limitations"
                | "approved"
                | "superseded"
        );
        if reviewed {
            if s(reviewer, "name").is_empty() || s(reviewer, "qualification").is_empty() {
                errors.push(format!(
                    "{at}: {status} requires a named, qualified reviewer"
                ));
            }
            if reviewer["independent"] != json!(true) || reviewer["ai_generated"] == json!(true) {
                errors.push(format!(
                    "{at}: {status} requires an independent human reviewer; self or AI review does not count"
                ));
            }
            if days(s(r, "review_date")).is_none() {
                errors.push(format!("{at}: {status} requires review_date"));
            }
            if str_list(r.get("evidence_reviewed")).is_empty() {
                errors.push(format!("{at}: {status} requires evidence_reviewed"));
            }
        } else if !reviewer.is_null() {
            errors.push(format!("{at}: {status} must not record a reviewer"));
        }
        if status == "changes-required" && str_list(r.get("corrections_required")).is_empty() {
            errors.push(format!("{at}: changes-required needs corrections_required"));
        }
        if matches!(status, "approved" | "reviewed-with-limitations")
            && days(s(r, "next_review_date")).is_none()
        {
            errors.push(format!("{at}: {status} requires next_review_date"));
        }
        if r["qualified_human_review_required_for_outputs"] != json!(true) {
            errors.push(format!(
                "{at}: regulated outputs must keep qualified_human_review_required_for_outputs"
            ));
        }
    }
    for k in str_list(doc.get("priority_skills")) {
        if !covered.contains(&k) {
            errors.push(format!(
                "expert-reviews: priority skill {k} has no review record"
            ));
        }
    }
    (errors, records.len())
}

pub fn reviews(root: &Path) -> bool {
    let (errors, n) = reviews_errors(root);
    println!("Expert review records: {n}");
    finish(
        &errors,
        &[],
        "expert review records use valid states and never claim unreviewed approval",
        "the file records review status; it cannot authenticate reviewer identity.",
    )
}

// ---------------------------------------------------------------- gap register and coverage roadmap

pub fn audit_errors(root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    if let Some(reg) = load(root, "audit/gap-register.json", &mut errors) {
        let mut ids = BTreeSet::new();
        for g in reg["gaps"].as_array().into_iter().flatten() {
            let id = s(g, "id");
            if !ids.insert(id.to_string()) {
                errors.push(format!("gap-register: duplicate {id}"));
            }
            for key in ["area", "issue", "correction", "verification"] {
                if s(g, key).is_empty() {
                    errors.push(format!("gap-register: {id} missing {key}"));
                }
            }
            if !["critical", "high", "medium", "low"].contains(&s(g, "severity")) {
                errors.push(format!("gap-register: {id} invalid severity"));
            }
            match s(g, "status") {
                "open" | "in-progress" => {}
                "done" if !s(g, "evidence").is_empty() => {}
                "deferred" if !s(g, "reason").is_empty() => {}
                "done" => errors.push(format!("gap-register: {id} done without evidence")),
                "deferred" => errors.push(format!("gap-register: {id} deferred without reason")),
                other => errors.push(format!("gap-register: {id} invalid status '{other}'")),
            }
        }
    }
    if let Some(cov) = load(root, "audit/technology-coverage.json", &mut errors) {
        let routing = read_json(&root.join("skills/routing.json")).unwrap_or_default();
        for t in cov["technologies"].as_array().into_iter().flatten() {
            let name = s(t, "technology");
            let at = format!("technology-coverage: {name}");
            if s(t, "rationale").is_empty() || s(t, "area").is_empty() {
                errors.push(format!("{at}: area and rationale required"));
            }
            if !["P1", "P2", "P3"].contains(&s(t, "priority")) {
                errors.push(format!("{at}: priority must be P1, P2 or P3"));
            }
            let skills = str_list(t.get("e2_skills"));
            for k in &skills {
                if routing["skills"].get(k).is_none() {
                    errors.push(format!("{at}: unknown skill {k}"));
                }
            }
            for f in str_list(t.get("e2_references")) {
                if !safe_rel(&f) || !root.join(&f).is_file() {
                    errors.push(format!("{at}: reference not found: {f}"));
                }
            }
            match s(t, "decision") {
                "specialist-skill" => {
                    if !skills
                        .iter()
                        .any(|k| s(&routing["skills"][k.as_str()], "layer") == "specialist")
                    {
                        errors.push(format!(
                            "{at}: specialist-skill must name a specialist skill"
                        ));
                    }
                }
                "reference" => {
                    if str_list(t.get("e2_references")).is_empty() {
                        errors.push(format!(
                            "{at}: reference decision must name the reference file"
                        ));
                    }
                }
                "existing-coverage" if skills.is_empty() => {
                    errors.push(format!("{at}: existing-coverage must name skills"));
                }
                "existing-coverage" | "deferred" => {}
                other => errors.push(format!("{at}: invalid decision '{other}'")),
            }
        }
    }
    errors.extend(domain_errors(root).0);
    errors
}

const DOMAIN_STATES: &[&str] = &[
    "discovered",
    "researched",
    "documented",
    "implemented",
    "reviewed",
    "evaluated",
    "production-validated",
];

fn skill_text(root: &Path, skill: &str) -> String {
    let mut out = String::new();
    let dir = root.join("skills").join(skill);
    for p in files_with_ext(&dir, "md")
        .into_iter()
        .chain(files_with_ext(&dir.join("references"), "md"))
    {
        out.push_str(&read(&p).unwrap_or_default().to_lowercase());
        out.push('\n');
    }
    out
}

/// Recomputes each subdomain's coverage state from repository evidence; returns errors and a
/// per-state tally. The ladder is strict, so an evaluated run without a human review stays at
/// `implemented`.
pub fn domain_errors(root: &Path) -> (Vec<String>, BTreeMap<String, usize>) {
    let mut errors = Vec::new();
    let mut tally = BTreeMap::new();
    let Some(doc) = load(root, "audit/domain-coverage.json", &mut errors) else {
        return (errors, tally);
    };
    let skills = skill_names(root);
    let sources = source_map(root);
    let scenarios = jsonl(root, "evaluations/scenarios.jsonl", &mut Vec::new());
    let runs = crate::knowledge::recorded_runs(root);
    let reviewed: BTreeSet<String> = read_json(&root.join("evidence/expert-reviews.json"))
        .ok()
        .and_then(|d| d["records"].as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter(|r| matches!(s(r, "status"), "approved" | "reviewed-with-limitations"))
        .flat_map(|r| str_list(r.get("skills")))
        .collect();
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    let mut ids = BTreeSet::new();
    for d in doc["domains"].as_array().into_iter().flatten() {
        for sd in d["subdomains"].as_array().into_iter().flatten() {
            let id = s(sd, "id");
            let at = format!("domain-coverage: {}/{id}", s(d, "id"));
            if !ids.insert(id.to_string()) {
                errors.push(format!("{at}: duplicate subdomain id"));
            }
            let mapped = str_list(sd.get("skills"));
            for k in &mapped {
                if !skills.contains(k) {
                    errors.push(format!("{at}: unknown skill {k}"));
                }
            }
            let mapped: Vec<String> = mapped.into_iter().filter(|k| skills.contains(k)).collect();
            let signals: Vec<String> = str_list(sd.get("signals"))
                .iter()
                .map(|t| t.to_lowercase())
                .collect();
            let mut level = 0;
            if mapped
                .iter()
                .any(|k| sources.get(k).is_some_and(|v| !v.is_empty()))
            {
                level = 1;
                if mapped.iter().any(|k| {
                    let t = texts
                        .entry(k.clone())
                        .or_insert_with(|| skill_text(root, k));
                    signals.iter().any(|sig| t.contains(sig.as_str()))
                }) {
                    level = 2;
                    let exercised: Vec<&Value> = scenarios
                        .iter()
                        .filter(|sc| mapped.iter().any(|k| k == s(sc, "skill")))
                        .collect();
                    if !exercised.is_empty() {
                        level = 3;
                        if mapped.iter().any(|k| reviewed.contains(k)) {
                            level = 4;
                            let passed = exercised.iter().any(|sc| {
                                let bound = format!("{}@", s(sc, "skill"));
                                runs.iter().any(|r| {
                                    s(r, "scenario_id") == s(sc, "id")
                                        && s(&r["metadata"], "skill_version").starts_with(&bound)
                                        && crate::score::run_succeeded(r)
                                })
                            });
                            if passed {
                                level = 5;
                            }
                        }
                    }
                }
            }
            let computed = DOMAIN_STATES[level];
            let declared = s(sd, "state");
            if declared != computed {
                errors.push(format!(
                    "{at}: declared state '{declared}' but evidence supports '{computed}'"
                ));
            }
            if level < 2 && s(sd, "gap").is_empty() {
                errors.push(format!("{at}: below documented, so a gap must be recorded"));
            }
            *tally.entry(computed.to_string()).or_insert(0) += 1;
        }
    }
    (errors, tally)
}

pub fn audit(root: &Path) -> bool {
    let errors = audit_errors(root);
    let (_, tally) = domain_errors(root);
    let summary: Vec<String> = DOMAIN_STATES
        .iter()
        .filter_map(|k| tally.get(*k).map(|n| format!("{k} {n}")))
        .collect();
    println!("Domain coverage: {}", summary.join(", "));
    finish(
        &errors,
        &[],
        "gap register and technology coverage roadmap are consistent",
        "",
    )
}

// ---------------------------------------------------------------- generated counts

const COUNT_START: &str = "<!-- e2:counts:start -->";
const COUNT_END: &str = "<!-- e2:counts:end -->";
const COUNT_FILES: &[&str] = &["README.md", "IMPLEMENTATION_STATUS.md"];

fn count_lines(root: &Path, rel: &str) -> usize {
    read(&root.join(rel))
        .map(|t| t.lines().filter(|l| !l.trim().is_empty()).count())
        .unwrap_or(0)
}

fn reference_files(root: &Path) -> usize {
    fn walk(dir: &Path, n: &mut usize) {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, n);
            } else if p.file_name().is_some_and(|f| f != "SKILL.md") {
                *n += 1;
            }
        }
    }
    let mut n = 0;
    for skill in skill_files(root) {
        walk(skill.parent().unwrap(), &mut n);
    }
    n
}

/// The generated counts table.
pub fn counts_block(root: &Path) -> String {
    let routing = read_json(&root.join("skills/routing.json")).unwrap_or_default();
    let specialists = routing["skills"]
        .as_object()
        .map(|o| o.values().filter(|v| s(v, "layer") == "specialist").count())
        .unwrap_or(0);
    let third_party = read(&root.join("evidence/third-party-sources.yaml"))
        .map(|t| blocks_after(&t, "  - id: ").len())
        .unwrap_or(0);
    let audits = files_with_ext(&root.join("evidence/external-audit"), "json");
    let audit_records: usize = audits
        .iter()
        .filter_map(|p| read_json(p).ok())
        .map(|d| len_of(d.get("records")))
        .sum();
    let catalog = |rel: &str, key: &str| {
        read_json(&root.join(rel))
            .map(|v| len_of(v.get(key)))
            .unwrap_or(0)
    };
    let rows = [
        ("Skills", skill_names(root).len()),
        ("Specialist technology skills", specialists),
        ("Skill reference files", reference_files(root)),
        (
            "Evaluation scenarios",
            count_lines(root, "evaluations/scenarios.jsonl"),
        ),
        (
            "Registered sources",
            crate::sources::registry_ids(root).len(),
        ),
        ("Third-party licence records", third_party),
        ("External sources audited per file", audits.len()),
        ("External per-file audit records", audit_records),
        (
            "Evidence claims",
            count_lines(root, "evidence/claims.jsonl"),
        ),
        (
            "Process playbooks",
            catalog("playbooks/catalog.json", "processes"),
        ),
        (
            "Workflow specifications",
            files_with_ext(&root.join("workflows"), "json")
                .len()
                .saturating_sub(1),
        ),
        ("Sector packs", catalog("sectors/catalog.json", "sectors")),
        (
            "Jurisdiction starter packs",
            files_with_ext(&root.join("jurisdiction"), "json").len(),
        ),
        (
            "Expert review records",
            catalog("evidence/expert-reviews.json", "records"),
        ),
    ];
    let mut out = format!(
        "{COUNT_START}\n| Inventory (generated by `e2 counts --write`) | Count |\n|---|---:|\n"
    );
    for (k, v) in rows {
        out.push_str(&format!("| {k} | {v} |\n"));
    }
    out.push_str(COUNT_END);
    out
}

fn replace_block(text: &str, block: &str) -> Option<String> {
    let start = text.find(COUNT_START)?;
    let end = text[start..].find(COUNT_END)? + start + COUNT_END.len();
    Some(format!("{}{}{}", &text[..start], block, &text[end..]))
}

pub fn docs_errors(root: &Path) -> Vec<String> {
    let block = counts_block(root);
    let mut errors = Vec::new();
    for rel in COUNT_FILES {
        let text = read(&root.join(rel)).unwrap_or_default();
        match replace_block(&text, &block) {
            None => errors.push(format!("{rel}: missing generated counts block")),
            Some(new) if new != text => errors.push(format!(
                "{rel}: counts are out of date; run `e2 counts --write`"
            )),
            _ => {}
        }
    }
    errors
}

pub fn docs(root: &Path) -> bool {
    let errors = docs_errors(root);
    finish(
        &errors,
        &[],
        "documented inventory counts match repository contents",
        "",
    )
}

pub fn counts(root: &Path, write: bool) -> Result<(), String> {
    let block = counts_block(root);
    println!("{block}");
    if write {
        for rel in COUNT_FILES {
            let path = root.join(rel);
            let text = read(&path)?;
            let new = replace_block(&text, &block)
                .ok_or_else(|| format!("{rel}: missing {COUNT_START} ... {COUNT_END} markers"))?;
            if new != text {
                std::fs::write(&path, new).map_err(|e| format!("cannot write {rel}: {e}"))?;
                println!("Updated {rel}");
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- skill content reviews

/// SHA-256 of a file's text with line endings normalised, so reviews survive checkout settings.
pub fn content_hash(path: &Path) -> Option<String> {
    use sha2::{Digest, Sha256};
    let text = read(path).ok()?;
    Some(
        Sha256::digest(text.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
    )
}

/// Canonical content identity of a skill: SHA-256 of a manifest with one `<sha256>  <path>` line
/// per file of [`skill_review_files`] (sorted, LF-normalised), as `sha256sum` would print it.
/// Evaluation runs record it so evidence can be checked against the skill content it measured.
pub fn skill_content_hash(root: &Path, skill: &str) -> Option<String> {
    use sha2::{Digest, Sha256};
    let mut files = skill_review_files(root, skill);
    files.sort();
    let mut manifest = String::new();
    for f in &files {
        manifest.push_str(&format!("{}  {f}\n", content_hash(&root.join(f))?));
    }
    Some(
        Sha256::digest(manifest.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
    )
}

/// SKILL.md and every reference file of a skill, relative to the repository root.
pub fn skill_review_files(root: &Path, skill: &str) -> Vec<String> {
    let mut files = vec![format!("skills/{skill}/SKILL.md")];
    for p in files_with_ext(&root.join(format!("skills/{skill}/references")), "md") {
        files.push(rel(root, &p));
    }
    files
}

const REVIEWER_TYPES: &[&str] = &[
    "internal-ai-review",
    "maintainer-review",
    "independent-expert-review",
];
const RATINGS: &[&str] = &["meets", "partial", "gap", "not-applicable"];
const OUTCOMES: &[&str] = &["accepted", "accepted-with-limitations", "needs-work"];

pub fn skill_review_errors(root: &Path) -> (Vec<String>, Vec<String>, usize) {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let Some(rubric) = load(root, "audit/skill-quality-rubric.json", &mut errors) else {
        return (errors, warnings, 0);
    };
    let dims: Vec<(String, bool)> = rubric["dimensions"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|d| (s(d, "id").to_string(), d["critical"] == json!(true)))
        .collect();
    for d in rubric["dimensions"].as_array().into_iter().flatten() {
        if str_list(d.get("acceptance_criteria")).len() < 2 || s(d, "rejection_signal").is_empty() {
            errors.push(format!(
                "skill-quality-rubric: {} needs >= 2 acceptance_criteria and a rejection_signal",
                s(d, "id")
            ));
        }
    }
    if dims.len() < 18 {
        errors.push("skill-quality-rubric: all 18 quality dimensions are required".into());
    }
    let Some(doc) = load(root, "audit/skill-reviews.json", &mut errors) else {
        return (errors, warnings, 0);
    };
    let reviews = doc["reviews"].as_array().cloned().unwrap_or_default();
    let mut seen = BTreeSet::new();
    for r in &reviews {
        let skill = s(r, "skill");
        let at = format!("skill-reviews: {skill}");
        if !seen.insert(skill.to_string()) {
            errors.push(format!("{at}: duplicate review"));
        }
        if !root.join(format!("skills/{skill}/SKILL.md")).is_file() {
            errors.push(format!("{at}: no such skill"));
            continue;
        }
        if days(s(r, "reviewed_on")).is_none() {
            errors.push(format!("{at}: reviewed_on must be a valid date"));
        }
        let kind = s(r, "reviewer_type");
        if !REVIEWER_TYPES.contains(&kind) {
            errors.push(format!(
                "{at}: reviewer_type must be one of {REVIEWER_TYPES:?}"
            ));
        }
        if kind == "independent-expert-review" && s(r, "expert_review_id").is_empty() {
            errors.push(format!(
                "{at}: independent expert reviews must reference evidence/expert-reviews.json"
            ));
        }
        // Reviews are bound to exact file contents: any later edit makes the review stale.
        let files = &r["files"];
        let expected = skill_review_files(root, skill);
        for f in &expected {
            match (s(files, f), content_hash(&root.join(f))) {
                ("", _) => errors.push(format!("{at}: {f} was not reviewed")),
                (h, Some(now)) if h != now => errors.push(format!(
                    "{at}: {f} changed after review; re-review and update its hash"
                )),
                _ => {}
            }
        }
        for f in files.as_object().into_iter().flatten().map(|(k, _)| k) {
            if !expected.contains(f) {
                errors.push(format!(
                    "{at}: reviewed file {f} no longer belongs to the skill"
                ));
            }
        }
        let ratings = &r["dimensions"];
        let mut critical_gap = false;
        for (d, critical) in &dims {
            let rating = s(&ratings[d], "rating");
            if !RATINGS.contains(&rating) {
                errors.push(format!("{at}: dimension {d} needs a rating in {RATINGS:?}"));
                continue;
            }
            if rating != "meets" && s(&ratings[d], "note").len() < 15 {
                errors.push(format!("{at}: {d} rated {rating} must explain why in note"));
            }
            if rating == "gap" && *critical {
                critical_gap = true;
            }
        }
        let outcome = s(r, "outcome");
        if !OUTCOMES.contains(&outcome) {
            errors.push(format!("{at}: outcome must be one of {OUTCOMES:?}"));
        }
        if outcome == "accepted" && critical_gap {
            errors.push(format!(
                "{at}: cannot be accepted with a gap in a critical dimension"
            ));
        }
        if outcome != "accepted" && str_list(r.get("limitations")).is_empty() {
            errors.push(format!("{at}: {outcome} must list limitations"));
        }
        if outcome == "needs-work" {
            warnings.push(format!("{at}: review found work outstanding"));
        }
        if str_list(r.get("findings")).is_empty() {
            errors.push(format!(
                "{at}: record the substantive findings of the review"
            ));
        }
    }
    for k in skill_names(root) {
        if !seen.contains(&k) {
            errors.push(format!("skill-reviews: {k} has no content review"));
        }
    }
    (errors, warnings, reviews.len())
}

pub fn skill_reviews(root: &Path) -> bool {
    let (errors, warnings, n) = skill_review_errors(root);
    println!("Skill content reviews: {n}");
    finish(
        &errors,
        &warnings,
        "every skill and reference has a current content review against the rubric",
        "reviews are internal unless reviewer_type is independent-expert-review; they are not domain-expert sign-off.",
    )
}

/// Per-skill quality evidence assembled from recorded data; nothing is inferred.
pub fn quality_report(root: &Path, output: Option<&Path>) -> bool {
    let reviews: BTreeMap<String, Value> = read_json(&root.join("audit/skill-reviews.json"))
        .ok()
        .and_then(|d| d["reviews"].as_array().cloned())
        .unwrap_or_default()
        .into_iter()
        .map(|r| (s(&r, "skill").to_string(), r))
        .collect();
    let mut scenarios: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for l in read(&root.join("evaluations/scenarios.jsonl"))
        .unwrap_or_default()
        .lines()
    {
        if let Ok(v) = serde_json::from_str::<Value>(l) {
            *scenarios
                .entry(s(&v, "skill").to_string())
                .or_default()
                .entry(s(&v, "category").to_string())
                .or_default() += 1;
        }
    }
    let mut traced: BTreeMap<String, usize> = BTreeMap::new();
    for l in read(&root.join("evidence/claims.jsonl"))
        .unwrap_or_default()
        .lines()
    {
        if let Ok(v) = serde_json::from_str::<Value>(l)
            && !s(&v, "practice").is_empty()
        {
            for k in str_list(v.get("skills")) {
                *traced.entry(k).or_default() += 1;
            }
        }
    }
    let sources = source_map(root);
    let mut rows = Vec::new();
    for k in skill_names(root) {
        let text = read(&root.join(format!("skills/{k}/SKILL.md"))).unwrap_or_default();
        let musts = text.lines().filter(|l| l.contains("**Must:**")).count();
        let r = reviews.get(&k);
        let stale = r.is_some_and(|r| {
            skill_review_files(root, &k)
                .iter()
                .any(|f| content_hash(&root.join(f)).as_deref() != Some(s(&r["files"], f)))
        });
        rows.push(json!({
            "skill": k,
            "review_outcome": r.map(|r| s(r, "outcome")).unwrap_or("not-reviewed"),
            "reviewer_type": r.map(|r| s(r, "reviewer_type")).unwrap_or(""),
            "review_stale": stale,
            "must_practices": musts,
            "practice_claims": traced.get(&k).copied().unwrap_or(0),
            "references": skill_review_files(root, &k).len() - 1,
            "sources": sources.get(&k).map(Vec::len).unwrap_or(0),
            "scenarios": scenarios.get(&k).cloned().unwrap_or_default(),
        }));
    }
    let out = json!({"generated_by": "e2 quality-report", "skills": rows});
    let text = serde_json::to_string_pretty(&out).unwrap() + "\n";
    match output {
        Some(p) => {
            if let Err(e) = std::fs::write(p, &text) {
                println!("ERROR: cannot write {}: {e}", p.display());
                return false;
            }
            println!("Wrote {}", p.display());
        }
        None => print!("{text}"),
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_days() {
        assert_eq!(days("1970-01-01"), Some(0));
        assert_eq!(days("2000-03-01"), Some(11_017));
        assert_eq!(days("2024-13-01"), None);
        assert_eq!(days("24-01-01"), None);
        assert_eq!(days("2026-02-31"), None);
        assert_eq!(days("2026-04-31"), None);
        assert_eq!(days("2023-02-29"), None);
        assert_eq!(days("2024-02-29"), Some(19_782));
        assert_eq!(days("1900-02-29"), None);
        assert_eq!(days("2000-02-29"), Some(11_016));
    }

    #[test]
    fn etag_encoding_variants_are_equivalent() {
        assert_eq!(
            normalise_etag("W/\"6b2-98c\""),
            normalise_etag("\"6b2-98c\"")
        );
        assert_eq!(normalise_etag("\"abc-gzip\""), normalise_etag("\"abc\""));
        assert_ne!(normalise_etag("\"abc\""), normalise_etag("\"abd\""));
    }

    #[test]
    fn rejects_escaping_paths() {
        assert!(safe_rel("skills/a/SKILL.md"));
        assert!(!safe_rel("../x"));
        assert!(!safe_rel("/etc/passwd"));
        assert!(!safe_rel("a\\b"));
        assert!(!safe_rel(""));
    }
}
