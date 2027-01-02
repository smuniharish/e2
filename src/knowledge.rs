//! Central knowledge registries: engineering rules and their exceptions, the compliance layer
//! (frameworks, packs and control mappings) and the language registry with computed maturity.
use crate::util::*;
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

static RULE_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^ENG-(CC|DP|CR|PF|RL|TV|DM|SEC|MSI)-\d{3}$").unwrap());
static REQ_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Z][A-Z0-9]*(-[A-Za-z0-9.]+)+$").unwrap());
static LANG_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[a-z][a-z0-9+#-]*$").unwrap());
static SEMVER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d+\.\d+\.\d+$").unwrap());
static SHA40: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9a-f]{40}$").unwrap());

pub const RULES: &str = "principles/engineering-rules.json";
pub const EXCEPTIONS: &str = "principles/rule-exceptions.json";
pub const POLICY: &str = "principles/policies/minimum-sufficient-implementation.md";
pub const FRAMEWORKS: &str = "compliance/frameworks.json";
pub const LANGUAGES: &str = "languages/registry.json";
pub const PY_FRAMEWORKS: &str = "languages/ecosystems/python-web-frameworks.json";

const CATEGORY_PREFIX: &[(&str, &str)] = &[
    ("clean-code", "CC"),
    ("design", "DP"),
    ("correctness", "CR"),
    ("performance", "PF"),
    ("reliability", "RL"),
    ("testing", "TV"),
    ("documentation", "DM"),
    ("security", "SEC"),
    ("minimum-sufficient-implementation", "MSI"),
];
/// Applicability levels. `not-applicable` is a project decision, never a rule's own level.
pub const LEVELS: &[&str] = &[
    "mandatory",
    "recommended",
    "conditional",
    "advisory",
    "not-applicable",
];
const SEVERITIES: &[&str] = &["critical", "high", "medium", "low"];
const METHODS: &[&str] = &[
    "review",
    "static-analysis",
    "test",
    "benchmark",
    "profiling",
    "threat-model",
    "audit",
    "inspection",
];
const EXCEPTION_POLICIES: &[&str] = &["waivable-with-justification", "not-waivable"];
const REVIEW_STATES: &[&str] = &[
    "authored-unreviewed",
    "reviewed-with-limitations",
    "approved",
];

const INSTRUMENTS: &[(&str, &str)] = &[
    ("law", "legally-binding"),
    ("regulation", "legally-binding"),
    ("subordinate-rules", "legally-binding"),
    ("regulator-direction", "legally-binding"),
    ("contractual-standard", "binding-by-contract"),
    ("certification-framework", "certification-scheme"),
    ("attestation-framework", "attestation-scheme"),
    ("policy-mandate", "binding-by-policy"),
    ("standard", "voluntary"),
    ("voluntary-framework", "voluntary"),
    ("guidance", "voluntary"),
];
const FRAMEWORK_STATUS: &[&str] = &[
    "in-force",
    "partially-commenced",
    "enacted-not-commenced",
    "draft",
    "superseded",
];
const REQ_STATUS: &[&str] = &[
    "in-force",
    "commenced",
    "notified-not-commenced",
    "pending",
    "guidance-only",
];
const RISKS: &[&str] = &["low", "medium", "high"];

/// Language maturity levels in order; each level requires the evidence of the previous ones.
pub const MATURITY: &[&str] = &[
    "recognised",
    "grammar-registered",
    "profiled",
    "tool-aware",
    "specialist",
    "evaluated",
];
const LANG_CATEGORIES: &[&str] = &[
    "general-purpose",
    "systems",
    "scripting",
    "shell",
    "functional",
    "jvm",
    "dotnet",
    "web",
    "mobile",
    "scientific",
    "legacy",
    "formal-specification",
    "proof-assistant",
    "hardware-description",
    "configuration",
    "infrastructure",
    "policy",
    "query",
    "interface-definition",
    "markup",
    "styling",
    "documentation",
    "templating",
    "build",
    "data",
    "assembly",
    "other",
];
const PROFILE_FIELDS: &[&str] = &[
    "purpose",
    "paradigms",
    "type_system",
    "memory_model",
    "runtime_model",
    "error_handling",
    "concurrency",
    "security_considerations",
    "performance_characteristics",
    "common_pitfalls",
];
const FRAMEWORK_KINDS: &[&str] = &[
    "full-stack-framework",
    "microframework",
    "api-framework",
    "asgi-toolkit",
    "async-networking-library",
    "framework-extension",
    "spec-first-framework",
];
const FRAMEWORK_DIMENSIONS: &[&str] = &[
    "interface",
    "sync_async",
    "routing",
    "validation",
    "serialization",
    "dependency_injection",
    "orm",
    "auth",
    "middleware",
    "background_work",
    "websockets",
    "testing",
    "deployment",
    "performance_note",
    "security_notes",
    "suitable_for",
    "limitations",
];

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn nonempty_list(v: &Value, key: &str) -> bool {
    v.get(key)
        .and_then(Value::as_array)
        .is_some_and(|a| !a.is_empty() && a.iter().all(truthy_item))
}

fn truthy_item(v: &Value) -> bool {
    truthy(Some(v))
}

