//! Principle documents: structure, decision content, links, evidence and governance index.
//!
//! Headings alone never pass: each section is checked for the content that makes it usable
//! (labelled definitions, a decision procedure, concrete examples, failure modes with recovery,
//! acceptance conditions, resolving links and registered evidence).
use crate::util::{read, read_json, report, section, skill_names, str_list, word_count};
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

pub const SECTIONS: &[&str] = &[
    "A. Principle definition",
    "B. Rationale and foundations",
    "C. Scope and applicability",
    "D. Preconditions and required context",
    "E. Decision framework",
    "F. Implementation and execution guidance",
    "G. Real-world examples",
    "H. Trade-offs and limitations",
    "I. Failure modes",
    "J. Verification and acceptance",
    "K. Metrics and indicators",
    "L. Relationships with other principles",
    "M. Related E2 knowledge",
    "N. Evidence and references",
];

const EXAMPLES: &[&str] = &[
    "Correct application",
    "Incorrect application",
    "Borderline situation",
    "High-risk situation",
    "Conflicting principles",
    "Harmful mechanical application",
];

const FAILURE_FIELDS: &[&str] = &[
    "Description",
    "Root cause",
    "Warning signs",
    "Consequences",
    "Prevention",
    "Detection",
    "Recovery",
];

const CLASSES: &[&str] = &[
    "legal-regulatory",
    "normative-standard",
    "official-technical-documentation",
    "professional-guidance",
    "empirical-research",
    "vendor-recommendation",
    "community-practice",
    "e2-recommendation",
];

/// Overlapping principles: each member must say how it differs from the others.
pub const OVERLAP_GROUPS: &[&[&str]] = &[
    &[
        "evidence-over-intuition",
        "evidence-before-claims",
        "no-unearned-claims",
    ],
    &["customer-outcomes-over-activity", "outcomes-over-output"],
    &[
        "correctness-before-optimization",
        "measure-before-optimizing",
    ],
    &["least-privilege", "security-at-trust-boundaries"],
    &[
        "context-before-change",
        "process-understanding-before-automation",
    ],
    &["explicit-contracts", "accountability-at-handoffs"],
];

static LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\]\(([^)\s]+)\)").unwrap());
static SOURCE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^- \*\*([a-z-]+)\*\* \(source: ([a-z0-9.-]+)\)").unwrap());
static CLAIM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bCLM-\d{3}\b").unwrap());
static PRN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bPRN-[a-z0-9-]+-\d{2}\b").unwrap());

fn ids(root: &Path) -> Vec<String> {
    crate::util::files_with_ext(&root.join("principles"), "md")
        .into_iter()
        .map(|p| p.file_stem().unwrap().to_string_lossy().to_string())
        .filter(|id| id != "README")
        .collect()
}

fn labelled(sec: &str, labels: &[&str], at: &str, errors: &mut Vec<String>) {
    for l in labels {
        let needle = format!("**{l}:**");
        match sec.find(&needle) {
            None => errors.push(format!("{at}: missing {needle}")),
            Some(i) => {
                let rest = &sec[i + needle.len()..];
                let body = rest.split("\n\n").next().unwrap_or("");
                let body = if body.trim().is_empty() {
                    rest.trim_start().split("\n\n").next().unwrap_or("")
                } else {
                    body
                };
                if word_count(body) < 5 {
                    errors.push(format!("{at}: {needle} has no substantive content"));
                }
            }
        }
    }
}

fn bullets(sec: &str) -> usize {
    sec.lines()
        .filter(|l| l.trim_start().starts_with("- "))
        .count()
}

fn numbered(sec: &str) -> usize {
    sec.lines()
        .filter(|l| {
            let t = l.trim_start();
            let digits = t.chars().take_while(char::is_ascii_digit).count();
            digits > 0 && t[digits..].starts_with(". ")
        })
        .count()
}

