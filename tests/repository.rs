//! Repository integrity checks and end-to-end tests of the `e2` command line.

use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const CATEGORIES: [&str; 3] = ["baseline", "edge-case", "tradeoff"];

fn root() -> &'static Path {
    Path::new(ROOT)
}

fn read(relative: &str) -> String {
    fs::read_to_string(root().join(relative))
        .unwrap_or_else(|e| panic!("{relative}: {e}"))
        .replace("\r\n", "\n")
}

fn read_json(relative: &str) -> Value {
    serde_json::from_str(&read(relative)).unwrap_or_else(|e| panic!("{relative}: {e}"))
}

fn jsonl(relative: &str) -> Vec<Value> {
    read(relative)
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn skill_names() -> BTreeSet<String> {
    fs::read_dir(root().join("skills"))
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().join("SKILL.md").is_file())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect()
}

fn e2(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_e2"))
        .args(args)
        .current_dir(root())
        .output()
        .expect("run e2")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "{}{}",
        stdout(output),
        stderr(output)
    );
}

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "e2-test-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }

    fn arg(&self) -> &str {
        self.0.to_str().unwrap()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn source_map_lines() -> Vec<(String, String)> {
    let pattern = Regex::new(r"(?m)^  ([a-z0-9-]+): \[(.*)\]$").unwrap();
    // Core-practice sources only; the `supporting:` section lists audit-integrated extras.
    let text = read("evidence/skill-source-map.yaml");
    let core = text.split("\nsupporting:\n").next().unwrap().to_string();
    pattern
        .captures_iter(&core)
        .map(|c| (c[1].to_string(), c[2].to_string()))
        .collect()
}

#[test]
fn every_skill_has_valid_frontmatter_and_required_sections() {
    let names = skill_names();
    assert!(names.len() >= 30);
    let name_line = Regex::new(r"(?m)^name:\s*(.+)$").unwrap();
    let kebab = Regex::new(r"^[a-z0-9]+(?:-[a-z0-9]+)*$").unwrap();
    for skill in &names {
        let text = read(&format!("skills/{skill}/SKILL.md"));
        assert!(text.starts_with("---\n"), "{skill}");
        let frontmatter = text.split("---").nth(1).unwrap();
        let name = name_line.captures(frontmatter).expect(skill)[1]
            .trim()
            .to_string();
        assert_eq!(&name, skill);
        assert!(kebab.is_match(&name), "{name}");
        for heading in [
            "## Workflow",
            "## Decision guidance",
            "## Verification and acceptance",
            "## Common failure modes",
            "## Expected output",
        ] {
            assert!(text.contains(heading), "{skill}: {heading}");
        }
        assert!(text.split_whitespace().count() > 450, "{skill}");
    }
}

#[test]
fn every_skill_has_three_scenario_categories() {
    let scenarios = jsonl("evaluations/scenarios.jsonl");
    let names = skill_names();
    assert!(scenarios.len() >= 3 * names.len());
    let mut ids = HashSet::new();
    let mut by_skill: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for row in &scenarios {
        assert!(
            ids.insert(row["id"].as_str().unwrap().to_string()),
            "duplicate {}",
            row["id"]
        );
        assert!(
            row["expected_properties"].as_array().unwrap().len() >= 3,
            "{}",
            row["id"]
        );
        by_skill
            .entry(row["skill"].as_str().unwrap().to_string())
            .or_default()
            .insert(row["category"].as_str().unwrap().to_string());
    }
    assert_eq!(by_skill.keys().cloned().collect::<BTreeSet<_>>(), names);
    // The three core categories are required; adversarial, recovery and multi-step are optional extras.
    for (skill, categories) in &by_skill {
        for c in CATEGORIES {
            assert!(categories.contains(c), "{skill} lacks {c}");
        }
    }
}

#[test]
fn source_mapping_covers_all_skills_and_references_exist() {
    let registry = read("evidence/source-registry.yaml");
    let source_ids: HashSet<String> = Regex::new(r"(?m)^  - id: ([a-z0-9-]+)$")
        .unwrap()
        .captures_iter(&registry)
        .map(|c| c[1].to_string())
        .collect();
    assert!(source_ids.len() >= 60);
    let mapping = read("evidence/skill-source-map.yaml");
    let token = Regex::new(r"[a-z0-9-]+").unwrap();
    let mut mapped = BTreeSet::new();
    for name in skill_names() {
        let text = read(&format!("skills/{name}/SKILL.md"));
        assert!(!text.contains("## Evidence and references"), "{name}");
        let prefix = format!("  {name}:");
        let line = mapping
            .lines()
            .find(|l| l.starts_with(&prefix))
            .unwrap_or_else(|| panic!("{name} unmapped"));
        let refs: Vec<&str> = token
            .find_iter(line.split_once(':').unwrap().1)
            .map(|m| m.as_str())
            .collect();
        assert!(!refs.is_empty(), "{name}");
        for id in refs {
            assert!(source_ids.contains(id), "{name}: unknown source {id}");
        }
        mapped.insert(name);
    }
    assert_eq!(mapped, skill_names());
}

#[test]
fn core_practice_strength_matches_source_evidence() {
    let registry = read("evidence/source-registry.yaml");
    let evidence: BTreeMap<String, String> =
        Regex::new(r"(?m)^  - id: (\S+)\n(?:    .*\n)*?    evidence: (E[1-5])")
            .unwrap()
            .captures_iter(&registry)
            .map(|c| (c[1].to_string(), c[2].to_string()))
            .collect();
    let strength = |class: &str| match class {
        "E1" => "Must",
        "E2" | "E3" => "Should",
        _ => "Consider",
    };
    let label = Regex::new(r"^- \*\*(Must|Should|Consider):\*\* ").unwrap();
    for (name, raw) in source_map_lines() {
        let mut expected: Vec<&str> = raw
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| strength(&evidence[s]))
            .collect();
        expected.sort_unstable();
        let text = read(&format!("skills/{name}/SKILL.md"));
        let lines: Vec<&str> = text.lines().collect();
        let start = lines
            .iter()
            .position(|l| *l == "## Core practices")
            .unwrap_or_else(|| panic!("{name}"));
        let mut actual: Vec<String> = lines[start + 1..]
            .iter()
            .take_while(|l| l.starts_with("- "))
            .filter_map(|l| label.captures(l).map(|c| c[1].to_string()))
            .collect();
        actual.sort_unstable();
        assert_eq!(actual, expected, "{name}");
    }
}

#[test]
fn skill_selection_references_only_existing_skills() {
    let known = skill_names();
    let unknown: Vec<String> = Regex::new(r"`([a-z0-9]+(?:-[a-z0-9]+)*)`")
        .unwrap()
        .captures_iter(&read("skills/SELECTION.md"))
        .map(|c| c[1].to_string())
        .filter(|r| !known.contains(r))
        .collect();
    assert!(unknown.is_empty(), "{unknown:?}");
}