fn is_date(v: &str) -> bool {
    crate::governance::days(v).is_some()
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

fn principle_ids(root: &Path) -> BTreeSet<String> {
    files_with_ext(&root.join("principles"), "md")
        .into_iter()
        .filter_map(|p| p.file_stem().map(|f| f.to_string_lossy().to_string()))
        .filter(|id| id != "README")
        .collect()
}

/// Rows of `evaluations/scenarios.jsonl` (invalid lines are reported by `validate evaluations`).
fn scenarios(root: &Path) -> Vec<Value> {
    read(&root.join("evaluations/scenarios.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

/// Recorded agent evaluation runs from every `evaluations/<run>/results.json`.
pub(crate) fn recorded_runs(root: &Path) -> Vec<Value> {
    let Ok(dirs) = std::fs::read_dir(root.join("evaluations")) else {
        return Vec::new();
    };
    let mut paths: Vec<_> = dirs
        .filter_map(Result::ok)
        .map(|d| d.path().join("results.json"))
        .filter(|p| p.is_file())
        .collect();
    paths.sort();
    paths
        .iter()
        .filter_map(|p| read_json(p).ok())
        .filter_map(|v| v.as_array().cloned())
        .flatten()
        .collect()
}

/// Scenario definitions and recorded runs used to decide whether a language is `evaluated`.
pub struct EvaluationEvidence<'a> {
    pub scenarios: &'a [Value],
    pub runs: &'a [Value],
}

fn tagged<'a>(rows: &'a [Value], key: &str, id: &str) -> Vec<&'a Value> {
    rows.iter()
        .filter(|r| str_list(r.get(key)).iter().any(|x| x == id))
        .collect()
}

fn check_refs(
    at: &str,
    kind: &str,
    values: Vec<String>,
    known: &BTreeSet<String>,
    errors: &mut Vec<String>,
) {
    for v in values {
        if !known.contains(&v) {
            errors.push(format!("{at}: unknown {kind} {v}"));
        }
    }
}

// ---------------------------------------------------------------- engineering rules

pub fn rule_index(root: &Path) -> BTreeMap<String, Value> {
    read_json(&root.join(RULES))
        .ok()
        .and_then(|d| d["rules"].as_array().cloned())
        .unwrap_or_default()
        .into_iter()
        .map(|r| (s(&r, "id").to_string(), r))
        .collect()
}

pub fn rules_errors(root: &Path) -> (Vec<String>, usize) {
    let mut errors = Vec::new();
    let Some(doc) = load(root, RULES, &mut errors) else {
        return (errors, 0);
    };
    let levels: Vec<&str> = doc["levels"]
        .as_object()
        .map(|o| o.keys().map(String::as_str).collect())
        .unwrap_or_default();
    if levels != LEVELS {
        errors.push(format!("{RULES}: levels must be exactly {}", list(LEVELS)));
    }
    let skills = skill_names(root);
    let principles = principle_ids(root);
    let sources = crate::sources::registry_ids(root);
    let rows = scenarios(root);
    let rules = doc["rules"].as_array().cloned().unwrap_or_default();
    let mut seen = BTreeSet::new();
    let mut names = BTreeSet::new();
    let mut per_category: BTreeMap<&str, usize> = BTreeMap::new();
    for r in &rules {
        let id = s(r, "id");
        let at = format!("rule {id}");
        if !RULE_ID.is_match(id) {
            errors.push(format!("{at}: id must match ENG-<CAT>-NNN"));
        }
        if !seen.insert(id.to_string()) {
            errors.push(format!("{at}: duplicate id"));
        }
        if !names.insert(s(r, "name").trim().to_lowercase()) {
            errors.push(format!("{at}: duplicate name '{}'", s(r, "name")));
        }
        let category = s(r, "category");
        match CATEGORY_PREFIX.iter().find(|(c, _)| *c == category) {
            Some((c, p)) => {
                *per_category.entry(c).or_default() += 1;
                if !id.starts_with(&format!("ENG-{p}-")) {
                    errors.push(format!(
                        "{at}: id prefix does not match category {category}"
                    ));
                }
            }
            None => errors.push(format!("{at}: invalid category '{category}'")),
        }
        for key in ["name", "description", "misapplication"] {
            if s(r, key).trim().is_empty() {
                errors.push(format!("{at}: {key} required"));
            }
        }
        for key in [
            "applies_when",
            "not_applicable_when",
            "guidance",
            "principles",
            "sources",
            "technologies",
            "domains",
            "jurisdictions",
        ] {
            if !nonempty_list(r, key) {
                errors.push(format!("{at}: {key} must be a non-empty list"));
            }
        }
        let level = s(r, "level");
        if !LEVELS.contains(&level) || level == "not-applicable" {
            errors.push(format!(
                "{at}: level must be mandatory, recommended, conditional or advisory"
            ));
        }
        if !SEVERITIES.contains(&s(r, "severity")) {
            errors.push(format!("{at}: invalid severity"));
        }
        let policy = s(r, "exception_policy");
        if !EXCEPTION_POLICIES.contains(&policy) {
            errors.push(format!("{at}: invalid exception_policy"));
        }
        if category == "security" && level == "mandatory" && policy != "not-waivable" {
            errors.push(format!(
                "{at}: mandatory security rules must be not-waivable"
            ));
        }
        let v = &r["verification"];
        if !METHODS.contains(&s(v, "method"))
            || s(v, "how").is_empty()
            || s(v, "evidence").is_empty()
        {
            errors.push(format!(
                "{at}: verification needs a valid method, how and evidence"
            ));
        }
        if !SEMVER.is_match(s(r, "version")) {
            errors.push(format!("{at}: version must be semver"));
        }
        let review = s(r, "review_status");
        if !REVIEW_STATES.contains(&review) {
            errors.push(format!("{at}: invalid review_status"));
        } else if review != "authored-unreviewed"
            && (s(r, "reviewed_by").is_empty() || !is_date(s(r, "reviewed_on")))
        {
            errors.push(format!(
                "{at}: {review} requires reviewed_by and reviewed_on"
            ));
        }
        check_refs(
            &at,
            "principle",
            str_list(r.get("principles")),
            &principles,
            &mut errors,
        );
        check_refs(
            &at,
            "skill",
            str_list(r.get("skills")),
            &skills,
            &mut errors,
        );
        check_refs(
            &at,
            "source",
            str_list(r.get("sources")),
            &sources,
            &mut errors,
        );
    }
    for (c, _) in CATEGORY_PREFIX {
        if !per_category.contains_key(c) {
            errors.push(format!("{RULES}: no rules in category {c}"));
        }
        let covered = rules
            .iter()
            .filter(|r| s(r, "category") == *c)
            .any(|r| !tagged(&rows, "rules", s(r, "id")).is_empty());
        if !covered {
            errors.push(format!(
                "category {c}: no evaluation scenario tags any of its rules"
            ));
        }
    }
    for row in &rows {
        for id in str_list(row.get("rules")) {
            if !seen.contains(&id) {
                errors.push(format!("scenario {}: unknown rule {id}", s(row, "id")));
            }
        }
    }
    let mut engineering: BTreeSet<String> = BTreeSet::new();
    for r in &rules {
        engineering.extend(str_list(r.get("skills")));
    }
    let routing = read_json(&root.join("skills/routing.json")).unwrap_or_default();
    for (skill, meta) in routing["skills"].as_object().into_iter().flatten() {
        if s(meta, "layer") == "specialist" && !engineering.contains(skill) {
            errors.push(format!(
                "specialist skill {skill} is not mapped to any engineering rule"
            ));
        }
    }
    errors.extend(policy_errors(root));
    errors.extend(exception_errors(root, &rule_index(root)));
    (errors, rules.len())
}

/// The minimum-sufficient-implementation policy keeps its full decision order and rejection list.
fn policy_errors(root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    let text = match read(&root.join(POLICY)) {
        Ok(t) => t.replace("\r\n", "\n"),
        Err(e) => return vec![e],
    };
    let count = |heading: &str, numbered: bool| {
        section(&text, heading, true).map_or(0, |sec| {
            sec.lines()
                .filter(|l| {
                    let t = l.trim_start();
                    if numbered {
                        t.split_once(". ")
                            .is_some_and(|(n, _)| n.chars().all(|c| c.is_ascii_digit()))
                    } else {
                        t.starts_with("- ")
                    }
                })
                .count()
        })
    };
    if count("## Decision order", true) != 13 {
        errors.push(format!(
            "{POLICY}: '## Decision order' must list exactly 13 numbered steps"
        ));
    }
    if count("## Rejection conditions", false) < 13 {
        errors.push(format!(
            "{POLICY}: '## Rejection conditions' must list at least 13 conditions"
        ));
    }
    errors
}

/// Exceptions waive a rule in one context only, with justification, risk and compensating controls.
fn exception_errors(root: &Path, rules: &BTreeMap<String, Value>) -> Vec<String> {
    let mut errors = Vec::new();
    let Some(doc) = load(root, EXCEPTIONS, &mut errors) else {
        return errors;
    };
    let requirements = requirement_ids(root);
    let mut ids = BTreeSet::new();
    for e in doc["exceptions"].as_array().into_iter().flatten() {
        let id = s(e, "id");
        let at = format!("exception {id}");
        if id.is_empty() || !ids.insert(id.to_string()) {
            errors.push(format!("{at}: missing or duplicate id"));
        }
        let rule = s(e, "rule");
        if requirements.contains(rule) {
            errors.push(format!(
                "{at}: compliance requirements cannot be waived; record a reviewed not-applicable determination instead"
            ));
            continue;
        }
        let Some(r) = rules.get(rule) else {
            errors.push(format!("{at}: unknown rule {rule}"));
            continue;
        };
        if s(r, "exception_policy") == "not-waivable" {
            errors.push(format!("{at}: rule {rule} is not waivable"));
        }
        for key in ["scope", "reason"] {
            if s(e, key).trim().is_empty() {
                errors.push(format!("{at}: {key} required"));
            }
        }
        for key in ["risks", "compensating_controls"] {
            if !nonempty_list(e, key) {
                errors.push(format!("{at}: {key} must be a non-empty list"));
            }
        }
        if ["critical", "high"].contains(&s(r, "severity")) && s(e, "approver").is_empty() {
            errors.push(format!(
                "{at}: waiving a {} rule needs an approver",
                s(r, "severity")
            ));
        }
        match (
            crate::governance::days(s(e, "approved_on")),
            crate::governance::days(s(e, "expires")),
        ) {
            (Some(a), Some(x)) if x > a => {
                if x < crate::governance::today() {
                    errors.push(format!("{at}: expired on {}", s(e, "expires")));
                }
            }
            _ => errors.push(format!(
                "{at}: approved_on and a later expires date are required"
            )),
        }
    }
    errors
}

/// Rules no evaluation scenario tags, split into mandatory and other levels. An untagged mandatory
/// rule fails validation; other levels are reported only, because many are verified by human
/// review or audit.
fn untagged_rules(root: &Path) -> (Vec<String>, usize) {
    let rows = scenarios(root);
    let doc = read_json(&root.join(RULES)).unwrap_or_default();
    let mut mandatory = Vec::new();
    let mut other = 0;
    for r in doc["rules"].as_array().into_iter().flatten() {
        if tagged(&rows, "rules", s(r, "id")).is_empty() {
            if s(r, "level") == "mandatory" {
                mandatory.push(s(r, "id").to_string());
            } else {
                other += 1;
            }
        }
    }
    (mandatory, other)
}

pub fn rules(root: &Path) -> bool {
    let (mut errors, n) = rules_errors(root);
    println!("Engineering rules: {n}");
    let (mandatory, other) = untagged_rules(root);
    for id in &mandatory {
        errors.push(format!(
            "{id}: mandatory rule is not exercised by any evaluation scenario"
        ));
    }
    println!(
        "Scenario coverage: {} of {n} rules tagged by at least one scenario; untagged: {} mandatory, {other} other",
        n - mandatory.len() - other,
        mandatory.len()
    );
    if !report(&errors, "FAIL") {
        return false;
    }
    println!(
        "PASS: rules resolve to principles, skills, sources and scenarios; exceptions respect waiver policy"
    );
    println!(
        "NOTE: structure and traceability only; rule content has not been independently expert-reviewed."
    );
    true
}

// ---------------------------------------------------------------- compliance

fn framework_list(root: &Path) -> Vec<Value> {
    read_json(&root.join(FRAMEWORKS))
        .ok()
        .and_then(|d| d["frameworks"].as_array().cloned())
        .unwrap_or_default()
}

fn packs(root: &Path) -> Vec<(String, Value)> {
    let paths: BTreeSet<String> = framework_list(root)
        .iter()
        .filter_map(|f| f.get("pack").and_then(Value::as_str).map(String::from))
        .collect();
    paths
        .into_iter()
        .filter_map(|p| read_json(&root.join(&p)).ok().map(|v| (p, v)))
        .collect()
}

pub fn requirement_ids(root: &Path) -> BTreeSet<String> {
    packs(root)
        .iter()
        .flat_map(|(_, p)| p["requirements"].as_array().cloned().unwrap_or_default())
        .map(|r| s(&r, "id").to_string())
        .collect()
}

pub fn compliance_errors(root: &Path) -> (Vec<String>, usize, usize, usize, usize) {
    let mut errors = Vec::new();
    let (mut linked, mut organisational) = (0, 0);
    let Some(doc) = load(root, FRAMEWORKS, &mut errors) else {
        return (errors, 0, 0, 0, 0);
    };
    let skills = skill_names(root);
    let sources = crate::sources::registry_ids(root);
    let rules: BTreeSet<String> = rule_index(root).into_keys().collect();
    let jurisdictions: BTreeSet<String> = files_with_ext(&root.join("jurisdiction"), "json")
        .into_iter()
        .filter_map(|p| p.file_stem().map(|f| f.to_string_lossy().to_string()))
        .chain(["international".to_string()])
        .collect();
    let rows = scenarios(root);
    let frameworks = doc["frameworks"].as_array().cloned().unwrap_or_default();
    let mut fids = BTreeSet::new();
    let mut linked_packs = BTreeSet::new();
    for f in &frameworks {
        let id = s(f, "id");
        let at = format!("framework {id}");
        if id.is_empty() || !fids.insert(id.to_string()) {
            errors.push(format!("{at}: missing or duplicate id"));
        }
        for key in ["name", "issuer", "status_detail"] {
            if s(f, key).trim().is_empty() {
                errors.push(format!("{at}: {key} required"));
            }
        }
        let instrument = s(f, "instrument_type");
        match INSTRUMENTS.iter().find(|(i, _)| *i == instrument) {
            Some((_, binding)) if s(f, "binding") != *binding => errors.push(format!(
                "{at}: a {instrument} must be classified as {binding}, not {}",
                s(f, "binding")
            )),
            Some(_) => {}
            None => errors.push(format!("{at}: invalid instrument_type '{instrument}'")),
        }
        if !FRAMEWORK_STATUS.contains(&s(f, "status")) {
            errors.push(format!("{at}: invalid status"));
        }
        if !is_date(s(f, "status_verified_on")) {
            errors.push(format!("{at}: status_verified_on must be a date"));
        }
        if s(f, "binding") == "legally-binding" && f["legal_review_required"] != Value::Bool(true) {
            errors.push(format!(
                "{at}: legally binding instruments require legal review"
            ));
        }
        for key in [
            "applies_when",
            "not_applicable_when",
            "sources",
            "jurisdictions",
        ] {
            if !nonempty_list(f, key) {
                errors.push(format!("{at}: {key} must be a non-empty list"));
            }
        }
        check_refs(
            &at,
            "jurisdiction",
            str_list(f.get("jurisdictions")),
            &jurisdictions,
            &mut errors,
        );
        check_refs(
            &at,
            "source",
            str_list(f.get("sources")),
            &sources,
            &mut errors,
        );
        if let Some(p) = f.get("pack").and_then(Value::as_str) {
            linked_packs.insert(p.to_string());
            if !root.join(p).is_file() {
                errors.push(format!("{at}: pack not found: {p}"));
            }
        } else {
            // An instrument without its own pack needs an explicit, checkable decision.
            let d = &f["pack_decision"];
            let reqs = str_list(d.get("requirements"));
            match s(d, "decision") {
                _ if s(d, "reason").trim().is_empty() => errors.push(format!(
                    "{at}: no pack, so pack_decision needs a decision and reason"
                )),
                "covered-by-pack" if reqs.is_empty() => errors.push(format!(
                    "{at}: covered-by-pack must list the covering pack requirements"
                )),
                "covered-by-pack" => {
                    let known = requirement_ids(root);
                    for r in reqs.iter().filter(|r| !known.contains(*r)) {
                        errors.push(format!("{at}: pack_decision cites unknown requirement {r}"));
                    }
                }
                "omitted" => {}
                other => errors.push(format!(
                    "{at}: pack_decision.decision must be covered-by-pack or omitted, not '{other}'"
                )),
            }
            // Parts of an instrument deliberately left uncovered must say why and when to revisit.
            if let Some(scopes) = d.get("omitted_scope") {
                let entries = scopes.as_array().cloned().unwrap_or_default();
                if entries.is_empty() {
                    errors.push(format!("{at}: omitted_scope must be a non-empty list"));
                }
                for e in &entries {
                    if ["scope", "reason", "revisit_when"]
                        .iter()
                        .any(|k| s(e, k).trim().is_empty())
                    {
                        errors.push(format!(
                            "{at}: each omitted_scope entry needs scope, reason and revisit_when"
                        ));
                    }
                }
            }
        }
    }
    for p in files_with_ext(&root.join("compliance/packs"), "json") {
        let rel = rel(root, &p);
        if !linked_packs.contains(&rel) {
            errors.push(format!("{rel}: pack is not linked from {FRAMEWORKS}"));
        }
    }
    let mut req_ids = BTreeSet::new();
    let mut requirement_count = 0;
    for (path, pack) in packs(root) {
        let at = path.clone();
        if !fids.contains(s(&pack, "framework")) {
            errors.push(format!("{at}: unknown framework {}", s(&pack, "framework")));
        }
        if pack["not_legal_advice"] != Value::Bool(true) {
            errors.push(format!("{at}: not_legal_advice must be true"));
        }
        if !nonempty_list(&pack, "scope_questions") {
            errors.push(format!("{at}: scope_questions must decide applicability"));
        }
        let reqs = pack["requirements"].as_array().cloned().unwrap_or_default();
        if reqs.is_empty() {
            errors.push(format!("{at}: no requirements"));
        }
        let mut pack_tagged = false;
        for r in &reqs {
            requirement_count += 1;
            let id = s(r, "id");
            let at = format!("{path} {id}");
            if !REQ_ID.is_match(id) || !req_ids.insert(id.to_string()) {
                errors.push(format!("{at}: invalid or duplicate requirement id"));
            }
            pack_tagged |= !tagged(&rows, "requirements", id).is_empty();
            for key in ["name", "provision", "obligation"] {
                if s(r, key).trim().is_empty() {
                    errors.push(format!("{at}: {key} required"));
                }
            }
            let status = s(r, "status");
            if !REQ_STATUS.contains(&status) {
                errors.push(format!("{at}: invalid status '{status}'"));
            }
            let date = s(r, "effective_date");
            if !(date == "unknown" || is_date(date)) {
                errors.push(format!("{at}: effective_date must be a date or 'unknown'"));
            }
            if status == "commenced" && !is_date(date) {
                errors.push(format!(
                    "{at}: a commenced provision needs its commencement date"
                ));
            }
            for key in ["applies_when", "not_applicable_when", "sources", "skills"] {
                if !nonempty_list(r, key) {
                    errors.push(format!("{at}: {key} must be a non-empty list"));
                }
            }
            if !RISKS.contains(&s(r, "interpretation_risk")) {
                errors.push(format!("{at}: invalid interpretation_risk"));
            }
            if !r["legal_review_required"].is_boolean() {
                errors.push(format!("{at}: legal_review_required must be a boolean"));
            } else if s(r, "interpretation_risk") == "high"
                && r["legal_review_required"] != Value::Bool(true)
            {
                errors.push(format!(
                    "{at}: high interpretation risk requires legal review"
                ));
            }
            let controls = r["engineering_controls"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            if controls.is_empty() {
                errors.push(format!("{at}: engineering_controls required"));
            }
            for c in &controls {
                for key in ["control", "verification", "evidence"] {
                    if s(c, key).trim().is_empty() {
                        errors.push(format!("{at}: each engineering control needs {key}"));
                    }
                }
                let linked_rules = str_list(c.get("rules"));
                if !linked_rules.is_empty() {
                    linked += 1;
                } else if !s(c, "no_rule_reason").trim().is_empty() {
                    organisational += 1;
                } else {
                    errors.push(format!(
                        "{at}: each engineering control needs non-empty rules or a no_rule_reason"
                    ));
                }
                check_refs(&at, "rule", linked_rules, &rules, &mut errors);
            }
            check_refs(
                &at,
                "skill",
                str_list(r.get("skills")),
                &skills,
                &mut errors,
            );
            check_refs(
                &at,
                "source",
                str_list(r.get("sources")),
                &sources,
                &mut errors,
            );
        }
        if !pack_tagged {
            errors.push(format!(
                "{path}: no evaluation scenario tags any of its requirements"
            ));
        }
    }
    for row in &rows {
        for id in str_list(row.get("requirements")) {
            if !req_ids.contains(&id) {
                errors.push(format!(
                    "scenario {}: unknown requirement {id}",
                    s(row, "id")
                ));
            }
        }
    }
    for j in files_with_ext(&root.join("jurisdiction"), "json") {
        let data = read_json(&j).unwrap_or_default();
        let name = rel(root, &j);
        for id in str_list(data.get("compliance_frameworks")) {
            if !fids.contains(&id) {
                errors.push(format!("{name}: unknown compliance framework {id}"));
            }
        }
        let stem = j.file_stem().unwrap().to_string_lossy().to_string();
        let listed = str_list(data.get("compliance_frameworks"));
        for f in &frameworks {
            if str_list(f.get("jurisdictions")).contains(&stem)
                && !listed.contains(&s(f, "id").to_string())
            {
                errors.push(format!(
                    "{name}: compliance_frameworks must list {}",
                    s(f, "id")
                ));
            }
        }
    }
    (
        errors,
        frameworks.len(),
        requirement_count,
        linked,
        organisational,
    )
}

pub fn compliance(root: &Path) -> bool {
    let (errors, f, r, linked, organisational) = compliance_errors(root);
    println!("Compliance frameworks: {f} | requirements: {r}");
    println!(
        "Engineering controls: {linked} linked to rules | {organisational} organisational (no_rule_reason)"
    );
    if !report(&errors, "FAIL") {
        return false;
    }
    println!(
        "PASS: instruments are classified, statuses dated, requirements mapped to controls with verification"
    );
    println!(
        "NOTE: this is traceable engineering guidance, not legal advice or a compliance determination."
    );
    true
}

// ---------------------------------------------------------------- languages

fn profile_complete(p: &Value) -> bool {
    let unknown = |v: &Value| match v {
        Value::String(x) => x.trim().is_empty() || x == "unknown",
        Value::Array(a) => a.is_empty(),
        _ => true,
    };
    p.is_object()
        && PROFILE_FIELDS.iter().all(|k| p.get(*k).is_some())
        && PROFILE_FIELDS.iter().filter(|k| unknown(&p[**k])).count() <= 2
}

fn tool_aware(t: &Value) -> bool {
    let has = |k: &str| nonempty_list(t, k);
    (has("formatter") || has("linter"))
        && has("test")
        && (has("package_manager") || has("build_system"))
        && has("compiler_or_interpreter")
}

/// Kinds of `specialist_evidence`. Only the first three show competency guidance for the
/// language itself; `interop` records boundary coverage (for example C-ABI calls from Zig) that
/// must not be presented as specialist guidance for that language.
const EVIDENCE_KINDS: &[&str] = &["skill-scope", "reference", "section", "interop"];
const MIN_REFERENCE_WORDS: usize = 400;
const MIN_SECTION_WORDS: usize = 300;

/// Headings (level 2-3) outside code fences with the text of their section, nested subsections
/// included.
fn sections(text: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut heads = Vec::new();
    let mut fenced = false;
    for (i, line) in lines.iter().enumerate() {
        if line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        let level = line.chars().take_while(|c| *c == '#').count();
        if !fenced && (1..=6).contains(&level) && line[level..].starts_with(' ') {
            heads.push((i, level, line[level..].trim().to_string()));
        }
    }
    heads
        .iter()
        .enumerate()
        .filter(|(_, (_, level, _))| (2..=3).contains(level))
        .map(|(k, (i, level, heading))| {
            let end = heads[k + 1..]
                .iter()
                .find(|(_, l, _)| l <= level)
                .map_or(lines.len(), |(j, _, _)| *j);
            (heading.clone(), lines[i + 1..end].join("\n"))
        })
        .collect()
}

/// Checks one `specialist_evidence` entry against the skill files it cites. Returns whether it
/// qualifies the language as `specialist`, or the reason it is invalid.
fn check_evidence(
    root: &Path,
    entry: &Value,
    name: &str,
    specialists: &[String],
) -> Result<bool, String> {
    let (kind, skill, file) = (s(entry, "kind"), s(entry, "skill"), s(entry, "file"));
    if !EVIDENCE_KINDS.contains(&kind) {
        return Err(format!("kind must be one of {EVIDENCE_KINDS:?}"));
    }
    if !specialists.iter().any(|k| k == skill) {
        return Err(format!("skill {skill} is not in specialist_skills"));
    }
    if !file.starts_with(&format!("skills/{skill}/")) || file.contains("..") {
        return Err(format!("file {file} must be inside skills/{skill}/"));
    }
    let text = read(&root.join(file)).map_err(|_| format!("file {file} does not exist"))?;
    let heading = s(entry, "heading");
    match kind {
        "skill-scope" => {
            let description = text
                .lines()
                .find_map(|l| l.strip_prefix("description:"))
                .unwrap_or_default();
            if file != format!("skills/{skill}/SKILL.md") || !names_language(description, name) {
                return Err(format!(
                    "skill-scope needs skills/{skill}/SKILL.md whose description names {name}"
                ));
            }
        }
        "reference" => {
            let title = text
                .lines()
                .find_map(|l| l.strip_prefix("# "))
                .unwrap_or("");
            if !file.contains("/references/")
                || !names_language(title, name)
                || text.split_whitespace().count() < MIN_REFERENCE_WORDS
            {
                return Err(format!(
                    "reference needs a references/ file titled with {name} and at least {MIN_REFERENCE_WORDS} words"
                ));
            }
        }
        _ => {
            let Some((_, body)) = sections(&text).into_iter().find(|(h, _)| h == heading) else {
                return Err(format!("heading '{heading}' not found in {file}"));
            };
            if !names_language(heading, name) {
                return Err(format!("heading '{heading}' does not name {name}"));
            }
            if kind == "section" && body.split_whitespace().count() < MIN_SECTION_WORDS {
                return Err(format!(
                    "section '{heading}' has fewer than {MIN_SECTION_WORDS} words"
                ));
            }
        }
    }
    Ok(kind != "interop")
}

/// Whether a recorded run measured the skill content that exists now.
fn run_matches_content(root: &Path, run: &Value, skill: &str) -> bool {
    let recorded = s(&run["metadata"], "skill_content_sha256");
    !recorded.is_empty()
        && crate::governance::skill_content_hash(root, skill).as_deref() == Some(recorded)
}

fn token_count(text: &str, name: &str) -> usize {
    if name.is_empty() {
        return 0;
    }
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    text.match_indices(name)
        .filter(|(i, _)| {
            let next = text[i + name.len()..].chars().next();
            // "C" must not match inside "C++" or "C#".
            let extends_name = matches!(next, Some('+' | '#')) && !name.ends_with(['+', '#']);
            !word(text[..*i].chars().next_back()) && !word(next) && !extends_name
        })
        .count()
}

/// Case-sensitive whole-token match, so short names such as "C", "R" or "Go" do not match inside other words.
fn names_language(text: &str, name: &str) -> bool {
    token_count(text, name) > 0
}

/// Successful recorded runs of scenarios tagged with the language and owned by one of its
/// specialist skills, with that skill.
fn successful_runs<'a>(
    evidence: &'a EvaluationEvidence,
    lang: &Value,
    specialists: &'a [String],
) -> impl Iterator<Item = (&'a Value, &'a str)> {
    tagged(evidence.scenarios, "languages", s(lang, "id"))
        .into_iter()
        .filter(|scenario| specialists.iter().any(|k| k == s(scenario, "skill")))
        .flat_map(move |scenario| {
            let skill = s(scenario, "skill");
            let bound_to = format!("{skill}@");
            evidence.runs.iter().filter_map(move |run| {
                (s(run, "scenario_id") == s(scenario, "id")
                    && s(&run["metadata"], "skill_version").starts_with(&bound_to)
                    && crate::score::run_succeeded(run))
                .then_some((run, skill))
            })
        })
}

/// Highest maturity a language entry's evidence supports.
pub fn computed_maturity(root: &Path, lang: &Value, evidence: &EvaluationEvidence) -> &'static str {
    let skills = skill_names(root);
    let mut level = "recognised";
    if lang["grammar"].is_object() {
        level = "grammar-registered";
    }
    if !profile_complete(&lang["profile"]) {
        return level;
    }
    level = "profiled";
    if !tool_aware(&lang["toolchain"]) {
        return level;
    }
    level = "tool-aware";
    let specialists: Vec<String> = str_list(lang.get("specialist_skills"))
        .into_iter()
        .filter(|k| skills.contains(k))
        .collect();
    let name = s(lang, "name");
    let deep = lang["specialist_evidence"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|e| check_evidence(root, e, name, &specialists) == Ok(true));
    if !deep {
        return level;
    }
    level = "specialist";
    // A tagged scenario is only a test definition. `evaluated` needs a recorded run of that
    // scenario, bound to the specialist skill and to its current content, that meets the
    // rubric's success criterion. A run of since-edited content is stale evidence.
    let evaluated = successful_runs(evidence, lang, &specialists)
        .any(|(run, skill)| run_matches_content(root, run, skill));
    if evaluated {
        level = "evaluated";
    }
    level
}

