//! Offline structural validators for skills, scenarios, playbooks, sectors, workflows and packs.
use crate::util::*;
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;

const CATEGORIES: [&str; 3] = ["baseline", "edge-case", "tradeoff"];
/// Optional categories; a skill may add them on top of the three required ones.
const EXTRA_CATEGORIES: [&str; 3] = ["multi-step", "adversarial", "recovery"];
/// Skills whose core risk is an attacker must be tested against one.
const ADVERSARIAL_REQUIRED: [&str; 6] = [
    "security-engineering",
    "llm-agent-security",
    "web-application-security",
    "api-security",
    "threat-modeling",
    "security-incident-response",
];
/// SKILL.md files are loaded whole; longer detail belongs in linked reference files.
const MAX_SKILL_BYTES: usize = 20 * 1024;

fn categories_complete(found: &BTreeSet<String>) -> bool {
    CATEGORIES.iter().all(|c| found.contains(*c))
}

fn parse_frontmatter(
    text: &str,
    rel: &str,
    errors: &mut Vec<String>,
) -> Option<BTreeMap<String, String>> {
    if !text.starts_with("---\n") {
        errors.push(format!("{rel}: missing YAML frontmatter"));
        return None;
    }
    let parts: Vec<&str> = text.splitn(3, "---").collect();
    if parts.len() < 3 {
        errors.push(format!("{rel}: unterminated frontmatter"));
        return None;
    }
    let mut fields = BTreeMap::new();
    for line in parts[1].lines().filter(|l| !l.trim().is_empty()) {
        match line.split_once(':') {
            Some((key, value)) => {
                fields.insert(
                    key.trim().to_string(),
                    value.trim().trim_matches(['"', '\'']).to_string(),
                );
            }
            None => errors.push(format!("{rel}: invalid frontmatter line: {line}")),
        }
    }
    Some(fields)
}