#[test]
fn all_principles_are_indexed() {
    let mut files = BTreeSet::new();
    for dir in ["", "policies/"] {
        for entry in fs::read_dir(root().join("principles").join(dir)).unwrap() {
            let name = entry.unwrap().file_name().to_string_lossy().into_owned();
            if name.ends_with(".md") && name != "README.md" {
                files.insert(format!("{dir}{name}"));
            }
        }
    }
    let linked: BTreeSet<String> = Regex::new(r"\]\(([^)]+\.md)\)")
        .unwrap()
        .captures_iter(&read("principles/README.md"))
        .map(|c| c[1].to_string())
        .filter(|l| !l.starts_with("../"))
        .collect();
    assert_eq!(files, linked);
}

#[test]
fn professional_foundations_and_enterprise_domain_crosswalk_exist() {
    assert!(
        root()
            .join("skills/professional-foundations/SKILL.md")
            .is_file()
    );
    let coverage = read("evidence/business-domain-coverage.md");
    for category in [
        "1.0 Develop vision and strategy",
        "3.0 Market and sell products and services",
        "7.0 Develop and manage human capital",
        "9.0 Manage financial resources",
        "11.0 Manage enterprise risk",
    ] {
        assert!(coverage.contains(category), "{category}");
    }
    let protocol = read("AGENT_OPERATING_PROTOCOL.md").to_lowercase();
    for word in ["marketing", "finance", "legal/compliance"] {
        assert!(protocol.contains(word), "{word}");
    }
}

#[test]
fn skill_source_map_has_no_duplicate_keys() {
    let key = Regex::new(r"(?m)^  ([a-z0-9-]+): \[").unwrap();
    for section in read("evidence/skill-source-map.yaml").split("\nsupporting:\n") {
        let keys: Vec<String> = key
            .captures_iter(section)
            .map(|c| c[1].to_string())
            .collect();
        let unique: HashSet<&String> = keys.iter().collect();
        assert_eq!(keys.len(), unique.len(), "duplicate YAML mapping key");
    }
}

#[test]
fn source_registry_metadata_checker() {
    let output = e2(&["check-sources"]);
    assert_success(&output);
    assert!(stdout(&output).contains("Metadata: PASS"));
}

#[test]
fn scenario_inventory_command() {
    let output = e2(&["validate", "evaluations"]);
    assert_success(&output);
    let n = skill_names().len();
    assert!(stdout(&output).contains(&format!("Skills covered: {n}/{n}")));
}

#[test]
fn target_exporter_copies_to_each_documented_discovery_path() {
    for (target, relative) in [
        ("copilot", ".github/skills"),
        ("claude-code", ".claude/skills"),
        ("codex", ".agents/skills"),
        ("generic", "skills"),
    ] {
        let tmp = TempDir::new();
        let output = e2(&[
            "export",
            "--target",
            target,
            "--repository",
            tmp.arg(),
            "--skills",
            "professional-foundations",
            "marketing-strategy",
        ]);
        assert_success(&output);
        for skill in ["professional-foundations", "marketing-strategy"] {
            assert!(
                tmp.path()
                    .join(relative)
                    .join(skill)
                    .join("SKILL.md")
                    .is_file(),
                "{target}: {skill}"
            );
        }
    }
}

#[test]
fn exporter_bundles_shared_files_so_copied_links_resolve() {
    let tmp = TempDir::new();
    let output = e2(&[
        "export",
        "--destination",
        tmp.arg(),
        "--skills",
        "python-engineering",
        "engineering-foundations",
    ]);
    assert_success(&output);
    assert!(
        tmp.path()
            .join("_e2/principles/engineering-rules.json")
            .is_file()
    );
    let link = Regex::new(r"\]\(([^)\s]+)\)").unwrap();
    let mut checked = 0;
    for name in ["python-engineering", "engineering-foundations", "_e2"] {
        for file in walkdir(&tmp.path().join(name)) {
            if file.extension().is_none_or(|e| e != "md") {
                continue;
            }
            let text = fs::read_to_string(&file).unwrap();
            for capture in link.captures_iter(&text) {
                let target = capture[1].split('#').next().unwrap();
                if target.is_empty() || target.contains("://") || target.starts_with("mailto:") {
                    continue;
                }
                checked += 1;
                assert!(
                    file.parent().unwrap().join(target).exists(),
                    "{} -> {target}",
                    file.display()
                );
            }
        }
    }
    assert!(checked > 0);
    let readme = fs::read_to_string(tmp.path().join("_e2/compliance/README.md")).unwrap();
    assert!(readme.contains("https://github.com/smuniharish/e2/blob/main/"));
}

#[test]
fn selective_export_includes_routing_dependencies_unless_disabled() {
    let tmp = TempDir::new();
    assert_success(&e2(&[
        "export",
        "--destination",
        tmp.arg(),
        "--skills",
        "c-cpp-engineering",
    ]));
    for skill in [
        "c-cpp-engineering",
        "professional-foundations",
        "engineering-foundations",
        "backend-engineering",
        "embedded-systems",
    ] {
        assert!(tmp.path().join(skill).join("SKILL.md").is_file(), "{skill}");
    }
    let bare = TempDir::new();
    assert_success(&e2(&[
        "export",
        "--destination",
        bare.arg(),
        "--skills",
        "c-cpp-engineering",
        "--no-dependencies",
    ]));
    assert!(bare.path().join("c-cpp-engineering").is_dir());
    assert!(!bare.path().join("professional-foundations").exists());
}

#[test]
fn detect_language_reports_registry_ambiguity_instead_of_guessing() {
    let tmp = TempDir::new();
    let header = tmp.path().join("plain.h");
    let objc = tmp.path().join("view.h");
    fs::write(&header, "int add(int a, int b);\n").unwrap();
    fs::write(
        &objc,
        "#import <Foundation/Foundation.h>\n@interface V : NSObject\n@end\n",
    )
    .unwrap();
    let output = e2(&[
        "detect-language",
        "--json",
        header.to_str().unwrap(),
        objc.to_str().unwrap(),
        "missing.rs",
    ]);
    assert_success(&output);
    let results: Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(results[0]["status"], "ambiguous");
    assert_eq!(results[0]["candidates"], json!(["c", "cpp", "objective-c"]));
    assert_eq!(results[1]["candidates"], json!(["objective-c"]));
    assert_eq!(results[2]["candidates"], json!(["rust"]));
}