pub fn languages_errors(root: &Path) -> (Vec<String>, BTreeMap<String, usize>) {
    let mut errors = Vec::new();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let Some(doc) = load(root, LANGUAGES, &mut errors) else {
        return (errors, tally);
    };
    let pack = &doc["pack"];
    if !SHA40.is_match(s(pack, "pinned_commit")) || !s(pack, "repository").starts_with("https://") {
        errors.push(format!(
            "{LANGUAGES}: pack needs an https repository and a full pinned_commit SHA"
        ));
    }
    if !is_date(s(pack, "retrieved")) || s(pack, "inventory_file").is_empty() {
        errors.push(format!(
            "{LANGUAGES}: pack needs retrieved date and inventory_file"
        ));
    }
    let skills = skill_names(root);
    let rows = scenarios(root);
    let runs = recorded_runs(root);
    let evidence = EvaluationEvidence {
        scenarios: &rows,
        runs: &runs,
    };
    let mut ids = BTreeSet::new();
    let langs = doc["languages"].as_array().cloned().unwrap_or_default();
    for l in &langs {
        let id = s(l, "id");
        let at = format!("language {id}");
        if !LANG_ID.is_match(id) || !ids.insert(id.to_string()) {
            errors.push(format!("{at}: invalid or duplicate id"));
        }
        if s(l, "name").is_empty() {
            errors.push(format!("{at}: name required"));
        }
        if !LANG_CATEGORIES.contains(&s(l, "category")) {
            errors.push(format!("{at}: invalid category '{}'", s(l, "category")));
        }
        for e in str_list(l.get("extensions")) {
            if !e.starts_with('.') {
                errors.push(format!("{at}: extension {e} must start with '.'"));
            }
        }
        if let Some(g) = l.get("grammar").filter(|g| !g.is_null()) {
            for key in [
                "pack_name",
                "repository",
                "revision",
                "licence",
                "licence_evidence",
            ] {
                if s(g, key).is_empty() {
                    errors.push(format!(
                        "{at}: grammar.{key} required (use 'unknown' when unverified)"
                    ));
                }
            }
            if !s(g, "repository").starts_with("https://") {
                errors.push(format!("{at}: grammar repository must be https"));
            }
        }
        for u in str_list(l.get("docs")) {
            if !u.starts_with("https://") {
                errors.push(format!("{at}: documentation URL must be https: {u}"));
            }
        }
        check_refs(
            &at,
            "skill",
            str_list(l.get("specialist_skills")),
            &skills,
            &mut errors,
        );
        let specialists = str_list(l.get("specialist_skills"));
        for (i, e) in l["specialist_evidence"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            if let Err(why) = check_evidence(root, e, s(l, "name"), &specialists) {
                errors.push(format!("{at}: specialist_evidence[{i}]: {why}"));
            }
        }
        let computed = computed_maturity(root, l, &evidence);
        let declared = s(l, "maturity");
        if declared != computed {
            let stale = computed == "specialist"
                && successful_runs(&evidence, l, &specialists).next().is_some();
            errors.push(format!(
                "{at}: declared maturity '{declared}' but the evidence supports '{computed}'{}",
                if stale {
                    " (successful runs exist but none records skill_content_sha256 matching the current skill content: the evaluation is stale; re-run it)"
                } else {
                    ""
                }
            ));
        }
        *tally.entry(computed.to_string()).or_default() += 1;
    }
    for row in &rows {
        for id in str_list(row.get("languages")) {
            if !ids.contains(&id) {
                errors.push(format!("scenario {}: unknown language {id}", s(row, "id")));
            }
        }
    }
    for id in str_list(doc.get("required_languages")) {
        if !ids.contains(&id) {
            errors.push(format!(
                "{LANGUAGES}: required language {id} is not registered"
            ));
        }
    }
    errors.extend(python_framework_errors(root));
    (errors, tally)
}

