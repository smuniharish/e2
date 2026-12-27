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
    "pending-review",
];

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
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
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

/// `skill -> [source ids]` from `evidence/skill-source-map.yaml`.
pub fn source_map(root: &Path) -> BTreeMap<String, Vec<String>> {
    let line_re = Regex::new(r"^  ([a-z0-9-]+): \[(.*?)\]$").unwrap();
    read(&root.join("evidence/skill-source-map.yaml"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| line_re.captures(l))
        .map(|c| {
            let ids = c[2]
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
                .collect();
            (c[1].to_string(), ids)
        })
        .collect()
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
                "covered-by-existing" if depth == "listing" => {
                    errors.push(format!(
                        "{at}: coverage cannot be judged from a listing alone"
                    ));
                }
                _ => {}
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
                    "external_path": s(r, "path"),
                    "capability": s(r, "capability"),
                    "decision": decision,
                    "e2_skill": skill,
                    "e2_references": r.get("e2_references").cloned().unwrap_or(json!([])),
                    "scenarios": scenarios.get(&skill).cloned().unwrap_or_default(),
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

pub fn external(root: &Path) -> bool {
    let (mut errors, total) = external_errors(root);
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
        if strength == "Must" {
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
    (errors, warnings, claims.len())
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
            "affected_skills": skills_citing(root, id),
        }));
    }
    let summary = json!({
        "generated_by": "e2 check-freshness",
        "network": network,
        "note": "changed means review is required; unknown means the check could not establish freshness (network, rate limit, authentication or missing metadata) and is not evidence that the source changed or is invalid. Records are never edited automatically.",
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
            let agent = ureq::Agent::config_builder()
                .timeout_global(Some(std::time::Duration::from_secs_f64(timeout)))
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
                        Some(v) if v == recorded => {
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
                Ok(resp) => ("unknown", String::new(), format!("HTTP {}", resp.status())),
                Err(e) => ("unknown", String::new(), format!("request failed: {e}")),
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
    errors
}

pub fn audit(root: &Path) -> bool {
    let errors = audit_errors(root);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_days() {
        assert_eq!(days("1970-01-01"), Some(0));
        assert_eq!(days("2000-03-01"), Some(11_017));
        assert_eq!(days("2024-13-01"), None);
        assert_eq!(days("24-01-01"), None);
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