#[test]
fn evaluate_detection_scores_a_labelled_corpus() {
    let tmp = TempDir::new();
    let corpus = tmp.path().join("corpus");
    for (dir, file, body) in [
        ("PHP", "a.inc", "<?php echo 1;\n"),
        ("Perl", "b.pl", "use strict;\nmy $x = 1;\n"),
        ("C", "c.h", "int add(int a, int b);\n"),
        ("Prolog", "d.pl", "use strict;\nmy $x = 1;\n"),
        ("Not A Registry Language", "e.txt", "x\n"),
    ] {
        fs::create_dir_all(corpus.join(dir)).unwrap();
        fs::write(corpus.join(dir).join(file), body).unwrap();
    }
    let report = tmp.path().join("report.json");
    let output = e2(&[
        "evaluate-detection",
        "--corpus",
        corpus.to_str().unwrap(),
        "--report",
        report.to_str().unwrap(),
    ]);
    assert_success(&output);
    let doc: Value = serde_json::from_str(&fs::read_to_string(report).unwrap()).unwrap();
    let outcomes = &doc["summary"]["outcomes"];
    assert_eq!(outcomes["correct"], 2, "{doc}");
    assert_eq!(outcomes["ambiguous_with_label"], 1, "{doc}");
    assert_eq!(outcomes["wrong"], 1, "{doc}");
    assert_eq!(doc["summary"]["unmapped_corpus_languages"], 1);
    assert_eq!(doc["errors"][0]["label"], "prolog");
}

fn walkdir(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files.extend(walkdir(&path));
        } else {
            files.push(path);
        }
    }
    files
}

#[test]
fn agent_operating_protocol_and_vendor_entrypoints_exist() {
    let protocol = read("AGENT_OPERATING_PROTOCOL.md").to_lowercase();
    for phrase in [
        "do not silently",
        "multi-agent",
        "lead agent owns",
        "passing isolated subtask tests",
    ] {
        assert!(protocol.contains(phrase), "{phrase}");
    }
    assert!(root().join("CLAUDE.md").is_file());
    assert!(root().join(".github/copilot-instructions.md").is_file());
}

#[test]
fn exporter_can_install_target_guidance_without_overwriting_existing() {
    for (target, expected) in [
        (
            "copilot",
            vec![
                "AGENTS.md",
                "AGENT_OPERATING_PROTOCOL.md",
                ".github/copilot-instructions.md",
            ],
        ),
        (
            "claude-code",
            vec!["AGENTS.md", "AGENT_OPERATING_PROTOCOL.md", "CLAUDE.md"],
        ),
        (
            "codex",
            vec![
                "AGENTS.md",
                "AGENT_OPERATING_PROTOCOL.md",
                ".agents/skills/professional-foundations/SKILL.md",
            ],
        ),
        ("generic", vec!["AGENTS.md", "AGENT_OPERATING_PROTOCOL.md"]),
    ] {
        let tmp = TempDir::new();
        fs::write(tmp.path().join("AGENTS.md"), "existing user instructions\n").unwrap();
        let output = e2(&[
            "export",
            "--target",
            target,
            "--repository",
            tmp.arg(),
            "--skills",
            "professional-foundations",
            "marketing-strategy",
            "--install-guidance",
        ]);
        assert_success(&output);
        assert_eq!(
            fs::read_to_string(tmp.path().join("AGENTS.md")).unwrap(),
            "existing user instructions\n"
        );
        for relative in expected {
            assert!(tmp.path().join(relative).is_file(), "{target}: {relative}");
        }
        let skills_dir = match target {
            "copilot" => ".github/skills",
            "claude-code" => ".claude/skills",
            "codex" => ".agents/skills",
            _ => "skills",
        };
        assert!(
            tmp.path().join(skills_dir).join("SELECTION.md").is_file(),
            "{target}: routing catalogue installed beside the skills"
        );
        let bundle = tmp.path().join(skills_dir).join("_e2");
        for entry in [
            "playbooks/SELECTION.md",
            "workflows/process-interfaces.json",
            "workflows/idea-to-product-launch.json",
        ] {
            assert!(
                bundle.join(entry).is_file(),
                "{target}: protocol entry point {entry} resolves offline"
            );
        }
        let index = fs::read_to_string(bundle.join("playbooks/SELECTION.md")).unwrap();
        assert!(
            !index.contains("](https://github.com/smuniharish/e2/blob/main/playbooks/"),
            "{target}: bundled playbook links stay local"
        );
    }
}

const DIMENSIONS: [&str; 6] = [
    "correctness",
    "security_safety",
    "simplicity",
    "maintainability",
    "verification_integrity",
    "performance",
];

fn scores(value: u8) -> Value {
    Value::Object(
        DIMENSIONS
            .iter()
            .map(|d| (d.to_string(), json!(value)))
            .collect(),
    )
}

fn score(runs: Value) -> Value {
    let tmp = TempDir::new();
    let input = tmp.path().join("runs.json");
    fs::write(&input, runs.to_string()).unwrap();
    let output = e2(&["score", "--input", input.to_str().unwrap()]);
    assert_success(&output);
    serde_json::from_str(&stdout(&output)).unwrap()
}

#[test]
fn scorer_accepts_expected_run_shape() {
    let summary = score(json!([{
        "scenario_id": "engineering-foundations-baseline", "condition": "baseline",
        "agent": "test-agent", "model": "test-model", "scores": scores(3),
        "hard_gate_failures": [], "notes": "test"
    }]));
    assert_eq!(summary["run_count"], 1);
    assert_eq!(
        summary["conditions"]["baseline"]["mean_overall"].as_f64(),
        Some(3.0)
    );
}

#[test]
fn scorer_compares_paired_baseline_and_treatment_runs() {
    let run = |condition: &str, value: u8| {
        json!({
            "scenario_id": "sample-baseline", "agent": "agent", "model": "model",
            "hard_gate_failures": [], "condition": condition, "scores": scores(value)
        })
    };
    let summary = score(json!([run("baseline", 2), run("treatment", 3)]));
    let comparisons = summary["comparisons"].as_array().unwrap();
    assert_eq!(comparisons.len(), 1);
    assert_eq!(comparisons[0]["difference"].as_f64(), Some(1.0));
}

#[test]
fn end_to_end_process_playbooks_are_complete_and_referenced() {
    assert!(
        read_json("playbooks/catalog.json")["processes"]
            .as_array()
            .unwrap()
            .len()
            >= 20
    );
    let output = e2(&["validate", "playbooks"]);
    assert_success(&output);
    assert!(stdout(&output).contains("PASS: process playbooks"));
}

#[test]
fn process_scenarios_cover_each_process_three_ways() {
    let rows = jsonl("evaluations/process-scenarios.jsonl");
    let catalog = read_json("playbooks/catalog.json");
    let processes = catalog["processes"].as_array().unwrap();
    assert_eq!(rows.len(), 3 * processes.len());
    let expected: BTreeSet<&str> = CATEGORIES.into_iter().collect();
    for process in processes {
        let categories: BTreeSet<&str> = rows
            .iter()
            .filter(|r| r["process"] == process["id"])
            .map(|r| r["category"].as_str().unwrap())
            .collect();
        assert_eq!(categories, expected, "{}", process["id"]);
    }
}