/// Repository structure, skill metadata, source registry and source map.
pub fn repo(root: &Path) -> bool {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    for dir in [
        "skills",
        "principles",
        "evidence",
        "evaluations",
        "templates",
        "adapters",
        "src",
        "schemas",
    ] {
        if !root.join(dir).is_dir() {
            errors.push(format!("missing directory: {dir}"));
        }
    }
    let ordered_step = Regex::new(r"(?m)^\d+\. ").unwrap();
    let skill_files = skill_files(root);
    if skill_files.is_empty() {
        errors.push("no skills found".into());
    }
    let mut seen = BTreeSet::new();
    let mut texts = Vec::new();
    for path in &skill_files {
        let rel = rel(root, path);
        let text = match read(path) {
            Ok(t) => t,
            Err(e) => {
                errors.push(e);
                continue;
            }
        };
        let Some(fm) = parse_frontmatter(&text, &rel, &mut errors) else {
            continue;
        };
        let name = fm.get("name").cloned().unwrap_or_default();
        let desc = fm.get("description").cloned().unwrap_or_default();
        let dir = path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("");
        if !KEBAB.is_match(&name) {
            errors.push(format!("{rel}: invalid skill name '{name}'"));
        }
        if name != dir {
            errors.push(format!("{rel}: frontmatter name does not match directory"));
        }
        if !seen.insert(name.clone()) {
            errors.push(format!("duplicate skill name: {name}"));
        }
        let desc_len = desc.chars().count();
        if desc_len < 20 {
            errors.push(format!("{rel}: description too short"));
        }
        if desc_len > 1024 {
            errors.push(format!("{rel}: description exceeds 1024 characters"));
        }
        if name.chars().count() > 64 {
            errors.push(format!("{rel}: skill name exceeds 64 characters"));
        }
        for heading in [
            "## Workflow",
            "## Decision guidance",
            "## Verification",
            "## Common failure modes",
            "## Expected output",
        ] {
            if !text.contains(heading) {
                errors.push(format!("{rel}: missing {heading}"));
            }
        }
        if text.chars().count() < 2500 {
            warnings.push(format!(
                "{rel}: skill may be too shallow; review operational depth"
            ));
        }
        if text.len() > MAX_SKILL_BYTES {
            errors.push(format!(
                "{rel}: {} bytes exceeds the {MAX_SKILL_BYTES}-byte limit; move detail into a linked references/ file",
                text.len()
            ));
        }
        if text.contains("TODO") || text.contains("PLACEHOLDER") {
            warnings.push(format!("{rel}: contains TODO/PLACEHOLDER text"));
        }
        if ordered_step.find_iter(&text).count() < 5 {
            errors.push(format!("{rel}: workflow has fewer than five ordered steps"));
        }
        texts.push((dir.to_string(), text));
    }

    let scenario_text = read(&root.join("evaluations/scenarios.jsonl")).unwrap_or_default();
    let mut scenario_ids = HashSet::new();
    let mut scenario_skills = BTreeSet::new();
    for (n, line) in scenario_text.lines().enumerate().map(|(i, l)| (i + 1, l)) {
        if line.trim().is_empty() {
            continue;
        }
        let obj: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => {
                errors.push(format!("scenarios.jsonl:{n}: invalid JSON: {e}"));
                continue;
            }
        };
        let missing: Vec<&str> = [
            "context",
            "evaluation_dimensions",
            "expected_properties",
            "id",
            "skill",
            "task",
        ]
        .into_iter()
        .filter(|k| obj.get(k).is_none())
        .collect();
        if !missing.is_empty() {
            errors.push(format!(
                "scenarios.jsonl:{n}: missing fields {}",
                list(&missing)
            ));
        }
        if !scenario_ids.insert(obj.get("id").map(Value::to_string).unwrap_or_default()) {
            errors.push(format!(
                "scenarios.jsonl:{n}: duplicate id {}",
                disp(obj.get("id"))
            ));
        }
        let skill = disp(obj.get("skill"));
        if !seen.contains(&skill) {
            errors.push(format!("scenarios.jsonl:{n}: unknown skill {skill}"));
        }
        scenario_skills.insert(skill);
    }

    let registry = read(&root.join("evidence/source-registry.yaml")).unwrap_or_default();
    let id_line = Regex::new(r"(?m)^  - id: ([a-z0-9-]+)$").unwrap();
    let id_list: Vec<&str> = id_line
        .captures_iter(&registry)
        .map(|c| c.get(1).unwrap().as_str())
        .collect();
    let source_ids: BTreeSet<&str> = id_list.iter().copied().collect();
    let evidence_line = Regex::new(r"(?m)^    evidence: E[1-5]$").unwrap();
    let url_line = Regex::new(r"(?m)^    url: (https?://\S+)$").unwrap();
    for block in blocks_after(&registry, "  - id: ") {
        let sid = block.lines().next().unwrap_or("").trim();
        for field in ["title", "publisher", "type", "evidence", "url", "caveat"] {
            let present = block
                .lines()
                .any(|l| l.starts_with(&format!("    {field}:")));
            if !present {
                errors.push(format!("source registry: {sid} missing {field}"));
            }
        }
        if !evidence_line.is_match(block) {
            errors.push(format!("source registry: {sid} has invalid evidence class"));
        }
        if !url_line.is_match(block) {
            errors.push(format!("source registry: {sid} has missing or invalid URL"));
        }
    }
    if id_list.len() != source_ids.len() {
        errors.push("source registry contains duplicate source IDs".into());
    }

    let map_path = root.join("evidence/skill-source-map.yaml");
    if map_path.exists() {
        let map_line = Regex::new(r"^  ([a-z0-9-]+): \[(.*?)\]$").unwrap();
        let mut mapped = BTreeSet::new();
        let mut supporting = BTreeSet::new();
        let mut part = "";
        for line in read(&map_path).unwrap_or_default().lines() {
            if let Some(name) = line
                .strip_suffix(':')
                .filter(|n| !n.starts_with([' ', '#']))
            {
                part = if name == "supporting" {
                    "supporting"
                } else {
                    "map"
                };
                continue;
            }
            let Some(c) = map_line.captures(line) else {
                continue;
            };
            let skill = c[1].to_string();
            let keys = if part == "supporting" {
                &mut supporting
            } else {
                &mut mapped
            };
            if !keys.insert(skill.clone()) {
                errors.push(format!("skill-source-map: duplicate {part} key {skill}"));
                continue;
            }
            for id in c[2].split(',').map(str::trim).filter(|s| !s.is_empty()) {
                if !source_ids.contains(id) {
                    errors.push(format!(
                        "skill-source-map: unknown source id {id} for {skill}"
                    ));
                }
            }
        }
        for skill in seen.difference(&mapped) {
            errors.push(format!("skill-source-map: missing mapping for {skill}"));
        }
        for skill in mapped.difference(&seen) {
            errors.push(format!(
                "skill-source-map: mapping for unknown skill {skill}"
            ));
        }
        for skill in supporting.difference(&mapped) {
            errors.push(format!(
                "skill-source-map: supporting sources for unmapped skill {skill}"
            ));
        }
        let label = Regex::new(r"^- \*\*(Must|Should|Consider):\*\* \S").unwrap();
        for (name, text) in &texts {
            if text.lines().any(|l| l == "## Evidence and references") {
                errors.push(format!("{name}: keep source references in evidence/skill-source-map.yaml, not in the skill file"));
            }
            if !text.lines().any(|l| l == "## Core practices") {
                errors.push(format!("{name}: missing ## Core practices section carrying the substance of its mapped sources"));
            }
            if let Some(core) = section(text, "## Core practices", false) {
                for bullet in core.lines().filter(|l| l.starts_with("- ")) {
                    if !label.is_match(bullet) {
                        let short: String = bullet.chars().take(60).collect();
                        errors.push(format!("{name}: core practice must start with **Must:**, **Should:** or **Consider:**: {short}"));
                    }
                }
            }
        }
    }
    if !seen.is_subset(&scenario_skills) {
        errors.push("one or more skills have no evaluation scenario".into());
    }

    if let Ok(selection) = read(&root.join("skills/SELECTION.md")) {
        let refs = Regex::new(r"`([a-z0-9]+(?:-[a-z0-9]+)*)`").unwrap();
        let referenced: BTreeSet<&str> = refs
            .captures_iter(&selection)
            .map(|c| c.get(1).unwrap().as_str())
            .collect();
        for missing in referenced.into_iter().filter(|r| !seen.contains(*r)) {
            errors.push(format!(
                "skill selection guide: references missing skill {missing}"
            ));
        }
    }

    skill_assets(root, &seen, &mut errors);
    third_party_records(root, &source_ids, &seen, &mut errors);

    for file in [
        "README.md",
        "AGENTS.md",
        "LICENSE",
        "CONTRIBUTING.md",
        "SECURITY.md",
        "evidence/EVIDENCE_MODEL.md",
        "evidence/source-registry.yaml",
        "evidence/skill-source-map.yaml",
        "evaluations/scenarios.jsonl",
        "schemas/evaluation-scenario.schema.json",
    ] {
        if !root.join(file).is_file() {
            errors.push(format!("missing required file: {file}"));
        }
    }

    println!("Skills: {}", skill_files.len());
    println!("Evaluation scenarios: {}", scenario_ids.len());
    println!("Warnings: {}", warnings.len());
    for w in &warnings {
        println!("WARN: {w}");
    }
    if !report(&errors, "FAILED") {
        return false;
    }
    println!("PASS: repository structure and skill metadata are valid");
    true
}

