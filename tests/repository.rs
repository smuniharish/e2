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
    pattern
        .captures_iter(&read("evidence/skill-source-map.yaml"))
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
    let expected: BTreeSet<String> = CATEGORIES.iter().map(|c| c.to_string()).collect();
    for categories in by_skill.values() {
        assert_eq!(categories, &expected);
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
    let files: BTreeSet<String> = fs::read_dir(root().join("principles"))
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".md") && n != "README.md")
        .collect();
    let linked: BTreeSet<String> = Regex::new(r"\]\(([^)]+\.md)\)")
        .unwrap()
        .captures_iter(&read("principles/README.md"))
        .map(|c| c[1].to_string())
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
    let keys: Vec<String> = Regex::new(r"(?m)^  ([a-z0-9-]+): \[")
        .unwrap()
        .captures_iter(&read("evidence/skill-source-map.yaml"))
        .map(|c| c[1].to_string())
        .collect();
    let unique: HashSet<&String> = keys.iter().collect();
    assert_eq!(keys.len(), unique.len(), "duplicate YAML mapping key");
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
    assert!(stdout(&output).contains(&(3 * skill_names().len()).to_string()));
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
    let skills = tmp.path().join(".agents/skills");
    fs::create_dir_all(&skills).unwrap();
    let outside = tmp.path().join("outside");
    fs::create_dir_all(&outside).unwrap();
    let link = skills.join("professional-foundations");
    #[cfg(unix)]
    let created = std::os::unix::fs::symlink(&outside, &link);
    #[cfg(windows)]
    let created = std::os::windows::fs::symlink_dir(&outside, &link);
    if created.is_err() {
        eprintln!("skipping: this account cannot create directory symlinks");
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