/// Sentences of 12 or more words, normalised, for cross-document duplication checks.
fn long_sentences(text: &str) -> BTreeSet<String> {
    text.split(['.', '!', '?', '\n'])
        .map(|s| {
            s.split_whitespace()
                .map(|w| {
                    w.trim_matches(|c: char| !c.is_alphanumeric())
                        .to_lowercase()
                })
                .filter(|w| !w.is_empty())
                .collect::<Vec<_>>()
        })
        .filter(|w| w.len() >= 12)
        .map(|w| w.join(" "))
        .collect()
}

pub fn document_errors(root: &Path, id: &str, text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let at = format!("principles/{id}.md");
    if !text.starts_with("# ") {
        errors.push(format!("{at}: first line must be the H1 title"));
    }
    let headings: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix("## ")).collect();
    if headings != SECTIONS {
        errors.push(format!(
            "{at}: H2 headings must be exactly A-N in order; found {headings:?}"
        ));
        return errors;
    }
    let sec = |i: usize| section(text, &format!("## {}", SECTIONS[i]), true).unwrap_or("");
    let a = |i: usize| format!("{at} {}", &SECTIONS[i][..1]);

    labelled(
        sec(0),
        &[
            "Definition",
            "Requires",
            "Prohibits or discourages",
            "Boundaries",
            "Does not mean",
        ],
        &a(0),
        &mut errors,
    );
    if word_count(sec(1)) < 150 {
        errors.push(format!("{}: rationale needs at least 150 words", a(1)));
    }
    labelled(
        sec(2),
        &[
            "Applies",
            "Does not apply",
            "High-risk contexts",
            "Requires qualified human judgment",
        ],
        &a(2),
        &mut errors,
    );
    if bullets(sec(3)) < 4 {
        errors.push(format!("{}: list at least 4 preconditions", a(3)));
    }
    let e = sec(4);
    if numbered(e) < 6 {
        errors.push(format!(
            "{}: decision procedure needs at least 6 numbered steps",
            a(4)
        ));
    }
    if !e.contains("\n|") && !e.contains("```") {
        errors.push(format!("{}: add a decision table or decision tree", a(4)));
    }
    labelled(e, &["Escalate when", "Record"], &a(4), &mut errors);
    if bullets(sec(5)) < 4 {
        errors.push(format!("{}: at least 4 implementation bullets", a(5)));
    }
    let g = sec(6);
    for (n, l) in EXAMPLES.iter().enumerate() {
        let needle = format!("**{l}:**");
        let Some(i) = g.find(&needle) else {
            errors.push(format!("{}: missing {needle}", a(6)));
            continue;
        };
        let rest = &g[i + needle.len()..];
        let end = EXAMPLES[n + 1..]
            .iter()
            .filter_map(|x| rest.find(&format!("**{x}:**")))
            .min()
            .unwrap_or(rest.len());
        if word_count(&rest[..end]) < 40 {
            errors.push(format!(
                "{}: {l} example needs a concrete scenario (>= 40 words)",
                a(6)
            ));
        }
    }
    labelled(
        sec(7),
        &[
            "Benefits",
            "Costs",
            "Overapplication",
            "Justified exceptions",
            "Exception approval and record",
        ],
        &a(7),
        &mut errors,
    );
    let modes: Vec<&str> = sec(8).split("### Failure mode:").skip(1).collect();
    if modes.len() < 3 {
        errors.push(format!("{}: at least 3 failure modes", a(8)));
    }
    for m in &modes {
        let name = m.lines().next().unwrap_or("").trim();
        let mut pos = 0;
        for f in FAILURE_FIELDS {
            match m[pos..].find(&format!("- **{f}:**")) {
                Some(i) => pos += i + 1,
                None => {
                    errors.push(format!(
                        "{}: failure mode '{name}' lacks '- **{f}:**' in order",
                        a(8)
                    ));
                    break;
                }
            }
        }
    }
    let j = sec(9);
    labelled(j, &["Evidence required"], &a(9), &mut errors);
    for l in ["Accept when", "Reject when"] {
        if !j.contains(&format!("**{l}:**")) {
            errors.push(format!("{}: missing **{l}:**", a(9)));
        }
    }
    if !j.contains('?') {
        errors.push(format!("{}: include verification questions", a(9)));
    }
    labelled(sec(10), &["Limitations"], &a(10), &mut errors);

    let l = sec(11);
    let related: BTreeSet<String> = LINK
        .captures_iter(l)
        .filter_map(|c| c[1].strip_suffix(".md").map(str::to_string))
        .filter(|t| !t.contains('/'))
        .collect();
    if related.len() < 2 {
        errors.push(format!("{}: link at least 2 other principles", a(11)));
    }
    labelled(l, &["Precedence"], &a(11), &mut errors);
    if let Some(group) = OVERLAP_GROUPS.iter().find(|g| g.contains(&id)) {
        match l.find("**Distinction:**") {
            None => errors.push(format!("{}: overlap group needs **Distinction:**", a(11))),
            Some(i) => {
                let body = &l[i..];
                for other in group.iter().filter(|o| **o != id) {
                    if !body.contains(&format!("({other}.md)")) {
                        errors.push(format!(
                            "{}: Distinction must link the overlapping principle {other}",
                            a(11)
                        ));
                    }
                }
            }
        }
    }

    let m = sec(12);
    let dir = root.join("principles");
    let mut skills = 0;
    let mut workflows = 0;
    for t in LINK.captures_iter(text).map(|c| c[1].to_string()) {
        if t.starts_with("http") || t.starts_with('#') {
            continue;
        }
        let path = t.split('#').next().unwrap_or("");
        if !dir.join(path).is_file() {
            errors.push(format!("{at}: link does not resolve: {t}"));
        }
    }
    for t in LINK.captures_iter(m).map(|c| c[1].to_string()) {
        if t.starts_with("../skills/") && t.ends_with("/SKILL.md") {
            skills += 1;
        }
        if t.starts_with("../workflows/") {
            workflows += 1;
        }
    }
    if skills < 3 {
        errors.push(format!("{}: link at least 3 skills", a(12)));
    }
    if workflows < 1 {
        errors.push(format!("{}: link at least 1 workflow", a(12)));
    }
    let claims = existing_claims(root);
    for c in CLAIM.find_iter(m) {
        if !claims.contains(c.as_str()) {
            errors.push(format!("{}: unknown claim {}", a(12), c.as_str()));
        }
    }
    for p in PRN.find_iter(m) {
        if !p.as_str().starts_with(&format!("PRN-{id}-")) {
            errors.push(format!(
                "{}: scenario {} belongs to another principle",
                a(12),
                p.as_str()
            ));
        }
    }

    let n = sec(13);
    let registry = crate::sources::registry_ids(root);
    let mut cited = 0;
    let mut own = false;
    for line in n.lines() {
        if line.starts_with("- **e2-recommendation**") && word_count(line) >= 10 {
            own = true;
        }
        if let Some(c) = SOURCE.captures(line) {
            if !CLASSES.contains(&&c[1]) {
                errors.push(format!("{}: unknown evidence class {}", a(13), &c[1]));
            }
            if registry.contains(&c[2]) {
                cited += 1;
            } else {
                errors.push(format!("{}: source {} is not registered", a(13), &c[2]));
            }
        }
    }
    if cited < 3 {
        errors.push(format!("{}: at least 3 registered sources", a(13)));
    }
    if !own {
        errors.push(format!(
            "{}: state which guidance is E2's own reasoning (- **e2-recommendation** - ...)",
            a(13)
        ));
    }
    errors
}