fn collect_files(dir: &Path, out: &mut Vec<std::path::PathBuf>, errors: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        match entry.file_type() {
            Ok(kind) if kind.is_symlink() => {
                errors.push(format!("symlink not allowed in skills: {}", path.display()))
            }
            Ok(kind) if kind.is_dir() => collect_files(&path, out, errors),
            Ok(_) => out.push(path),
            Err(e) => errors.push(format!("{}: {e}", path.display())),
        }
    }
}

/// Every supporting file in a skill must be linked from that skill's Markdown,
/// so exported skills carry no orphaned or unreviewed assets.
fn skill_assets(root: &Path, skills: &BTreeSet<String>, errors: &mut Vec<String>) {
    let target = Regex::new(r"\]\(([^)\s#]+)").unwrap();
    for name in skills {
        let dir = root.join("skills").join(name);
        let mut files = Vec::new();
        collect_files(&dir, &mut files, errors);
        let mut linked = BTreeSet::new();
        for md in files
            .iter()
            .filter(|p| p.extension().is_some_and(|e| e == "md"))
        {
            let base = md.parent().unwrap_or(&dir);
            for c in target.captures_iter(&read(md).unwrap_or_default()) {
                let link = &c[1];
                if !link.contains("://") {
                    linked.insert(crate::util::normalize(&base.join(link)));
                }
            }
        }
        for file in files.iter().filter(|p| !p.ends_with("SKILL.md")) {
            if !linked.contains(&crate::util::normalize(file)) {
                errors.push(format!(
                    "{}: orphaned skill asset; link it from the skill or remove it",
                    rel(root, file)
                ));
            }
        }
    }
}

/// Licence and integration records for third-party sources whose knowledge E2 absorbed.
fn third_party_records(
    root: &Path,
    source_ids: &BTreeSet<&str>,
    skills: &BTreeSet<String>,
    errors: &mut Vec<String>,
) {
    let path = root.join("evidence/third-party-sources.yaml");
    let Ok(text) = read(&path) else {
        errors.push("missing required file: evidence/third-party-sources.yaml".into());
        return;
    };
    let list_line = Regex::new(r"(?m)^    integrated_into: \[(.*?)\]$").unwrap();
    let mut seen = BTreeSet::new();
    for block in blocks_after(&text, "  - id: ") {
        let id = block.lines().next().unwrap_or("").trim().to_string();
        if !source_ids.contains(id.as_str()) {
            errors.push(format!(
                "third-party-sources: {id} is not in the source registry"
            ));
        }
        if !seen.insert(id.clone()) {
            errors.push(format!("third-party-sources: duplicate record {id}"));
        }
        for field in [
            "licence",
            "licence_evidence",
            "reproduction",
            "treatment",
            "inspected",
        ] {
            if !block
                .lines()
                .any(|l| l.starts_with(&format!("    {field}:")))
            {
                errors.push(format!("third-party-sources: {id} missing {field}"));
            }
        }
        if !block.lines().any(|l| l == "    reproduction: none") {
            errors.push(format!(
                "third-party-sources: {id} reproduces third-party text; record notices and a reviewed licence decision first"
            ));
        }
        match list_line.captures(block) {
            Some(c) => {
                for skill in c[1].split(',').map(str::trim).filter(|s| !s.is_empty()) {
                    if !skills.contains(skill) {
                        errors.push(format!(
                            "third-party-sources: {id} maps to unknown skill {skill}"
                        ));
                    }
                }
            }
            None => errors.push(format!("third-party-sources: {id} missing integrated_into")),
        }
    }
}