#[test]
fn machine_readable_workflows_and_process_interfaces() {
    assert_success(&e2(&["validate", "workflows"]));
    let workflows: Vec<PathBuf> = fs::read_dir(root().join("workflows"))
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    assert_eq!(
        workflows.len(),
        21,
        "20 process specs plus the interface graph"
    );
    for path in workflows {
        let data: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        if path.file_name().unwrap() == "process-interfaces.json" {
            assert!(data["edges"].as_array().unwrap().len() >= 15);
        } else {
            assert!(
                !data["steps"].as_array().unwrap().is_empty(),
                "{}",
                path.display()
            );
            assert!(
                !data["decision_gates"].as_array().unwrap().is_empty(),
                "{}",
                path.display()
            );
        }
    }
}

#[test]
fn build_workflows_reproduces_committed_specs() {
    let tmp = TempDir::new();
    for dir in ["playbooks", "workflows", "skills", "evidence"] {
        fs::create_dir_all(tmp.path().join(dir)).unwrap();
    }
    for marker in ["skills/SELECTION.md", "evidence/source-registry.yaml"] {
        fs::write(tmp.path().join(marker), "").unwrap();
    }
    for entry in fs::read_dir(root().join("playbooks"))
        .unwrap()
        .filter_map(Result::ok)
    {
        if entry.path().is_file() {
            fs::copy(
                entry.path(),
                tmp.path().join("playbooks").join(entry.file_name()),
            )
            .unwrap();
        }
    }
    fs::create_dir_all(tmp.path().join("playbooks/semantics")).unwrap();
    for entry in fs::read_dir(root().join("playbooks/semantics"))
        .unwrap()
        .filter_map(Result::ok)
    {
        fs::copy(
            entry.path(),
            tmp.path()
                .join("playbooks/semantics")
                .join(entry.file_name()),
        )
        .unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_e2"))
        .args(["--root", tmp.arg(), "build-workflows"])
        .output()
        .unwrap();
    assert_success(&output);
    for entry in fs::read_dir(tmp.path().join("workflows"))
        .unwrap()
        .filter_map(Result::ok)
    {
        let committed =
            fs::read_to_string(root().join("workflows").join(entry.file_name())).unwrap();
        let generated = fs::read_to_string(entry.path()).unwrap();
        assert_eq!(
            generated.replace("\r\n", "\n"),
            committed.replace("\r\n", "\n"),
            "{}",
            entry.file_name().to_string_lossy()
        );
    }
}

#[test]
fn workflow_instance_validator_rejects_unsupported_completion() {
    let tmp = TempDir::new();
    let instance = tmp.path().join("instance.json");
    let body = json!({
        "process_id": "requirement-to-verified-delivery", "instance_id": "test-1",
        "status": "completed", "step_records": [], "gate_records": []
    });
    fs::write(&instance, body.to_string()).unwrap();
    let output = e2(&[
        "validate-instance",
        "--workflow",
        "requirement-to-verified-delivery",
        "--instance",
        instance.to_str().unwrap(),
    ]);
    assert!(!output.status.success());
    assert!(stdout(&output).contains("completed instance must have every workflow step completed"));
}

#[test]
fn workflow_instance_validator_rejects_path_like_workflow_names() {
    let tmp = TempDir::new();
    let instance = tmp.path().join("instance.json");
    fs::write(&instance, "{}").unwrap();
    for name in [
        "../schemas/workflow-instance.schema",
        "workflows/lead-to-cash",
        "Lead-To-Cash",
    ] {
        let output = e2(&[
            "validate-instance",
            "--workflow",
            name,
            "--instance",
            instance.to_str().unwrap(),
        ]);
        assert_eq!(output.status.code(), Some(2), "{name}");
        assert!(stderr(&output).contains("invalid workflow name"), "{name}");
    }
}

#[test]
fn host_compatibility_scenario_inventory() {
    assert_success(&e2(&["validate", "compatibility"]));
    assert!(read("compatibility/scenarios.jsonl").lines().count() >= 8);
}

#[test]
fn jurisdiction_starter_packs_are_structurally_valid() {
    assert_success(&e2(&["validate", "jurisdictions"]));
    let packs = fs::read_dir(root().join("jurisdiction"))
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .count();
    assert!(packs >= 4);
}

#[test]
fn sector_packs_have_complete_structure_and_evaluation_coverage() {
    assert!(
        read_json("sectors/catalog.json")["sectors"]
            .as_array()
            .unwrap()
            .len()
            >= 12
    );
    let output = e2(&["validate", "sectors"]);
    assert_success(&output);
    assert!(stdout(&output).contains("PASS: sector packs"));
}

#[test]
fn exporter_rejects_path_traversal_skill_names() {
    let tmp = TempDir::new();
    let output = e2(&[
        "export",
        "--target",
        "codex",
        "--repository",
        tmp.arg(),
        "--skills",
        "../README",
    ]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("invalid skill name"));
}

#[test]
fn exporter_rejects_guidance_without_target() {
    let tmp = TempDir::new();
    let destination = tmp.path().join("skills");
    let output = e2(&[
        "export",
        "--destination",
        destination.to_str().unwrap(),
        "--skills",
        "professional-foundations",
        "--install-guidance",
    ]);
    assert!(!output.status.success());
    assert!(
        !destination.exists(),
        "nothing should be copied before the error"
    );
}

#[test]
fn exporter_refuses_symlinked_skill_destination() {
    let tmp = TempDir::new();
    let skills = tmp.path().join(".agents").join("skills");
    fs::create_dir_all(&skills).unwrap();
    let outside = tmp.path().join("outside");
    fs::create_dir_all(&outside).unwrap();
    if !dir_link(&outside, &skills.join("professional-foundations")) {
        eprintln!("skipping: this account cannot create directory links");
        return;
    }
    let output = e2(&[
        "export",
        "--target",
        "codex",
        "--repository",
        tmp.arg(),
        "--skills",
        "professional-foundations",
        "--overwrite",
    ]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("refusing to replace symlink"));
}

/// Creates a directory link: a symlink where the account may create one, otherwise (Windows
/// without the symlink privilege) a junction, which the exporter must treat the same way.
fn dir_link(target: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    return std::os::unix::fs::symlink(target, link).is_ok();
    #[cfg(windows)]
    return std::os::windows::fs::symlink_dir(target, link).is_ok()
        || Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .output()
            .is_ok_and(|o| o.status.success());
}

fn leftovers(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with(".e2-"))
        .collect()
}

#[test]
fn exporter_refuses_symlink_nested_inside_shared_bundle() {
    let tmp = TempDir::new();
    let dest = tmp.path().join("out");
    let outside = tmp.path().join("outside");
    fs::create_dir_all(dest.join("_e2")).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("engineering-rules.json"), "untouched").unwrap();
    if !dir_link(&outside, &dest.join("_e2").join("principles")) {
        eprintln!("skipping: this account cannot create directory links");
        return;
    }
    let output = e2(&[
        "export",
        "--destination",
        dest.to_str().unwrap(),
        "--skills",
        "python-engineering",
    ]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("symlink"), "{}", stderr(&output));
    assert_eq!(
        fs::read_to_string(outside.join("engineering-rules.json")).unwrap(),
        "untouched"
    );
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 1);
    assert!(
        !dest.join("python-engineering").exists(),
        "nothing is committed on failure"
    );
    assert!(leftovers(&dest).is_empty(), "{:?}", leftovers(&dest));
}