fn existing_claims(root: &Path) -> BTreeSet<String> {
    read(&root.join("evidence/claims.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .map(|v| v["id"].as_str().unwrap_or("").to_string())
        .collect()
}

fn index_errors(root: &Path, ids: &[String], errors: &mut Vec<String>) {
    let Ok(index) = read_json(&root.join("principles/index.json")) else {
        errors.push("principles/index.json: missing or invalid".into());
        return;
    };
    let skills = skill_names(root);
    let workflows: BTreeSet<String> = crate::util::files_with_ext(&root.join("workflows"), "json")
        .into_iter()
        .map(|p| p.file_stem().unwrap().to_string_lossy().to_string())
        .collect();
    let registry = crate::sources::registry_ids(root);
    let scenarios = scenario_ids(root, errors);
    let entries = index["principles"].as_array().cloned().unwrap_or_default();
    let listed: BTreeSet<String> = entries
        .iter()
        .map(|e| e["id"].as_str().unwrap_or("").to_string())
        .collect();
    for id in ids {
        if !listed.contains(id) {
            errors.push(format!(
                "principles/index.json: {id} has no governance entry"
            ));
        }
    }
    let mut pairs = BTreeMap::new();
    for e in &entries {
        let id = e["id"].as_str().unwrap_or("");
        let at = format!("principles/index.json {id}");
        if !ids.iter().any(|i| i == id) {
            errors.push(format!("{at}: no principle document"));
            continue;
        }
        for key in ["title", "owner_role", "version", "last_reviewed"] {
            if e[key].as_str().unwrap_or("").is_empty() {
                errors.push(format!("{at}: {key} required"));
            }
        }
        if crate::governance::days(e["last_reviewed"].as_str().unwrap_or("")).is_none() {
            errors.push(format!(
                "{at}: last_reviewed must be a valid YYYY-MM-DD date"
            ));
        }
        if e["history"].as_array().is_none_or(Vec::is_empty) {
            errors.push(format!("{at}: history must record at least one version"));
        }
        let text = read(&root.join(format!("principles/{id}.md"))).unwrap_or_default();
        for k in str_list(e.get("skills")) {
            if !skills.contains(&k) {
                errors.push(format!("{at}: unknown skill {k}"));
            } else if !text.contains(&format!("../skills/{k}/")) {
                errors.push(format!(
                    "{at}: skill {k} is mapped but not linked in section M"
                ));
            }
        }
        for w in str_list(e.get("workflows")) {
            if !workflows.contains(&w) {
                errors.push(format!("{at}: unknown workflow {w}"));
            }
        }
        for s in str_list(e.get("sources")) {
            if !registry.contains(&s) {
                errors.push(format!("{at}: unregistered source {s}"));
            }
        }
        let own: Vec<String> = str_list(e.get("scenarios"));
        if own.len() < 3 {
            errors.push(format!("{at}: at least 3 principle scenarios"));
        }
        for s in &own {
            if !scenarios.contains_key(s) {
                errors.push(format!(
                    "{at}: scenario {s} not in evaluations/principle-scenarios.jsonl"
                ));
            }
        }
        for c in e["conflicts"].as_array().into_iter().flatten() {
            let other = c["principle"].as_str().unwrap_or("");
            if !ids.iter().any(|i| i == other) {
                errors.push(format!("{at}: conflict with unknown principle {other}"));
            }
            for k in ["tension", "precedence", "rationale"] {
                if c[k].as_str().unwrap_or("").len() < 15 {
                    errors.push(format!(
                        "{at}: conflict with {other} needs a substantive {k}"
                    ));
                }
            }
            let key = if id < other {
                (id.to_string(), other.to_string())
            } else {
                (other.to_string(), id.to_string())
            };
            pairs
                .entry(key)
                .or_insert_with(Vec::new)
                .push(c["precedence"].as_str().unwrap_or("").to_string());
        }
    }
    for id in ids {
        let covered = scenarios.values().filter(|p| *p == id).count();
        if covered < 3 {
            errors.push(format!("evaluations/principle-scenarios.jsonl: {id} needs application, conflict and misapplication scenarios"));
        }
    }
}

fn scenario_ids(root: &Path, errors: &mut Vec<String>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let path = "evaluations/principle-scenarios.jsonl";
    let mut cats: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (n, line) in read(&root.join(path))
        .unwrap_or_default()
        .lines()
        .enumerate()
    {
        if line.trim().is_empty() {
            continue;
        }
        let at = format!("{path}:{}", n + 1);
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            errors.push(format!("{at}: invalid JSON"));
            continue;
        };
        let id = v["id"].as_str().unwrap_or("").to_string();
        let p = v["principle"].as_str().unwrap_or("").to_string();
        if !id.starts_with(&format!("PRN-{p}-")) {
            errors.push(format!("{at}: id must be PRN-<principle>-NN"));
        }
        let cat = v["category"].as_str().unwrap_or("");
        if !["application", "conflict", "misapplication"].contains(&cat) {
            errors.push(format!(
                "{at}: category must be application, conflict or misapplication"
            ));
        }
        if cat == "conflict" && str_list(v.get("related_principles")).is_empty() {
            errors.push(format!(
                "{at}: conflict scenario must name the competing principle"
            ));
        }
        if v["context"].as_str().unwrap_or("").len() < 40
            || v["task"].as_str().unwrap_or("").len() < 30
        {
            errors.push(format!("{at}: context and task must be specific"));
        }
        if str_list(v.get("expected_properties")).len() < 3
            || str_list(v.get("hard_gates")).is_empty()
        {
            errors.push(format!(
                "{at}: at least 3 expected_properties and 1 hard_gate"
            ));
        }
        cats.entry(p.clone()).or_default().insert(cat.to_string());
        if out.insert(id.clone(), p).is_some() {
            errors.push(format!("{at}: duplicate id {id}"));
        }
    }
    for (p, c) in cats {
        if c.len() < 3 {
            errors.push(format!(
                "{path}: {p} lacks one of application, conflict, misapplication"
            ));
        }
    }
    out
}

pub fn errors(root: &Path) -> (Vec<String>, usize) {
    let mut errors = Vec::new();
    let ids = ids(root);
    let mut seen: BTreeMap<String, String> = BTreeMap::new();
    for id in &ids {
        let text = read(&root.join(format!("principles/{id}.md"))).unwrap_or_default();
        errors.extend(document_errors(root, id, &text));
        for s in long_sentences(&text) {
            if let Some(other) = seen.get(&s) {
                if other != id {
                    errors.push(format!(
                        "principles/{id}.md: sentence duplicated from {other}.md: \"{s}\""
                    ));
                }
            } else {
                seen.insert(s, id.clone());
            }
        }
    }
    index_errors(root, &ids, &mut errors);
    (errors, ids.len())
}

pub fn run(root: &Path) -> bool {
    let (errors, n) = errors(root);
    println!("Principles: {n}");
    if !report(&errors, "FAIL") {
        return false;
    }
    println!(
        "PASS: principles have decision content, resolving links, registered evidence and governance entries"
    );
    println!(
        "NOTE: content was checked structurally and for substance; it has not been independently reviewed by domain experts."
    );
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_sentence_normalisation() {
        let a = long_sentences("One two three four five six seven eight nine ten eleven twelve.");
        let b = long_sentences("one, two three four five six seven eight nine ten eleven TWELVE");
        assert_eq!(a, b);
        assert!(long_sentences("Too short to matter here.").is_empty());
    }

    #[test]
    fn headings_only_document_fails_on_content() {
        let mut text = String::from("# T\n\n");
        for s in SECTIONS {
            text.push_str(&format!("## {s}\n\nText.\n\n"));
        }
        let errs = document_errors(Path::new("."), "x", &text);
        assert!(errs.iter().any(|e| e.contains("**Definition:**")));
        assert!(errs.iter().any(|e| e.contains("failure modes")));
        assert!(errs.iter().any(|e| e.contains("6 numbered steps")));
    }
}
