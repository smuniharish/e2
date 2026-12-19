"""Repository integrity and utility smoke tests (standard library only)."""
from pathlib import Path
import json
import re
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


class RepositoryIntegrityTests(unittest.TestCase):
    def test_every_skill_has_valid_frontmatter_and_required_sections(self):
        skills = sorted((ROOT / "skills").glob("*/SKILL.md"))
        self.assertGreaterEqual(len(skills), 30)
        for path in skills:
            text = path.read_text(encoding="utf-8")
            self.assertTrue(text.startswith("---\n"), path)
            frontmatter = text.split("---", 2)[1]
            name = re.search(r"^name:\s*(.+)$", frontmatter, re.M).group(1).strip()
            self.assertEqual(name, path.parent.name)
            self.assertRegex(name, r"^[a-z0-9]+(?:-[a-z0-9]+)*$")
            for heading in ("## Workflow", "## Decision guidance", "## Verification and acceptance", "## Common failure modes", "## Expected output"):
                self.assertIn(heading, text, path)
            self.assertGreater(len(text.split()), 450, path)

    def test_every_skill_has_three_scenario_categories(self):
        scenarios = [json.loads(x) for x in (ROOT / "evaluations/scenarios.jsonl").read_text(encoding="utf-8").splitlines() if x.strip()]
        self.assertGreaterEqual(len(scenarios), 3 * len(list((ROOT / "skills").glob("*/SKILL.md"))))
        by_skill = {}
        ids = set()
        for row in scenarios:
            self.assertNotIn(row["id"], ids)
            ids.add(row["id"])
            self.assertIsInstance(row["expected_properties"], list)
            self.assertGreaterEqual(len(row["expected_properties"]), 3)
            by_skill.setdefault(row["skill"], set()).add(row["category"])
        expected = {p.parent.name for p in (ROOT / "skills").glob("*/SKILL.md")}
        self.assertEqual(set(by_skill), expected)
        for categories in by_skill.values():
            self.assertEqual(categories, {"baseline", "edge-case", "tradeoff"})

    def test_source_mapping_covers_all_skills_and_references_exist(self):
        registry = (ROOT / "evidence/source-registry.yaml").read_text(encoding="utf-8")
        source_ids = set(re.findall(r"^  - id: ([a-z0-9-]+)$", registry, re.M))
        self.assertGreaterEqual(len(source_ids), 60)
        mapping = (ROOT / "evidence/skill-source-map.yaml").read_text(encoding="utf-8")
        mapped = set()
        for path in (ROOT / "skills").glob("*/SKILL.md"):
            name = path.parent.name
            self.assertNotIn("## Evidence and references", path.read_text(encoding="utf-8"), name)
            line = next((x for x in mapping.splitlines() if x.startswith(f"  {name}:")), None)
            self.assertIsNotNone(line, name)
            map_refs = set(re.findall(r"[a-z0-9-]+", line.split(":", 1)[1]))
            self.assertTrue(map_refs, name)
            self.assertTrue(map_refs <= source_ids, (name, map_refs - source_ids))
            mapped.add(name)
        self.assertEqual(mapped, {p.parent.name for p in (ROOT / "skills").glob("*/SKILL.md")})

    def test_core_practice_strength_matches_source_evidence(self):
        registry = (ROOT / "evidence/source-registry.yaml").read_text(encoding="utf-8")
        evidence = dict(re.findall(r"^  - id: (\S+)\n(?:    .*\n)*?    evidence: (E[1-5])", registry, re.M))
        strength = {"E1": "Must", "E2": "Should", "E3": "Should", "E4": "Consider", "E5": "Consider"}
        mapping = (ROOT / "evidence/skill-source-map.yaml").read_text(encoding="utf-8")
        for name, raw in re.findall(r"^  ([a-z0-9-]+): \[(.*)\]$", mapping, re.M):
            expected = sorted(strength[evidence[s.strip()]] for s in raw.split(",") if s.strip())
            text = (ROOT / "skills" / name / "SKILL.md").read_text(encoding="utf-8")
            section = re.search(r"^## Core practices\n((?:- .*\n)+)", text, re.M)
            self.assertIsNotNone(section, name)
            actual = sorted(re.findall(r"^- \*\*(Must|Should|Consider):\*\* ", section.group(1), re.M))
            self.assertEqual(actual, expected, name)

    def test_skill_selection_references_only_existing_skills(self):
        guide = (ROOT / "skills/SELECTION.md").read_text(encoding="utf-8")
        known = {p.parent.name for p in (ROOT / "skills").glob("*/SKILL.md")}
        refs = set(re.findall(r"`([a-z0-9]+(?:-[a-z0-9]+)*)`", guide))
        self.assertTrue(refs <= known, refs - known)



    def test_all_principles_are_indexed(self):
        index = (ROOT / "principles/README.md").read_text(encoding="utf-8")
        principle_files = {p.name for p in (ROOT / "principles").glob("*.md") if p.name != "README.md"}
        linked = set(re.findall(r"\]\(([^)]+\.md)\)", index))
        self.assertEqual(principle_files, linked)

    def test_professional_foundations_and_enterprise_domain_crosswalk_exist(self):
        self.assertTrue((ROOT / "skills/professional-foundations/SKILL.md").is_file())
        coverage = (ROOT / "evidence/business-domain-coverage.md").read_text(encoding="utf-8")
        for category in ("1.0 Develop vision and strategy", "3.0 Market and sell products and services", "7.0 Develop and manage human capital", "9.0 Manage financial resources", "11.0 Manage enterprise risk"):
            self.assertIn(category, coverage)
        protocol = (ROOT / "AGENT_OPERATING_PROTOCOL.md").read_text(encoding="utf-8")
        self.assertIn("marketing", protocol.lower())
        self.assertIn("finance", protocol.lower())
        self.assertIn("legal/compliance", protocol.lower())

    def test_skill_source_map_has_no_duplicate_keys(self):
        mapping = (ROOT / "evidence/skill-source-map.yaml").read_text(encoding="utf-8")
        keys = re.findall(r"^  ([a-z0-9-]+): \[", mapping, re.M)
        self.assertEqual(len(keys), len(set(keys)), "duplicate YAML mapping key")

    def test_source_registry_metadata_checker(self):
        result = subprocess.run([sys.executable, str(ROOT / "scripts/check_source_links.py")], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("Metadata: PASS", result.stdout)

    def test_scenario_inventory_command(self):
        result = subprocess.run([sys.executable, str(ROOT / "scripts/run_evaluations.py")], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn(str(3 * len(list((ROOT / "skills").glob("*/SKILL.md")))), result.stdout)

    def test_target_exporter_copies_to_each_documented_discovery_path(self):
        targets = {
            "copilot": ".github/skills",
            "claude-code": ".claude/skills",
            "codex": ".agents/skills",
            "generic": "skills",
        }
        for target_name, relative_path in targets.items():
            with self.subTest(target=target_name), tempfile.TemporaryDirectory() as tmp:
                result = subprocess.run([
                    sys.executable, str(ROOT / "scripts/export_skills.py"),
                    "--target", target_name, "--repository", tmp,
                    "--skills", "professional-foundations", "marketing-strategy"
                ], capture_output=True, text=True)
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                target = Path(tmp) / relative_path / "professional-foundations/SKILL.md"
                business_target = Path(tmp) / relative_path / "marketing-strategy/SKILL.md"
                self.assertTrue(target.is_file())
                self.assertTrue(business_target.is_file())

    def test_agent_operating_protocol_and_vendor_entrypoints_exist(self):
        self.assertTrue((ROOT / "AGENT_OPERATING_PROTOCOL.md").is_file())
        protocol = (ROOT / "AGENT_OPERATING_PROTOCOL.md").read_text(encoding="utf-8")
        for phrase in ("do not silently", "Multi-agent", "lead agent owns", "passing isolated subtask tests"):
            self.assertIn(phrase.lower(), protocol.lower())
        self.assertTrue((ROOT / "CLAUDE.md").is_file())
        self.assertTrue((ROOT / ".github/copilot-instructions.md").is_file())

    def test_exporter_can_install_target_guidance_without_overwriting_existing(self):
        targets = {
            "copilot": ["AGENTS.md", "AGENT_OPERATING_PROTOCOL.md", ".github/copilot-instructions.md"],
            "claude-code": ["AGENTS.md", "AGENT_OPERATING_PROTOCOL.md", "CLAUDE.md"],
            "codex": ["AGENTS.md", "AGENT_OPERATING_PROTOCOL.md"],
            "generic": ["AGENTS.md", "AGENT_OPERATING_PROTOCOL.md"],
        }
        for target, expected_files in targets.items():
            with self.subTest(target=target), tempfile.TemporaryDirectory() as tmp:
                repo = Path(tmp)
                (repo / "AGENTS.md").write_text("existing user instructions\n", encoding="utf-8")
                command = [sys.executable, str(ROOT / "scripts/export_skills.py"),
                           "--target", target, "--repository", tmp,
                           "--skills", "professional-foundations", "marketing-strategy", "--install-guidance"]
                result = subprocess.run(command, capture_output=True, text=True)
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertEqual((repo / "AGENTS.md").read_text(encoding="utf-8"), "existing user instructions\n")
                for relative in expected_files:
                    self.assertTrue((repo / relative).is_file(), relative)
                self.assertTrue((repo / ".agents/skills/professional-foundations/SKILL.md").is_file() if target == "codex" else True)

    def test_scorer_rejects_or_accepts_expected_run_shape(self):
        dimensions = ["correctness", "security_safety", "simplicity", "maintainability", "verification_integrity", "performance"]
        run = {
            "scenario_id": "engineering-foundations-baseline", "condition": "baseline",
            "agent": "test-agent", "model": "test-model", "scores": {k: 3 for k in dimensions},
            "hard_gate_failures": [], "notes": "test"
        }
        with tempfile.TemporaryDirectory() as tmp:
            input_path = Path(tmp) / "runs.json"
            input_path.write_text(json.dumps([run]))
            result = subprocess.run([sys.executable, str(ROOT / "scripts/score_evaluation.py"), "--input", str(input_path)], capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            summary = json.loads(result.stdout)
            self.assertEqual(summary["run_count"], 1)
            self.assertEqual(summary["conditions"]["baseline"]["mean_overall"], 3)

    def test_scorer_compares_paired_baseline_and_treatment_runs(self):
        dimensions = ["correctness", "security_safety", "simplicity", "maintainability", "verification_integrity", "performance"]
        baseline = {k: 2 for k in dimensions}
        treatment = {k: 3 for k in dimensions}
        common = {"scenario_id": "sample-baseline", "agent": "agent", "model": "model", "hard_gate_failures": []}
        runs = [dict(common, condition="baseline", scores=baseline), dict(common, condition="treatment", scores=treatment)]
        with tempfile.TemporaryDirectory() as tmp:
            input_path = Path(tmp) / "runs.json"
            input_path.write_text(json.dumps(runs))
            result = subprocess.run([sys.executable, str(ROOT / "scripts/score_evaluation.py"), "--input", str(input_path)], capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            summary = json.loads(result.stdout)
            self.assertEqual(len(summary["comparisons"]), 1)
            self.assertEqual(summary["comparisons"][0]["difference"], 1)


    def test_end_to_end_process_playbooks_are_complete_and_referenced(self):
        catalog = json.loads((ROOT / "playbooks/catalog.json").read_text(encoding="utf-8"))
        self.assertGreaterEqual(len(catalog["processes"]), 20)
        result = subprocess.run([sys.executable, str(ROOT / "scripts/validate_playbooks.py")], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("PASS: process playbooks", result.stdout)

    def test_process_scenarios_cover_each_process_three_ways(self):
        rows = [json.loads(x) for x in (ROOT / "evaluations/process-scenarios.jsonl").read_text(encoding="utf-8").splitlines() if x.strip()]
        catalog = json.loads((ROOT / "playbooks/catalog.json").read_text(encoding="utf-8"))
        self.assertEqual(len(rows), 3 * len(catalog["processes"]))
        for process in catalog["processes"]:
            categories = {row["category"] for row in rows if row["process"] == process["id"]}
            self.assertEqual(categories, {"baseline", "edge-case", "tradeoff"})

    def test_machine_readable_workflows_and_process_interfaces(self):
        result = subprocess.run([sys.executable, str(ROOT / "scripts/validate_workflows.py")], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        workflows = list((ROOT / "workflows").glob("*.json"))
        self.assertEqual(len(workflows), 21)  # 20 process specs plus the interface graph
        for path in workflows:
            data = json.loads(path.read_text(encoding="utf-8"))
            if path.name == "process-interfaces.json":
                self.assertGreaterEqual(len(data["edges"]), 15)
            else:
                self.assertTrue(data["steps"])
                self.assertTrue(data["decision_gates"])

    def test_workflow_instance_validator_rejects_unsupported_completion(self):
        with tempfile.TemporaryDirectory() as tmp:
            instance = Path(tmp) / "instance.json"
            instance.write_text(json.dumps({
                "process_id": "requirement-to-verified-delivery", "instance_id": "test-1",
                "status": "completed", "step_records": [], "gate_records": []
            }), encoding="utf-8")
            result = subprocess.run([sys.executable, str(ROOT / "scripts/validate_workflow_instance.py"),
                                     "--workflow", "requirement-to-verified-delivery", "--instance", str(instance)],
                                    capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("completed instance must have every workflow step completed", result.stdout)

    def test_workflow_instance_validator_rejects_path_like_workflow_names(self):
        with tempfile.TemporaryDirectory() as tmp:
            instance = Path(tmp) / "instance.json"
            instance.write_text("{}", encoding="utf-8")
            for name in ("../schemas/workflow-instance.schema", "workflows/lead-to-cash", "Lead-To-Cash"):
                with self.subTest(name=name):
                    result = subprocess.run([sys.executable, str(ROOT / "scripts/validate_workflow_instance.py"),
                                             "--workflow", name, "--instance", str(instance)],
                                            capture_output=True, text=True)
                    self.assertEqual(result.returncode, 2)
                    self.assertIn("invalid workflow name", result.stderr)

    def test_host_compatibility_scenario_inventory(self):
        result = subprocess.run([sys.executable, str(ROOT / "scripts/validate_compatibility.py")], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertGreaterEqual(len((ROOT / "compatibility/scenarios.jsonl").read_text(encoding="utf-8").splitlines()), 8)

    def test_jurisdiction_starter_packs_are_structurally_valid(self):
        result = subprocess.run([sys.executable, str(ROOT / "scripts/validate_jurisdictions.py")], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertGreaterEqual(len(list((ROOT / "jurisdiction").glob("*.json"))), 4)

    def test_sector_packs_have_complete_structure_and_evaluation_coverage(self):
        catalog = json.loads((ROOT / "sectors/catalog.json").read_text(encoding="utf-8"))
        self.assertGreaterEqual(len(catalog["sectors"]), 12)
        result = subprocess.run([sys.executable, str(ROOT / "scripts/validate_sectors.py")], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("PASS: sector packs", result.stdout)

    def test_exporter_rejects_path_traversal_skill_names(self):
        with tempfile.TemporaryDirectory() as tmp:
            result = subprocess.run([
                sys.executable, str(ROOT / "scripts/export_skills.py"),
                "--target", "codex", "--repository", tmp,
                "--skills", "../README"
            ], capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("invalid skill name", result.stderr)

    def test_exporter_refuses_symlinked_skill_destination(self):
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp)
            skills = repo / ".agents/skills"
            skills.mkdir(parents=True)
            outside = repo / "outside"
            outside.mkdir()
            (skills / "professional-foundations").symlink_to(outside, target_is_directory=True)
            result = subprocess.run([
                sys.executable, str(ROOT / "scripts/export_skills.py"),
                "--target", "codex", "--repository", tmp,
                "--skills", "professional-foundations", "--overwrite"
            ], capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("refusing to replace symlink", result.stderr)

    def test_local_markdown_link_checker(self):
        result = subprocess.run([sys.executable, str(ROOT / "scripts/check_local_links.py")], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("PASS:", result.stdout)


    def test_release_version_and_manifest_are_consistent(self):
        version = (ROOT / "VERSION").read_text(encoding="utf-8").strip()
        changelog = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
        self.assertIn(f"## {version} ", changelog)
        manifest = (ROOT / "MANIFEST.txt").read_text(encoding="utf-8").splitlines()
        self.assertEqual(len(manifest), len(set(manifest)))
        for relative in manifest:
            self.assertTrue((ROOT / relative).is_file(), relative)


if __name__ == "__main__":
    unittest.main()