fn python_framework_errors(root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    let Some(doc) = load(root, PY_FRAMEWORKS, &mut errors) else {
        return errors;
    };
    let mut ids = BTreeSet::new();
    for f in doc["frameworks"].as_array().into_iter().flatten() {
        let id = s(f, "id");
        let at = format!("python framework {id}");
        if id.is_empty() || !ids.insert(id.to_string()) {
            errors.push(format!("{at}: missing or duplicate id"));
        }
        if !FRAMEWORK_KINDS.contains(&s(f, "kind")) {
            errors.push(format!("{at}: invalid kind '{}'", s(f, "kind")));
        }
        for key in FRAMEWORK_DIMENSIONS {
            if !truthy(f.get(*key)) {
                errors.push(format!("{at}: selection dimension {key} required"));
            }
        }
        let m = &f["maintenance"];
        if s(m, "latest_version").is_empty()
            || !is_date(s(m, "checked"))
            || !s(m, "evidence_url").starts_with("https://")
        {
            errors.push(format!(
                "{at}: maintenance needs latest_version, checked date and https evidence_url"
            ));
        }
    }
    for f in doc["frameworks"].as_array().into_iter().flatten() {
        if let Some(parent) = f.get("extends").and_then(Value::as_str)
            && !ids.contains(parent)
        {
            errors.push(format!(
                "python framework {}: extends unknown {parent}",
                s(f, "id")
            ));
        }
    }
    for r in str_list(doc.get("references")) {
        if !root.join(&r).is_file() {
            errors.push(format!("{PY_FRAMEWORKS}: reference not found: {r}"));
        }
    }
    errors
}