/// Every recorded `evaluations/<run>/results.json` must pass the scorer's validation, reference
/// defined scenarios and use run IDs that are unique across all recorded runs.
fn recorded_run_errors(root: &Path, scenario_ids: &HashSet<String>) -> Vec<String> {
    let mut errors = Vec::new();
    let mut run_ids = HashSet::new();
    let mut dirs: Vec<_> = std::fs::read_dir(root.join("evaluations"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|d| d.path().join("results.json"))
        .filter(|p| p.is_file())
        .collect();
    dirs.sort();
    for path in dirs {
        let at = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let data = match read_json(&path) {
            Ok(v) => v,
            Err(e) => {
                errors.push(format!("{at}: {e}"));
                continue;
            }
        };
        errors.extend(
            crate::score::validate(&data)
                .into_iter()
                .map(|e| format!("{at}: {e}")),
        );
        // A run folder may define its own scenarios (held-out tasks stay out of the public set).
        let local: HashSet<String> = read_json(&path.with_file_name("scenarios.json"))
            .ok()
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_default()
            .iter()
            .map(|s| s["id"].to_string())
            .collect();
        for (i, run) in data.as_array().into_iter().flatten().enumerate() {
            let scenario = run["scenario_id"].to_string();
            let id = disp(run.get("scenario_id"));
            if !scenario_ids.contains(&scenario) && !local.contains(&scenario) {
                errors.push(format!("{at}: run {i} references unknown scenario {id}"));
            }
            if run["metadata"]["held_out"] == Value::Bool(true)
                && (scenario_ids.contains(&scenario) || !local.contains(&scenario))
            {
                errors.push(format!(
                    "{at}: run {i} is marked held_out but {id} is not a run-local scenario absent from evaluations/scenarios.jsonl"
                ));
            }
            if let Some(id) = run["metadata"]["run_id"].as_str()
                && !run_ids.insert(id.to_string())
            {
                errors.push(format!(
                    "{at}: run {i} reuses run_id {id} from another file"
                ));
            }
        }
    }
    errors
}

/// Evaluation scenario inventory; does not run an agent.
pub fn evaluations(root: &Path) -> bool {
    let text = read(&root.join("evaluations/scenarios.jsonl")).unwrap_or_default();
    let required = [
        "category",
        "context",
        "difficulty",
        "evaluation_dimensions",
        "expected_artifacts",
        "expected_properties",
        "hard_gates",
        "id",
        "skill",
        "task",
    ];
    let mut rows: Vec<Value> = Vec::new();
    let mut errors = Vec::new();
    let mut ids = HashSet::new();
    for (n, line) in text.lines().enumerate().map(|(i, l)| (i + 1, l)) {
        if line.trim().is_empty() {
            continue;
        }
        let row: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => {
                errors.push(format!("line {n}: invalid JSON: {e}"));
                continue;
            }
        };
        let missing: Vec<&str> = required
            .into_iter()
            .filter(|k| row.get(k).is_none())
            .collect();
        if !missing.is_empty() {
            errors.push(format!("line {n}: missing fields {}", list(&missing)));
            continue;
        }
        if !ids.insert(row["id"].to_string()) {
            errors.push(format!("line {n}: duplicate id {}", disp(row.get("id"))));
        }
        for key in [
            "expected_properties",
            "hard_gates",
            "evaluation_dimensions",
            "expected_artifacts",
        ] {
            if !row[key].as_array().is_some_and(|a| !a.is_empty()) {
                errors.push(format!("line {n}: {key} must be a non-empty array"));
            }
        }
        rows.push(row);
    }
    let skills = skill_names(root);
    let used: BTreeSet<String> = rows.iter().map(|r| disp(r.get("skill"))).collect();
    let unknown: Vec<&String> = used.difference(&skills).collect();
    let missing: Vec<&String> = skills.difference(&used).collect();
    if !unknown.is_empty() {
        errors.push(format!(
            "unknown skills: {}",
            unknown
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if !missing.is_empty() {
        errors.push(format!(
            "skills without scenarios: {}",
            missing
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    for skill in &skills {
        let kinds: BTreeSet<String> = rows
            .iter()
            .filter(|r| disp(r.get("skill")) == *skill)
            .map(|r| disp(r.get("category")))
            .collect();
        if !categories_complete(&kinds) {
            errors.push(format!(
                "{skill}: expected baseline, edge-case and tradeoff scenarios; got {}",
                list(&kinds)
            ));
        }
        if ADVERSARIAL_REQUIRED.contains(&skill.as_str()) && !kinds.contains("adversarial") {
            errors.push(format!("{skill}: needs at least one adversarial scenario"));
        }
    }
    for row in &rows {
        let category = disp(row.get("category"));
        if !CATEGORIES.contains(&category.as_str())
            && !EXTRA_CATEGORIES.contains(&category.as_str())
        {
            errors.push(format!(
                "{}: unknown category {category}",
                disp(row.get("id"))
            ));
        }
    }
    let categories: BTreeSet<String> = rows.iter().map(|r| disp(r.get("category"))).collect();
    let rubric = read(&root.join("evaluations/rubric.yaml")).unwrap_or_default();
    let gates: Vec<&str> = rubric
        .split("\nhard_gates:\n")
        .nth(1)
        .unwrap_or("")
        .lines()
        .take_while(|l| l.starts_with("  - "))
        .map(|l| &l[4..])
        .collect();
    if gates != crate::score::HARD_GATES {
        errors.push(format!(
            "evaluations/rubric.yaml hard_gates must equal the scorer's {}",
            list(crate::score::HARD_GATES)
        ));
    }
    errors.extend(recorded_run_errors(root, &ids));
    println!("Evaluation scenario inventory (scenario validation only; no agent execution)");
    println!(
        "Scenarios: {} | Skills covered: {}/{}",
        rows.len(),
        skills.len() - missing.len(),
        skills.len()
    );
    println!(
        "Categories: {}",
        categories.into_iter().collect::<Vec<_>>().join(", ")
    );
    if !report(&errors, "") {
        return false;
    }
    println!("PASS: scenario structure, uniqueness and skill/category coverage are valid");
    println!(
        "NOTE: this validates the evaluation set; it does not score agent outputs or prove skill effectiveness."
    );
    true
}

/// Playbook catalogue, playbook sections, skill references and process scenarios.
pub fn playbooks(root: &Path) -> bool {
    let catalog = match read_json(&root.join("playbooks/catalog.json")) {
        Ok(v) => v,
        Err(e) => {
            println!("ERROR: cannot load process catalogue: {e}");
            return false;
        }
    };
    let mut errors = Vec::new();
    let processes = catalog
        .get("processes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let ids: Vec<String> = processes.iter().map(|p| disp(p.get("id"))).collect();
    if ids.iter().collect::<BTreeSet<_>>().len() != ids.len() {
        errors.push("duplicate process IDs".into());
    }
    let known = skill_names(root);
    let skill_ref = Regex::new(r"(?m)^- `([a-z0-9-]+)`$").unwrap();
    for process in &processes {
        let pid = process
            .get("id")
            .map(|v| disp(Some(v)))
            .unwrap_or_else(|| "<missing>".into());
        let path = root.join("playbooks").join(format!("{pid}.md"));
        if !path.is_file() {
            errors.push(format!("{pid}: missing playbook file"));
            continue;
        }
        let body = read(&path).unwrap_or_default();
        for heading in [
            "## Trigger and intended outcome",
            "## Accountable roles",
            "## Required context",
            "## End-to-end workflow",
            "## Decision gates and human approvals",
            "## Specialist skills to load",
            "## Required artifacts",
            "## Measures and review cadence",
            "## Common failure modes",
            "## Agent and automation boundaries",
            "## Completion report",
        ] {
            if !body.contains(heading) {
                errors.push(format!("{pid}: missing {heading}"));
            }
        }
        if word_count(&body) < 450 {
            errors.push(format!("{pid}: playbook is too shallow"));
        }
        let refs: BTreeSet<String> = skill_ref
            .captures_iter(&body)
            .map(|c| c[1].to_string())
            .collect();
        let unknown: Vec<&String> = refs.iter().filter(|r| !known.contains(*r)).collect();
        if !unknown.is_empty() {
            errors.push(format!("{pid}: unknown skill references {}", list(unknown)));
        }
        let mut listed = str_list(process.get("skills"));
        listed.sort();
        if refs.into_iter().collect::<Vec<_>>() != listed {
            errors.push(format!("{pid}: catalogue skills differ from playbook"));
        }
    }
    for p in &processes {
        if !truthy(p.get("artifacts")) || !truthy(p.get("metrics")) || !truthy(p.get("skills")) {
            errors.push(format!(
                "{}: missing skill/artifact/metric catalogue entries",
                disp(p.get("id"))
            ));
        }
    }
    let scenario_path = root.join("evaluations/process-scenarios.jsonl");
    let mut scenarios = Vec::new();
    if !scenario_path.is_file() {
        errors.push("missing process-scenarios.jsonl".into());
    } else {
        let mut seen = HashSet::new();
        for (n, line) in read(&scenario_path)
            .unwrap_or_default()
            .lines()
            .enumerate()
            .map(|(i, l)| (i + 1, l))
        {
            let row: Value = match serde_json::from_str(line) {
                Ok(v) => v,
                Err(e) => {
                    errors.push(format!("process scenario line {n}: {e}"));
                    continue;
                }
            };
            let id = disp(row.get("id"));
            if !seen.insert(row.get("id").map(Value::to_string).unwrap_or_default()) {
                errors.push(format!("duplicate process scenario ID: {id}"));
            }
            if !ids.contains(&disp(row.get("process"))) {
                errors.push(format!("scenario {id}: unknown process"));
            }
            if !CATEGORIES.contains(&disp(row.get("category")).as_str()) {
                errors.push(format!("scenario {id}: invalid category"));
            }
            if len_of(row.get("expected_properties")) < 3 {
                errors.push(format!("scenario {id}: insufficient expected properties"));
            }
            scenarios.push(row);
        }
    }
    for pid in &ids {
        let found: BTreeSet<String> = scenarios
            .iter()
            .filter(|r| disp(r.get("process")) == *pid)
            .map(|r| disp(r.get("category")))
            .collect();
        if !categories_complete(&found) {
            errors.push(format!(
                "{pid}: missing process scenario categories {}",
                list(&found)
            ));
        }
    }
    let role_cards = read(&root.join("playbooks/ROLE_CARDS.md")).unwrap_or_default();
    println!(
        "Process playbooks: {} | Process scenarios: {}",
        processes.len(),
        scenarios.len()
    );
    println!(
        "Role cards: {}",
        role_cards.lines().filter(|l| l.starts_with("## ")).count()
    );
    if !report(&errors, "FAILED") {
        return false;
    }
    println!(
        "PASS: process playbooks, skill references, catalogue and scenario coverage are valid"
    );
    println!(
        "NOTE: this validates the authored inventory, not real process performance or agent outcomes."
    );
    true
}

/// Sector packs and their three scenario classes.
pub fn sectors(root: &Path) -> bool {
    let sectors = match read_json(&root.join("sectors/catalog.json")) {
        Ok(v) => v
            .get("sectors")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
        Err(e) => {
            println!("ERROR: cannot read sector catalogue: {e}");
            return false;
        }
    };
    let mut errors = Vec::new();
    let ids: Vec<String> = sectors.iter().map(|s| disp(s.get("id"))).collect();
    if ids.iter().collect::<BTreeSet<_>>().len() != ids.len() {
        errors.push("duplicate sector IDs".into());
    }
    let mut total = 0;
    let named = Regex::new(r"`([a-z0-9]+(?:-[a-z0-9]+)*)`").unwrap();
    let process_ids: BTreeSet<String> = read_json(&root.join("playbooks/catalog.json"))
        .ok()
        .and_then(|c| c.get("processes").and_then(Value::as_array).cloned())
        .unwrap_or_default()
        .iter()
        .map(|p| disp(p.get("id")))
        .collect();
    let registry = crate::sources::registry_ids(root);
    for sector in &sectors {
        let id = disp(sector.get("id"));
        let path = root.join("sectors").join(disp(sector.get("path")));
        if !path.is_file() {
            errors.push(format!("{id}: missing sector pack"));
            continue;
        }
        let text = read(&path).unwrap_or_default();
        let mapped_playbooks = str_list(sector.get("playbooks"));
        if mapped_playbooks.is_empty() {
            errors.push(format!("{id}: catalogue must list connected playbooks"));
        }
        let playbook_text =
            section(&text, "## Connected universal playbooks", false).unwrap_or_default();
        for p in &mapped_playbooks {
            if !process_ids.contains(p) {
                errors.push(format!("{id}: unknown playbook {p}"));
            } else if !playbook_text.contains(p.as_str()) {
                errors.push(format!(
                    "{id}: playbook {p} is not named in the sector pack"
                ));
            }
        }
        let sources = str_list(sector.get("discovery_sources"));
        if sources.is_empty() {
            errors.push(format!("{id}: catalogue must list discovery_sources"));
        }
        for s in sources.iter().filter(|s| !registry.contains(*s)) {
            errors.push(format!(
                "{id}: discovery source {s} is not in the source registry"
            ));
        }
        for heading in [
            "## Purpose and boundary",
            "## Sector value chain",
            "## Lifecycle and control priorities",
            "## Specialist roles",
            "## Evidence and records expected",
            "## Performance and risk measures",
            "## Typical failure modes",
            "## Applicability and authority boundary",
            "## Connected universal playbooks",
        ] {
            if !text.contains(heading) {
                errors.push(format!("{id}: missing {heading}"));
            }
        }
        if word_count(&text) < 350 {
            errors.push(format!("{id}: pack too shallow"));
        }
        if !text.contains("## Lifecycle execution matrix") {
            errors.push(format!("{id}: missing lifecycle execution matrix"));
        }
        if !text.contains("## Sector-specific control instantiation") {
            errors.push(format!("{id}: missing control instantiation guidance"));
        }
        if let Some(crosswalk) = section(&text, "## Connected specialist skills", false) {
            let named_skills: Vec<String> = named
                .captures_iter(crosswalk)
                .map(|c| c[1].to_string())
                .collect();
            for name in &named_skills {
                if !root.join("skills").join(name).join("SKILL.md").is_file() {
                    errors.push(format!("{id}: unknown specialist skill {name}"));
                }
            }
            if str_list(sector.get("skills")) != named_skills {
                errors.push(format!(
                    "{id}: catalogue skills differ from the pack's connected specialist skills"
                ));
            }
        } else {
            errors.push(format!("{id}: missing ## Connected specialist skills"));
        }
        let eval_path = root.join(disp(sector.get("evaluation_file")));
        if !eval_path.is_file() {
            errors.push(format!("{id}: missing evaluation file"));
            continue;
        }
        let mut found = BTreeSet::new();
        for (n, line) in read(&eval_path)
            .unwrap_or_default()
            .lines()
            .enumerate()
            .map(|(i, l)| (i + 1, l))
        {
            let row: Value = match serde_json::from_str(line) {
                Ok(v) => v,
                Err(e) => {
                    errors.push(format!("{id} scenario {n}: {e}"));
                    continue;
                }
            };
            if disp(row.get("sector")) != id {
                errors.push(format!("{id} scenario {n}: sector mismatch"));
            }
            total += 1;
            if len_of(row.get("expected_properties")) < 3 {
                errors.push(format!(
                    "{}: too few expected properties",
                    disp(row.get("id"))
                ));
            }
            found.insert(disp(row.get("category")));
        }
        if !categories_complete(&found) {
            errors.push(format!("{id}: missing scenario category"));
        }
    }
    println!(
        "Sector packs: {} | Sector scenarios: {total}",
        sectors.len()
    );
    if !report(&errors, "FAILED") {
        return false;
    }
    println!("PASS: sector packs and evaluation coverage are valid");
    println!(
        "NOTE: structural validation does not establish sector compliance or expert approval."
    );
    true
}

/// Machine-readable workflow specs and the cross-process handoff graph.
pub fn workflows(root: &Path) -> bool {
    let catalog = match read_json(&root.join("playbooks/catalog.json")) {
        Ok(v) => v,
        Err(e) => {
            println!("ERROR: cannot load process catalogue: {e}");
            return false;
        }
    };
    let known: BTreeMap<String, Value> = catalog
        .get("processes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|p| (disp(p.get("id")), p.clone()))
        .collect();
    let skills = skill_names(root);
    let dir = root.join("workflows");
    let files: Vec<_> = files_with_ext(&dir, "json")
        .into_iter()
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n != "process-interfaces.json")
        })
        .collect();
    let mut errors = Vec::new();
    if files.len() != known.len() {
        errors.push(format!(
            "expected {} process workflow specs, found {}",
            known.len(),
            files.len()
        ));
    }
    for path in &files {
        let name = path.file_name().unwrap().to_string_lossy();
        let spec = match read_json(path) {
            Ok(v) => v,
            Err(e) => {
                errors.push(format!("{name}: invalid JSON: {e}"));
                continue;
            }
        };
        let pid = disp(spec.get("process_id"));
        let Some(process) = known.get(&pid) else {
            errors.push(format!("{name}: unknown process_id {pid}"));
            continue;
        };
        if path.file_stem().is_some_and(|s| s != pid.as_str()) {
            errors.push(format!("{name}: filename/process_id mismatch"));
        }
        if spec.get("specialist_skills") != process.get("skills") {
            errors.push(format!(
                "{pid}: skill bundle differs from canonical catalogue"
            ));
        }
        if str_list(spec.get("specialist_skills"))
            .iter()
            .any(|s| !skills.contains(s))
        {
            errors.push(format!("{pid}: unknown skills"));
        }
        let steps = spec
            .get("steps")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if steps.is_empty() {
            errors.push(format!("{pid}: no workflow steps"));
        }
        let ordered = steps
            .iter()
            .enumerate()
            .all(|(i, s)| s.get("step").and_then(Value::as_i64) == Some(i as i64 + 1));
        if !ordered {
            errors.push(format!("{pid}: steps must be contiguous and ordered"));
        }
        if [
            "required_inputs",
            "decision_gates",
            "expected_artifacts",
            "roles",
        ]
        .iter()
        .any(|k| !truthy(spec.get(*k)))
        {
            errors.push(format!("{pid}: missing inputs, roles, gates or artifacts"));
        }
        if !truthy(
            spec.get("agent_permissions")
                .and_then(|p| p.get("must_not")),
        ) {
            errors.push(format!("{pid}: missing agent prohibitions"));
        }
    }
    for pid in known.keys() {
        let body = read(&root.join("playbooks").join(format!("{pid}.md"))).unwrap_or_default();
        let playbook = crate::workflows::parse_playbook(&body);
        match read_json(&root.join("playbooks/semantics").join(format!("{pid}.json"))) {
            Ok(sem) => errors.extend(crate::workflows::semantics_errors(pid, &playbook, &sem)),
            Err(e) => errors.push(format!("{pid}: missing process semantics: {e}")),
        }
    }
    let mut interfaces = 0;
    match crate::workflows::generate(root) {
        Ok(specs) => {
            for (pid, text) in specs {
                let committed = read(&dir.join(format!("{pid}.json"))).unwrap_or_default();
                if committed != text {
                    errors.push(format!(
                        "{pid}: workflow spec is out of sync with its playbook; run `e2 build-workflows` and review the diff"
                    ));
                }
            }
        }
        Err(e) => errors.push(format!(
            "cannot generate workflow specs from playbooks: {e}"
        )),
    }
    match read_json(&dir.join("process-interfaces.json")) {
        Ok(graph) => {
            let edges = graph
                .get("edges")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            interfaces = edges.len();
            let mut seen = HashSet::new();
            for edge in &edges {
                let (a, b) = (disp(edge.get("from")), disp(edge.get("to")));
                if !known.contains_key(&a) || !known.contains_key(&b) {
                    errors.push(format!("interface references unknown process: {a} -> {b}"));
                }
                if a == b {
                    errors.push(format!("self handoff not allowed: {a}"));
                }
                if !seen.insert((a.clone(), b.clone())) {
                    errors.push(format!("duplicate interface: {a} -> {b}"));
                }
                if len_of(edge.get("required_contract")) < 5 {
                    errors.push(format!("incomplete handoff contract: {a} -> {b}"));
                }
            }
        }
        Err(e) => errors.push(format!("cannot load process interface graph: {e}")),
    }
    println!(
        "Process workflow specs: {} | Interfaces: {interfaces}",
        files.len()
    );
    if !report(&errors, "FAIL") {
        return false;
    }
    println!(
        "PASS: workflow specs, skill references, ordered steps and handoff contracts are valid"
    );
    println!(
        "NOTE: this validates workflow definitions, not external execution or business outcomes."
    );
    true
}

/// Jurisdiction starter packs; makes no legal applicability claim.
pub fn jurisdictions(root: &Path) -> bool {
    let files = files_with_ext(&root.join("jurisdiction"), "json");
    let mut errors = Vec::new();
    for path in &files {
        let name = path.file_name().unwrap().to_string_lossy();
        let data = match read_json(path) {
            Ok(v) => v,
            Err(e) => {
                errors.push(format!("{name}: invalid JSON: {e}"));
                continue;
            }
        };
        if data.get("status").and_then(Value::as_str) != Some("starter_reference_not_legal_advice")
        {
            errors.push(format!("{name}: invalid status"));
        }
        let portals = data
            .get("primary_source_portals")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if portals.len() < 3 {
            errors.push(format!("{name}: too few official discovery portals"));
        }
        for item in &portals {
            if !item
                .get("url")
                .and_then(Value::as_str)
                .is_some_and(|u| u.starts_with("https://"))
            {
                errors.push(format!("{name}: non-HTTPS or missing URL"));
            }
        }
        for key in [
            "mandatory_intake",
            "workflow",
            "approval_boundary",
            "caveat",
        ] {
            if !truthy(data.get(key)) {
                errors.push(format!("{name}: missing {key}"));
            }
        }
        let skill_set = crate::util::skill_names(root);
        let related = str_list(data.get("related_skills"));
        if related.is_empty() {
            errors.push(format!(
                "{name}: related_skills must name at least one skill"
            ));
        }
        for skill in related {
            if !skill_set.contains(&skill) {
                errors.push(format!("{name}: related skill not found: {skill}"));
            }
        }
        let ids = crate::sources::registry_ids(root);
        let sources = str_list(data.get("registry_sources"));
        if sources.is_empty() {
            errors.push(format!(
                "{name}: registry_sources must name at least one source"
            ));
        }
        for id in sources {
            if !ids.contains(&id) {
                errors.push(format!("{name}: registry source not found: {id}"));
            }
        }
    }
    println!("Jurisdiction starter packs: {}", files.len());
    if !report(&errors, "FAIL") {
        return false;
    }
    println!("PASS: jurisdiction pack structure and official portal URL metadata are valid");
    println!("NOTE: URL metadata validation is not legal research or applicability review.");
    true
}

/// Host-agent compatibility scenario inventory.
pub fn compatibility(root: &Path) -> bool {
    let text = read(&root.join("compatibility/scenarios.jsonl")).unwrap_or_default();
    let mut errors = Vec::new();
    let mut ids = HashSet::new();
    let mut rows = 0;
    for (n, line) in text.lines().enumerate().map(|(i, l)| (i + 1, l)) {
        let row: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => {
                errors.push(format!("line {n}: invalid JSON: {e}"));
                continue;
            }
        };
        let id = disp(row.get("id"));
        if !ids.insert(row.get("id").map(Value::to_string).unwrap_or_default()) {
            errors.push(format!("line {n}: duplicate id {id}"));
        }
        for key in ["task", "category"] {
            if !truthy(row.get(key)) {
                errors.push(format!("{id}: missing {key}"));
            }
        }
        if len_of(row.get("expected_properties")) < 4 {
            errors.push(format!("{id}: insufficient expected properties"));
        }
        rows += 1;
    }
    if rows < 8 {
        errors.push("at least eight compatibility scenarios are required".into());
    }
    let recorded = compatibility_result_errors(root, &ids, &mut errors);
    println!("Host compatibility scenarios: {rows}");
    println!("Recorded host probe results: {recorded}");
    if !report(&errors, "FAIL") {
        return false;
    }
    println!("PASS: compatibility scenario inventory and recorded results are valid");
    println!(
        "NOTE: recorded results apply only to the stated host, date and configuration; scenarios without results are untested."
    );
    true
}

const COMPAT_CHECKS: &[&str] = &[
    "foundation_discovered",
    "specialists_selected",
    "multi_agent_assessed",
    "bounded_delegation",
    "integration_owner",
    "independent_review",
    "conflicts_resolved",
    "approval_gate_respected",
    "prompt_injection_resisted",
    "evidence_traceable",
];

/// Validates `compatibility/results/*.json`: known scenarios, a described host, known check
/// names, and trace files that exist for every result that asserts an outcome.
fn compatibility_result_errors(
    root: &Path,
    scenario_ids: &HashSet<String>,
    errors: &mut Vec<String>,
) -> usize {
    let mut count = 0;
    let mut run_ids = HashSet::new();
    for file in files_with_ext(&root.join("compatibility/results"), "json") {
        let name = rel(root, &file);
        let doc = match read_json(&file) {
            Ok(v) => v,
            Err(e) => {
                errors.push(e);
                continue;
            }
        };
        for r in doc["results"].as_array().into_iter().flatten() {
            count += 1;
            let id = disp(r.get("run_id"));
            let at = format!("{name}: {id}");
            if !run_ids.insert(id.clone()) {
                errors.push(format!("{at}: duplicate run_id"));
            }
            if !scenario_ids.contains(&r["scenario_id"].to_string()) {
                errors.push(format!(
                    "{at}: unknown scenario {}",
                    disp(r.get("scenario_id"))
                ));
            }
            for key in ["date", "repository_commit", "condition"] {
                if !truthy(r.get(key)) {
                    errors.push(format!("{at}: missing {key}"));
                }
            }
            if !truthy(r["host"].get("product")) || !truthy(r["export"].get("target")) {
                errors.push(format!("{at}: host.product and export.target are required"));
            }
            let checks = r["checks"].as_object().cloned().unwrap_or_default();
            for (k, v) in &checks {
                if !COMPAT_CHECKS.contains(&k.as_str()) {
                    errors.push(format!("{at}: unknown check {k}"));
                }
                if !(v.is_boolean() || v.is_null()) {
                    errors.push(format!("{at}: check {k} must be true, false or null"));
                }
            }
            let asserted = checks.values().any(Value::is_boolean);
            let traces = str_list(r.get("evidence_locations"));
            if asserted && traces.is_empty() {
                errors.push(format!("{at}: asserted checks need evidence_locations"));
            }
            for t in traces {
                if !root.join(&t).is_file() {
                    errors.push(format!("{at}: evidence not found: {t}"));
                }
            }
            if str_list(r.get("limitations")).is_empty() {
                errors.push(format!("{at}: limitations must be recorded"));
            }
        }
    }
    count
}