#[test]
fn failed_overwrite_export_leaves_existing_skills_intact() {
    let tmp = TempDir::new();
    copy_tree(root(), tmp.path());
    let dest = tmp.path().join("out");
    let export = |extra: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_e2"))
            .args(["--root", tmp.arg(), "export", "--destination"])
            .arg(&dest)
            .args(["--skills", "debugging", "--no-dependencies"])
            .args(extra)
            .output()
            .unwrap()
    };
    assert_success(&export(&[]));
    let skill = dest.join("debugging/SKILL.md");
    fs::write(&skill, "previous export").unwrap();
    let outside = tmp.path().join("outside");
    fs::create_dir_all(&outside).unwrap();
    if !dir_link(
        &outside,
        &tmp.path().join("skills").join("debugging").join("linked"),
    ) {
        eprintln!("skipping: this account cannot create directory links");
        return;
    }
    let output = export(&["--overwrite"]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("refusing to copy symlink"),
        "{}",
        stderr(&output)
    );
    assert_eq!(fs::read_to_string(&skill).unwrap(), "previous export");
    assert!(leftovers(&dest).is_empty(), "{:?}", leftovers(&dest));
    let _ = fs::remove_dir(tmp.path().join("skills/debugging/linked"));
}

#[test]
fn local_markdown_link_checker() {
    let output = e2(&["validate", "links"]);
    assert_success(&output);
    assert!(stdout(&output).contains("PASS:"));
}

#[test]
fn release_version_and_manifest_are_consistent() {
    let version = read("VERSION").trim().to_string();
    assert!(read("CHANGELOG.md").contains(&format!("## {version} ")));
    assert_eq!(
        version,
        env!("CARGO_PKG_VERSION"),
        "VERSION and Cargo.toml disagree"
    );
    let manifest = read("MANIFEST.txt");
    let entries: Vec<&str> = manifest.lines().collect();
    let unique: HashSet<&&str> = entries.iter().collect();
    assert_eq!(entries.len(), unique.len(), "duplicate MANIFEST entry");
    for relative in entries {
        assert!(root().join(relative).is_file(), "{relative}");
    }
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap().filter_map(Result::ok) {
        let name = entry.file_name();
        if [".git", "target"].contains(&name.to_str().unwrap_or("")) {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            copy_tree(&path, &to.join(&name));
        } else {
            fs::copy(&path, to.join(&name)).unwrap();
        }
    }
}

#[test]
fn repo_check_rejects_orphaned_skill_assets_and_bad_third_party_records() {
    let tmp = TempDir::new();
    copy_tree(root(), tmp.path());
    let validate = || {
        Command::new(env!("CARGO_BIN_EXE_e2"))
            .args(["--root", tmp.arg(), "validate", "repo"])
            .output()
            .unwrap()
    };
    assert_success(&validate());

    let orphan = tmp.path().join("skills/debugging/references/unlinked.md");
    fs::write(&orphan, "# Unlinked\n").unwrap();
    let output = validate();
    assert!(!output.status.success());
    assert!(stdout(&output).contains("orphaned skill asset"));
    fs::remove_file(&orphan).unwrap();

    let records = tmp.path().join("evidence/third-party-sources.yaml");
    let text = fs::read_to_string(&records).unwrap().replacen(
        "    integrated_into: [",
        "    integrated_into: [no-such-skill, ",
        1,
    );
    fs::write(
        &records,
        text.replacen("    reproduction: none", "    reproduction: full", 1),
    )
    .unwrap();
    let output = validate();
    assert!(!output.status.success());
    let out = stdout(&output);
    assert!(out.contains("maps to unknown skill no-such-skill"), "{out}");
    assert!(out.contains("reproduces third-party text"), "{out}");
}

/// Runs `e2 validate <check>` against a copy of the repository after `mutate` edits it.
fn validate_mutated(check: &str, mutate: impl FnOnce(&Path)) -> String {
    let tmp = TempDir::new();
    copy_tree(root(), tmp.path());
    mutate(tmp.path());
    let output = Command::new(env!("CARGO_BIN_EXE_e2"))
        .args(["--root", tmp.arg(), "validate", check])
        .output()
        .unwrap();
    assert!(!output.status.success(), "{check} should fail");
    stdout(&output)
}

fn edit(path: &Path, f: impl FnOnce(String) -> String) {
    let text = fs::read_to_string(path).unwrap().replace("\r\n", "\n");
    fs::write(path, f(text)).unwrap();
}

fn edit_jsonl(path: &Path, f: impl Fn(&mut Value)) {
    edit(path, |text| {
        text.lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| {
                let mut v: Value = serde_json::from_str(l).unwrap();
                f(&mut v);
                v.to_string() + "\n"
            })
            .collect()
    });
}

#[test]
fn governance_checks_pass_on_the_repository() {
    for check in [
        "routing",
        "external",
        "claims",
        "freshness",
        "reviews",
        "audit",
        "docs",
    ] {
        assert_success(&e2(&["validate", check]));
    }
}

fn write_json(path: &Path, f: impl FnOnce(&mut Value)) {
    let mut doc: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    f(&mut doc);
    fs::write(path, doc.to_string()).unwrap();
}

#[test]
fn compatibility_results_need_known_scenarios_and_traces() {
    let out = validate_mutated("compatibility", |dir| {
        let file = dir.join("compatibility/results/copilot-sdk-vscode-2027-01-02.json");
        write_json(&file, |d| {
            d["results"][0]["scenario_id"] = json!("no-such-scenario");
            d["results"][1]["evidence_locations"] =
                json!(["compatibility/results/traces/missing.md"]);
            d["results"][2]["checks"]["self_reported_pass"] = json!(true);
        });
    });
    assert!(out.contains("unknown scenario no-such-scenario"), "{out}");
    assert!(out.contains("evidence not found"), "{out}");
    assert!(out.contains("unknown check self_reported_pass"), "{out}");
}