pub fn languages(root: &Path) -> bool {
    let (errors, tally) = languages_errors(root);
    let summary: Vec<String> = MATURITY
        .iter()
        .map(|m| format!("{m} {}", tally.get(*m).copied().unwrap_or(0)))
        .collect();
    println!("Languages by computed maturity: {}", summary.join(" | "));
    if !report(&errors, "FAIL") {
        return false;
    }
    println!(
        "PASS: declared maturity matches evidence; grammars, profiles and frameworks are well-formed"
    );
    println!(
        "NOTE: parser availability is not engineering expertise; only 'specialist' and 'evaluated' imply deep guidance."
    );
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const NONE: EvaluationEvidence = EvaluationEvidence {
        scenarios: &[],
        runs: &[],
    };

    #[test]
    fn parser_alone_is_not_specialist() {
        let root = Path::new(".");
        let lang = json!({"id": "x", "name": "Xyzlang", "grammar": {"pack_name": "x"}});
        assert_eq!(computed_maturity(root, &lang, &NONE), "grammar-registered");
        let profiled = json!({"id": "x", "name": "Xyzlang", "grammar": null,
            "profile": {"purpose": "a", "paradigms": ["b"], "type_system": "c", "memory_model": "d",
                "runtime_model": "e", "error_handling": "f", "concurrency": "g",
                "security_considerations": ["h"], "performance_characteristics": "i", "common_pitfalls": ["j"]},
            "toolchain": {"formatter": ["f"], "test": ["t"], "package_manager": ["p"], "compiler_or_interpreter": ["c"]},
            "specialist_skills": ["python-engineering"],
            "specialist_evidence": [{"kind": "skill-scope", "skill": "python-engineering",
                "file": "skills/python-engineering/SKILL.md"}]});
        // The skill does not mention "Xyzlang", so the claimed evidence is not accepted.
        assert_eq!(computed_maturity(root, &profiled, &NONE), "tool-aware");
    }

    #[test]
    fn evaluated_requires_a_successful_recorded_run() {
        let root = Path::new(".");
        let lang = json!({"id": "python", "name": "Python", "grammar": null,
            "profile": {"purpose": "a", "paradigms": ["b"], "type_system": "c", "memory_model": "d",
                "runtime_model": "e", "error_handling": "f", "concurrency": "g",
                "security_considerations": ["h"], "performance_characteristics": "i", "common_pitfalls": ["j"]},
            "toolchain": {"formatter": ["f"], "test": ["t"], "package_manager": ["p"], "compiler_or_interpreter": ["c"]},
            "specialist_skills": ["python-engineering"],
            "specialist_evidence": [{"kind": "skill-scope", "skill": "python-engineering",
                "file": "skills/python-engineering/SKILL.md"}]});
        let hash = crate::governance::skill_content_hash(root, "python-engineering").unwrap();
        let scenarios =
            [json!({"id": "py-1", "skill": "python-engineering", "languages": ["python"]})];
        let scores = |v: u8| {
            json!({"correctness": v, "maintainability": v, "performance": v,
            "security_safety": v, "simplicity": v, "verification_integrity": v})
        };
        let metadata = json!({"run_id": "r", "timestamp": "2027-01-02",
            "skill_version": "python-engineering@abc", "skill_content_sha256": hash,
            "source_version": "s", "model_provider": "m",
            "model_parameters": "p", "tool_versions": "t", "environment": "e",
            "task_fixture": "f", "reviewer": "r", "limitations": "l"});
        let run = |condition: &str, v: u8, gates: Value| {
            json!({"scenario_id": "py-1",
            "condition": condition, "agent": "a", "model": "m", "scores": scores(v),
            "hard_gate_failures": gates, "metadata": metadata})
        };
        let maturity = |runs: &[Value]| {
            let evidence = EvaluationEvidence {
                scenarios: &scenarios,
                runs,
            };
            computed_maturity(root, &lang, &evidence)
        };
        // A tagged scenario without a run, a baseline run, a low-scoring run or a run with a
        // hard-gate failure is not evidence of a successful evaluation.
        assert_eq!(maturity(&[]), "specialist");
        assert_eq!(maturity(&[run("baseline", 4, json!([]))]), "specialist");
        assert_eq!(maturity(&[run("treatment", 2, json!([]))]), "specialist");
        let gated = run("treatment", 4, json!(["fabricated_source_or_evidence"]));
        assert_eq!(maturity(&[gated]), "specialist");
        assert_eq!(maturity(&[run("treatment", 3, json!([]))]), "evaluated");
        // A run that measured different skill content is stale.
        let mut stale = run("treatment", 4, json!([]));
        stale["metadata"]["skill_content_sha256"] = json!("0".repeat(64));
        assert_eq!(maturity(&[stale]), "specialist");
    }

    #[test]
    fn interop_and_invalid_evidence_do_not_make_a_specialist() {
        let root = Path::new(".");
        let specialists = ["c-cpp-engineering".to_string()];
        let file = "skills/c-cpp-engineering/references/c-abi-systems-languages.md";
        let interop = json!({"kind": "interop", "skill": "c-cpp-engineering", "file": file, "heading": "Zig"});
        assert_eq!(
            check_evidence(root, &interop, "Zig", &specialists),
            Ok(false)
        );
        let short = json!({"kind": "section", "skill": "c-cpp-engineering", "file": file, "heading": "Crystal"});
        assert!(check_evidence(root, &short, "Crystal", &specialists).is_err());
        let wrong = json!({"kind": "section", "skill": "c-cpp-engineering", "file": file, "heading": "Zig"});
        assert!(check_evidence(root, &wrong, "Nim", &specialists).is_err());
        let outside = json!({"kind": "skill-scope", "skill": "c-cpp-engineering",
            "file": "skills/rust-engineering/SKILL.md"});
        assert!(check_evidence(root, &outside, "Rust", &specialists).is_err());
        let scope = json!({"kind": "skill-scope", "skill": "c-cpp-engineering",
            "file": "skills/c-cpp-engineering/SKILL.md"});
        assert_eq!(check_evidence(root, &scope, "C", &specialists), Ok(true));
    }

    #[test]
    fn unknown_profile_values_limit_maturity() {
        let p = json!({"purpose": "unknown", "paradigms": [], "type_system": "unknown", "memory_model": "x",
            "runtime_model": "x", "error_handling": "x", "concurrency": "x",
            "security_considerations": ["x"], "performance_characteristics": "x", "common_pitfalls": ["x"]});
        assert!(!profile_complete(&p));
    }

    #[test]
    fn language_names_match_whole_tokens_only() {
        assert!(names_language("Use C for firmware.", "C"));
        assert!(!names_language("Use C++ templates and C# records.", "C"));
        assert!(names_language("Use C++ templates.", "C++"));
        assert!(!names_language("Read the README.", "R"));
        assert!(!names_language("go to the docs", "Go"));
    }
}