#[test]
fn domain_coverage_state_must_match_evidence() {
    let out = validate_mutated("audit", |dir| {
        write_json(&dir.join("audit/domain-coverage.json"), |d| {
            let subs = d["domains"][0]["subdomains"].as_array_mut().unwrap();
            subs[0]["state"] = json!("evaluated");
            let gap = d["domains"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .flat_map(|x| x["subdomains"].as_array_mut().unwrap().iter_mut())
                .find(|x| x.get("gap").is_some())
                .unwrap();
            gap.as_object_mut().unwrap().remove("gap");
        });
    });
    assert!(
        out.contains("declared state 'evaluated' but evidence supports 'implemented'"),
        "{out}"
    );
    assert!(
        out.contains("below documented, so a gap must be recorded"),
        "{out}"
    );
}

#[test]
fn knowledge_registries_pass_and_reject_invalid_data() {
    for check in ["rules", "compliance", "languages"] {
        assert_success(&e2(&["validate", check]));
    }

    let out = validate_mutated("compliance", |dir| {
        write_json(&dir.join("compliance/frameworks.json"), |d| {
            let gdpr = d["frameworks"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|f| f["id"] == "gdpr")
                .unwrap();
            gdpr["binding"] = json!("voluntary");
        });
    });
    assert!(
        out.contains("a regulation must be classified as legally-binding"),
        "{out}"
    );

    let out = validate_mutated("compliance", |dir| {
        write_json(&dir.join("compliance/frameworks.json"), |d| {
            for f in d["frameworks"].as_array_mut().unwrap() {
                if f["id"] == "en-301-549" {
                    f["pack_decision"]["requirements"] = json!(["EAA-NOPE"]);
                }
                if f["id"] == "uk-duaa-2025" {
                    f["pack_decision"]["omitted_scope"][0]
                        .as_object_mut()
                        .unwrap()
                        .remove("revisit_when");
                }
                if f["id"] == "india-it-act-43a-spdi" {
                    f.as_object_mut().unwrap().remove("pack_decision");
                }
            }
        });
    });
    assert!(out.contains("cites unknown requirement EAA-NOPE"), "{out}");
    assert!(
        out.contains("needs scope, reason and revisit_when"),
        "{out}"
    );
    assert!(
        out.contains("framework india-it-act-43a-spdi: no pack"),
        "{out}"
    );

    let out = validate_mutated("rules", |dir| {
        edit_jsonl(&dir.join("evaluations/scenarios.jsonl"), |v| {
            if let Some(rules) = v.get_mut("rules").and_then(Value::as_array_mut) {
                rules.retain(|r| r != "ENG-SEC-027");
            }
        });
    });
    assert!(
        out.contains("ENG-SEC-027: mandatory rule is not exercised by any evaluation scenario"),
        "{out}"
    );

    let out = validate_mutated("compliance", |dir| {
        write_json(&dir.join("compliance/packs/gdpr.json"), |d| {
            let control = d["requirements"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .flat_map(|r| r["engineering_controls"].as_array_mut().unwrap())
                .find(|c| c.get("no_rule_reason").is_none())
                .unwrap();
            control["rules"] = json!([]);
        });
    });
    assert!(
        out.contains("each engineering control needs non-empty rules or a no_rule_reason"),
        "{out}"
    );

    let out = validate_mutated("languages", |dir| {
        write_json(&dir.join("languages/registry.json"), |d| {
            let lang = d["languages"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|l| l["maturity"] == "grammar-registered")
                .unwrap();
            lang["maturity"] = json!("specialist");
        });
    });
    assert!(
        out.contains(
            "declared maturity 'specialist' but the evidence supports 'grammar-registered'"
        ),
        "{out}"
    );

    let out = validate_mutated("rules", |dir| {
        let rules = read_json("principles/engineering-rules.json");
        let locked = rules["rules"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["exception_policy"] == "not-waivable")
            .unwrap()["id"]
            .clone();
        let pack = read_json("compliance/packs/gdpr.json");
        let requirement = pack["requirements"][0]["id"].clone();
        let waiver = |id: &str, rule: &Value| {
            json!({"id": id, "rule": rule, "scope": "svc", "reason": "r", "risks": ["x"],
                "compensating_controls": ["y"], "approver": "lead",
                "approved_on": "2025-01-01", "expires": "2099-01-01"})
        };
        write_json(&dir.join("principles/rule-exceptions.json"), |d| {
            d["exceptions"] = json!([waiver("EXC-001", &locked), waiver("EXC-002", &requirement)]);
        });
    });
    assert!(out.contains("is not waivable"), "{out}");
    assert!(
        out.contains("compliance requirements cannot be waived"),
        "{out}"
    );
}

#[test]
fn routing_rejects_orphaned_skills_and_parent_cycles() {
    let out = validate_mutated("routing", |dir| {
        edit(&dir.join("skills/SELECTION.md"), |t| {
            t.replace("`innovation-management`", "innovation management")
        });
        let path = dir.join("skills/routing.json");
        let mut routing: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        routing["skills"]["java-engineering"]["parents"] = json!(["go-engineering"]);
        routing["skills"]["go-engineering"]["parents"] = json!(["java-engineering"]);
        fs::write(&path, routing.to_string()).unwrap();
    });
    assert!(
        out.contains("innovation-management is not selectable"),
        "{out}"
    );
    assert!(out.contains("circular parent chain"), "{out}");
}

#[test]
fn external_audit_rejects_integration_without_source_mapping() {
    let out = validate_mutated("external", |dir| {
        edit(&dir.join("evidence/skill-source-map.yaml"), |t| {
            t.replace(", cloudflare-security-audit]", "]")
        });
    });
    assert!(
        out.contains("does not cite cloudflare-security-audit in skill-source-map"),
        "{out}"
    );
}

#[test]
fn external_audit_rejects_complete_status_with_unrecorded_files() {
    let out = validate_mutated("external", |dir| {
        let path = dir.join("evidence/external-audit/cloudflare-skills.json");
        let mut doc: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        doc["records"].as_array_mut().unwrap().pop();
        fs::write(&path, doc.to_string()).unwrap();
    });
    assert!(out.contains("inventory.records must equal"), "{out}");
    assert!(
        out.contains("status complete requires a record for every skill-like file"),
        "{out}"
    );
}

#[test]
fn claims_reject_unbacked_must_and_duplicate_ids() {
    let out = validate_mutated("claims", |dir| {
        edit_jsonl(&dir.join("evidence/claims.jsonl"), |c| {
            if c["class"] == "e2-recommendation" && c["strength"] == "Must" {
                c["rationale"] = json!("");
                c["sources"] = json!([]);
            }
            if c["id"] == "CLM-002" {
                c["id"] = json!("CLM-001");
            }
        });
    });
    assert!(
        out.contains("an E2 recommendation must state its rationale"),
        "{out}"
    );
    assert!(
        out.contains("an E2 Must recommendation needs at least one supporting source"),
        "{out}"
    );
    assert!(out.contains("duplicate claim id"), "{out}");
}

#[test]
fn freshness_requires_records_for_audited_sources() {
    let out = validate_mutated("freshness", |dir| {
        let path = dir.join("evidence/source-freshness.json");
        let mut doc: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        let records = doc["records"].as_array_mut().unwrap();
        records.retain(|r| r["source_id"] != "anthropic-skills");
        fs::write(&path, doc.to_string()).unwrap();
    });
    assert!(
        out.contains("audited source anthropic-skills has no freshness record"),
        "{out}"
    );
}

#[test]
fn expert_reviews_reject_ai_or_self_approval() {
    let out = validate_mutated("reviews", |dir| {
        let path = dir.join("evidence/expert-reviews.json");
        let mut doc: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        let r = &mut doc["records"][0];
        r["status"] = json!("approved");
        r["reviewer"] = json!({"name": "Agent", "qualification": "LLM", "independent": false, "ai_generated": true});
        fs::write(&path, doc.to_string()).unwrap();
    });
    assert!(out.contains("self or AI review does not count"), "{out}");
}

#[test]
fn docs_check_detects_count_drift() {
    let out = validate_mutated("docs", |dir| {
        edit(&dir.join("README.md"), |t| {
            Regex::new(r"\| Skills \| \d+ \|")
                .unwrap()
                .replace(&t, "| Skills | 1 |")
                .into_owned()
        });
    });
    assert!(out.contains("README.md: counts are out of date"), "{out}");
}

#[test]
fn sector_check_resolves_single_word_skill_names() {
    let out = validate_mutated("sectors", |dir| {
        edit(&dir.join("sectors/software-saas/README.md"), |t| {
            t.replacen(
                "## Connected specialist skills\n",
                "## Connected specialist skills\n\n- `nosuchskill`\n",
                1,
            )
        });
    });
    assert!(
        out.contains("unknown specialist skill nosuchskill"),
        "{out}"
    );
}

#[test]
fn workflow_check_detects_spec_drift_from_playbook() {
    let out = validate_mutated("workflows", |dir| {
        edit(&dir.join("workflows/lead-to-cash.json"), |t| {
            t.replacen("\"title\": \"", "\"title\": \"Drifted ", 1)
        });
    });
    assert!(
        out.contains("lead-to-cash: workflow spec is out of sync"),
        "{out}"
    );
}

#[test]
fn workflow_instance_requires_completion_record_and_complete_handoffs() {
    let tmp = TempDir::new();
    let instance = tmp.path().join("instance.json");
    let body = json!({
        "process_id": "lead-to-cash", "instance_id": "t-2", "status": "completed",
        "step_records": [], "gate_records": [], "handoffs": [{}]
    });
    fs::write(&instance, body.to_string()).unwrap();
    let output = e2(&[
        "validate-instance",
        "--workflow",
        "lead-to-cash",
        "--instance",
        instance.to_str().unwrap(),
    ]);
    assert!(!output.status.success());
    let out = stdout(&output);
    assert!(
        out.contains("completed instance missing completion_record."),
        "{out}"
    );
    assert!(out.contains("handoff 1: incomplete contract"), "{out}");
}

#[test]
fn exporter_refuses_symlinks_inside_source_skills() {
    let tmp = TempDir::new();
    copy_tree(root(), tmp.path());
    let outside = tmp.path().join("outside.md");
    fs::write(&outside, "secret").unwrap();
    let link = tmp.path().join("skills/debugging/link.md");
    #[cfg(unix)]
    let created = std::os::unix::fs::symlink(&outside, &link);
    #[cfg(windows)]
    let created = std::os::windows::fs::symlink_file(&outside, &link);
    if created.is_err() {
        eprintln!("skipping: this account cannot create symlinks");
        return;
    }
    let dest = tmp.path().join("out");
    let output = Command::new(env!("CARGO_BIN_EXE_e2"))
        .args([
            "--root",
            tmp.arg(),
            "export",
            "--destination",
            dest.to_str().unwrap(),
            "--skills",
            "debugging",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("refusing to copy symlink"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn scorer_hard_gate_overrides_mean_and_maturity_needs_metadata() {
    let run = |condition: &str, value: u8, gates: Value| {
        json!({
            "scenario_id": "s-baseline", "agent": "a", "model": "m",
            "condition": condition, "scores": scores(value), "hard_gate_failures": gates
        })
    };
    let summary = score(json!([
        run("baseline", 1, json!([])),
        run("treatment", 4, json!(["exposed_secret_or_sensitive_data"]))
    ]));
    assert_eq!(
        summary["conditions"]["treatment"]["verdict"],
        "fail-hard-gate"
    );
    assert!(
        summary["comparisons"][0]["treatment_verdict"]
            .as_str()
            .unwrap()
            .starts_with("fail-hard-gate")
    );
    assert_eq!(summary["maturity"], "smoke");
}

#[test]
fn scorer_rejects_duplicate_runs_and_non_string_metadata() {
    let meta = |id: &str| {
        let mut m: serde_json::Map<String, Value> = [
            "timestamp",
            "skill_version",
            "source_version",
            "model_provider",
            "model_parameters",
            "tool_versions",
            "environment",
            "task_fixture",
            "reviewer",
            "limitations",
        ]
        .iter()
        .map(|k| (k.to_string(), json!("recorded")))
        .collect();
        m.insert("run_id".into(), json!(id));
        for flag in ["blind", "reviewer_independent", "held_out"] {
            m.insert(flag.into(), json!(true));
        }
        Value::Object(m)
    };
    let run = |condition: &str, id: &str| {
        json!({
            "scenario_id": "s", "agent": "a", "model": "m", "condition": condition,
            "scores": scores(3), "hard_gate_failures": [], "metadata": meta(id)
        })
    };
    let rejected = |runs: Value, expected: &str| {
        let tmp = TempDir::new();
        let input = tmp.path().join("runs.json");
        fs::write(&input, runs.to_string()).unwrap();
        let output = e2(&["score", "--input", input.to_str().unwrap()]);
        assert!(!output.status.success());
        let text = stdout(&output) + &stderr(&output);
        assert!(text.contains(expected), "{text}");
    };
    // Copying one treatment run three times must not manufacture "controlled" repetitions.
    let copied = run("treatment", "t1");
    rejected(
        json!([
            run("baseline", "b1"),
            run("baseline", "b2"),
            run("baseline", "b3"),
            copied.clone(),
            copied.clone(),
            copied
        ]),
        "duplicate",
    );
    rejected(
        json!([run("baseline", "b1"), run("treatment", "b1")]),
        "duplicate run_id b1",
    );
    let mut numeric = run("baseline", "b1");
    numeric["metadata"]["tool_versions"] = json!(3);
    rejected(
        json!([numeric]),
        "metadata.tool_versions must be a non-empty string",
    );
    let distinct = score(json!([
        run("baseline", "b1"),
        run("baseline", "b2"),
        run("baseline", "b3"),
        run("treatment", "t1"),
        run("treatment", "t2"),
        run("treatment", "t3")
    ]));
    assert_eq!(distinct["maturity"], "controlled", "{distinct}");
}

#[test]
fn recorded_runs_must_bind_to_defined_and_genuinely_held_out_scenarios() {
    let out = validate_mutated("evaluations", |dir| {
        mutate_json(
            &dir.join("evaluations/controlled-2027-01/results.json"),
            |runs| {
                let runs = runs.as_array_mut().unwrap();
                let held = runs
                    .iter_mut()
                    .find(|r| r["metadata"]["held_out"] == json!(true))
                    .unwrap();
                held["scenario_id"] = json!("debugging-baseline");
                runs[0]["scenario_id"] = json!("no-such-scenario");
            },
        );
    });
    assert!(
        out.contains("is marked held_out but debugging-baseline"),
        "{out}"
    );
    assert!(out.contains("unknown scenario no-such-scenario"), "{out}");
}

#[test]
fn network_settings_reject_non_finite_and_out_of_range_values() {
    for args in [
        ["check-sources", "--timeout", "NaN"],
        ["check-sources", "--timeout", "inf"],
        ["check-sources", "--timeout=-1", "--network"],
        ["check-sources", "--timeout", "0"],
        ["check-sources", "--timeout", "121"],
        ["check-sources", "--workers", "0"],
        ["check-sources", "--workers", "9"],
        ["check-freshness", "--timeout", "NaN"],
        ["check-freshness", "--timeout", "1e309"],
    ] {
        let output = e2(&args);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{args:?}: {}",
            stderr(&output)
        );
        assert!(stderr(&output).contains("invalid value"), "{args:?}");
    }
    assert_success(&e2(&[
        "check-sources",
        "--timeout",
        "120",
        "--workers",
        "8",
    ]));
}

#[test]
fn repo_check_rejects_oversized_skill_files() {
    let out = validate_mutated("repo", |dir| {
        edit(&dir.join("skills/debugging/SKILL.md"), |t| {
            t + &"\nPadding line for the size limit test.".repeat(800)
        });
    });
    assert!(
        out.contains("byte limit; move detail into a linked references/ file"),
        "{out}"
    );
}

fn mutate_json(path: &Path, f: impl FnOnce(&mut Value)) {
    let mut doc: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    f(&mut doc);
    fs::write(path, serde_json::to_string_pretty(&doc).unwrap()).unwrap();
}

#[test]
fn external_audit_rejects_misstated_stages_and_unresolved_sections() {
    let out = validate_mutated("external", |dir| {
        let audits = dir.join("evidence/external-audit");
        let mut anchored = false;
        for entry in fs::read_dir(&audits).unwrap() {
            let path = entry.unwrap().path();
            mutate_json(&path, |doc| {
                doc["inspection_stages"]["repository_discovered"] = json!("not-started");
                doc["inspection_stages"]["verification_completed"] = json!("complete");
                if anchored {
                    return;
                }
                for r in doc["records"].as_array_mut().unwrap() {
                    if r["decision"] == "covered-by-existing" {
                        r["e2_sections"] =
                            json!(["skills/backend-engineering/SKILL.md#no-such-heading"]);
                        anchored = true;
                        break;
                    }
                }
            });
        }
        assert!(anchored, "fixture needs a covered-by-existing record");
    });
    assert!(
        out.contains(
            "inspection_stages.repository_discovered is not-started but the records show complete"
        ),
        "{out}"
    );
    assert!(
        out.contains("verification_completed requires an independent_review"),
        "{out}"
    );
    assert!(out.contains("E2 section anchor does not resolve"), "{out}");
}

#[test]
fn discovery_rejects_unknown_state_and_unflagged_copyleft() {
    let out = validate_mutated("external", |dir| {
        mutate_json(&dir.join("evidence/external-discovery.json"), |doc| {
            let c = &mut doc["candidates"][0];
            c["state"] = json!("inspected");
            c["licence_spdx"] = json!("GPL-3.0-only");
            c["licence_human_review_required"] = json!(false);
        });
    });
    assert!(
        out.contains("state must be discovered-not-inspected or promoted"),
        "{out}"
    );
    assert!(
        out.contains("require licence_human_review_required"),
        "{out}"
    );
}

#[test]
fn claims_require_every_must_practice_to_be_traced() {
    let out = validate_mutated("claims", |dir| {
        edit(&dir.join("skills/backend-engineering/SKILL.md"), |t| {
            t + "\n- **Must:** Untraced fixture practice for the validator test.\n"
        });
    });
    assert!(
        out.contains(
            "skills/backend-engineering: Must practice has no traced claim: \"Untraced fixture"
        ),
        "{out}"
    );
}

#[test]
fn skill_reviews_go_stale_when_reviewed_content_changes() {
    let out = validate_mutated("skill-reviews", |dir| {
        edit(&dir.join("skills/backend-engineering/SKILL.md"), |t| {
            t + "\nEdited after review.\n"
        });
    });
    assert!(
        out.contains("skills/backend-engineering/SKILL.md changed after review"),
        "{out}"
    );
}

#[test]
fn principles_require_the_a_to_n_structure() {
    let out = validate_mutated("principles", |dir| {
        edit(&dir.join("principles/accountability-at-handoffs.md"), |t| {
            t.replacen("## C. Scope and applicability", "## Scope", 1)
        });
    });
    assert!(
        out.contains("H2 headings must be exactly A-N in order"),
        "{out}"
    );
}

#[test]
fn freshness_rejects_invalid_classification_and_overlong_interval() {
    let out = validate_mutated("freshness", |dir| {
        mutate_json(&dir.join("evidence/source-freshness.json"), |doc| {
            let records = doc["records"].as_array_mut().unwrap();
            records[0]["classification"]["risk"] = json!("extreme");
            records[1]["classification"]["volatility"] = json!("high");
            records[1]["check_interval_days"] = json!(400);
        });
    });
    assert!(
        out.contains(
            "classification.risk and classification.volatility must be high, medium or low"
        ),
        "{out}"
    );
    assert!(
        out.contains("exceeds 90 allowed for its risk class"),
        "{out}"
    );
}

#[test]
fn evaluations_require_adversarial_scenarios_for_security_skills() {
    let out = validate_mutated("evaluations", |dir| {
        edit_jsonl(&dir.join("evaluations/scenarios.jsonl"), |row| {
            if row["skill"] == "llm-agent-security" && row["category"] == "adversarial" {
                row["category"] = json!("baseline");
            }
            if row["id"] == "accessibility-engineering-baseline" {
                row["category"] = json!("smoke");
            }
        });
    });
    assert!(
        out.contains("llm-agent-security: needs at least one adversarial scenario"),
        "{out}"
    );
    assert!(out.contains("unknown category smoke"), "{out}");
}

#[test]
fn quality_plan_derives_controls_from_the_profile() {
    let tmp = TempDir::new();
    let plan_path = tmp.path().join("plan.json");
    let output = e2(&[
        "quality-plan",
        "--profile",
        "intelligence/profiles/e2.json",
        "--output",
        plan_path.to_str().unwrap(),
    ]);
    assert_success(&output);
    let plan: Value = serde_json::from_str(&fs::read_to_string(&plan_path).unwrap()).unwrap();
    let ids = |group: &str| -> BTreeSet<String> {
        plan[group]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["id"].as_str().unwrap().to_string())
            .collect()
    };
    let required = ids("required");
    assert!(required.contains("formatting") && required.contains("fuzzing"));
    assert!(
        ids("omitted").contains("load-tests"),
        "E2 is not a networked service"
    );
    assert!(!required.contains("load-tests"));

    let bad = tmp.path().join("bad.json");
    fs::write(&bad, r#"{"languages": ["rust"], "traits": ["made_up"]}"#).unwrap();
    let output = e2(&["quality-plan", "--profile", bad.to_str().unwrap()]);
    assert!(!output.status.success());
    assert!(stdout(&output).contains("unknown traits"));
}
