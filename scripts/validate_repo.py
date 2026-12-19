#!/usr/bin/env python3
"""Standard-library repository structure and skill metadata validator."""
from pathlib import Path
import json, re, sys

ROOT = Path(__file__).resolve().parents[1]
errors, warnings = [], []

def fail(msg): errors.append(msg)

def parse_frontmatter(path):
    text = path.read_text(encoding='utf-8')
    if not text.startswith('---\n'):
        fail(f'{path.relative_to(ROOT)}: missing YAML frontmatter')
        return None
    parts = text.split('---', 2)
    if len(parts) < 3:
        fail(f'{path.relative_to(ROOT)}: unterminated frontmatter')
        return None
    fields = {}
    for line in parts[1].splitlines():
        if not line.strip():
            continue
        if ':' not in line:
            fail(f'{path.relative_to(ROOT)}: invalid frontmatter line: {line}')
            continue
        key, value = line.split(':', 1)
        fields[key.strip()] = value.strip().strip('"\'')
    return fields

required_dirs = ['skills','principles','evidence','evaluations','templates','adapters','scripts','schemas']
for d in required_dirs:
    if not (ROOT/d).is_dir(): fail(f'missing directory: {d}')

skill_files = sorted((ROOT/'skills').glob('*/SKILL.md'))
if not skill_files: fail('no skills found')
seen = set()
for p in skill_files:
    fm = parse_frontmatter(p)
    if not fm: continue
    name = fm.get('name','')
    desc = fm.get('description','')
    if not re.fullmatch(r'[a-z0-9]+(?:-[a-z0-9]+)*', name):
        fail(f'{p.relative_to(ROOT)}: invalid skill name {name!r}')
    if name != p.parent.name:
        fail(f'{p.relative_to(ROOT)}: frontmatter name does not match directory')
    if name in seen: fail(f'duplicate skill name: {name}')
    seen.add(name)
    if len(desc) < 20: fail(f'{p.relative_to(ROOT)}: description too short')
    if len(desc) > 1024: fail(f'{p.relative_to(ROOT)}: description exceeds 1024 characters')
    if len(name) > 64: fail(f'{p.relative_to(ROOT)}: skill name exceeds 64 characters')
    body = p.read_text(encoding='utf-8')
    for heading in ['## Workflow','## Decision guidance','## Verification','## Common failure modes','## Expected output']:
        if heading not in body: fail(f'{p.relative_to(ROOT)}: missing {heading}')
    if len(body) < 2500: warnings.append(f'{p.relative_to(ROOT)}: skill may be too shallow; review operational depth')
    if 'TODO' in body or 'PLACEHOLDER' in body: warnings.append(f'{p.relative_to(ROOT)}: contains TODO/PLACEHOLDER text')
    if len(re.findall(r'^\d+\. ', body, re.M)) < 5: fail(f'{p.relative_to(ROOT)}: workflow has fewer than five ordered steps')

scenario_file = ROOT/'evaluations/scenarios.jsonl'
scenario_ids = set()
if scenario_file.exists():
    for n, line in enumerate(scenario_file.read_text(encoding='utf-8').splitlines(), 1):
        if not line.strip(): continue
        try: obj = json.loads(line)
        except json.JSONDecodeError as e:
            fail(f'scenarios.jsonl:{n}: invalid JSON: {e}')
            continue
        required = {'id','skill','context','task','expected_properties','evaluation_dimensions'}
        missing = required - obj.keys()
        if missing: fail(f'scenarios.jsonl:{n}: missing fields {sorted(missing)}')
        if obj.get('id') in scenario_ids: fail(f'scenarios.jsonl:{n}: duplicate id {obj.get("id")}')
        scenario_ids.add(obj.get('id'))
        if obj.get('skill') not in seen: fail(f'scenarios.jsonl:{n}: unknown skill {obj.get("skill")}')

# Validate source IDs referenced by the skill-source map (simple YAML subset).
registry_path = ROOT/'evidence/source-registry.yaml'
map_path = ROOT/'evidence/skill-source-map.yaml'
source_id_list = re.findall(r'^  - id: ([a-z0-9-]+)$', registry_path.read_text(encoding='utf-8'), re.M) if registry_path.exists() else []
source_ids = set(source_id_list)
source_blocks = re.split(r'^  - id: ', registry_path.read_text(encoding='utf-8'), flags=re.M)[1:] if registry_path.exists() else []
for block in source_blocks:
    sid = block.splitlines()[0].strip()
    for field in ['title:', 'publisher:', 'type:', 'evidence:', 'url:', 'caveat:']:
        if not re.search(r'^    ' + re.escape(field), block, re.M): fail(f'source registry: {sid} missing {field[:-1]}')
    if not re.search(r'^    evidence: E[1-5]$', block, re.M): fail(f'source registry: {sid} has invalid evidence class')
    url_match = re.search(r'^    url: (https?://\S+)$', block, re.M)
    if not url_match: fail(f'source registry: {sid} has missing or invalid URL')
if len(source_id_list) != len(source_ids): fail('source registry contains duplicate source IDs')
if map_path.exists():
    mapped = set()
    mapping_keys = set()
    for line in map_path.read_text(encoding='utf-8').splitlines():
        m = re.match(r'^  ([a-z0-9-]+): \[(.*?)\]$', line)
        if m and m.group(1) in mapping_keys:
            fail(f'skill-source-map: duplicate mapping key {m.group(1)}')
            continue
        if m:
            mapping_keys.add(m.group(1))
        if not m: continue
        skill_name, raw_ids = m.groups()
        mapped.add(skill_name)
        for source_id in [x.strip() for x in raw_ids.split(',') if x.strip()]:
            if source_id not in source_ids: fail(f'skill-source-map: unknown source id {source_id} for {skill_name}')
    for skill_name in sorted(seen - mapped): fail(f'skill-source-map: missing mapping for {skill_name}')
    for skill_name in sorted(mapped - seen): fail(f'skill-source-map: mapping for unknown skill {skill_name}')
    for p in skill_files:
        skill_text = p.read_text(encoding='utf-8')
        if re.search(r'^## Evidence and references$', skill_text, re.M):
            fail(f'{p.parent.name}: keep source references in evidence/skill-source-map.yaml, not in the skill file')
        if not re.search(r'^## Core practices$', skill_text, re.M):
            fail(f'{p.parent.name}: missing ## Core practices section carrying the substance of its mapped sources')
        core = re.search(r'^## Core practices\n((?:.*\n)*?)(?=^## )', skill_text, re.M)
        if core:
            for bullet in [l for l in core.group(1).splitlines() if l.startswith('- ')]:
                if not re.match(r'^- \*\*(Must|Should|Consider):\*\* \S', bullet):
                    fail(f'{p.parent.name}: core practice must start with **Must:**, **Should:** or **Consider:**: {bullet[:60]}')
if seen - {json.loads(line).get('skill') for line in scenario_file.read_text(encoding='utf-8').splitlines() if line.strip() and line.lstrip().startswith('{')}:
    fail('one or more skills have no evaluation scenario')

selection_path = ROOT/'skills/SELECTION.md'
if selection_path.exists():
    selection_text = selection_path.read_text(encoding='utf-8')
    selection_refs = set(re.findall(r'`([a-z0-9]+(?:-[a-z0-9]+)*)`', selection_text))
    known_skill_refs = selection_refs
    for missing_skill in sorted(known_skill_refs - seen):
        fail(f'skill selection guide: references missing skill {missing_skill}')

for f in ['README.md','AGENTS.md','LICENSE','CONTRIBUTING.md','SECURITY.md','evidence/EVIDENCE_MODEL.md','evidence/source-registry.yaml','evidence/skill-source-map.yaml','evaluations/scenarios.jsonl','schemas/evaluation-scenario.schema.json']:
    if not (ROOT/f).is_file(): fail(f'missing required file: {f}')

print(f'Skills: {len(skill_files)}')
print(f'Evaluation scenarios: {len(scenario_ids)}')
print(f'Warnings: {len(warnings)}')
for w in warnings: print('WARN:', w)
for e in errors: print('ERROR:', e)
if errors:
    print(f'FAILED: {len(errors)} error(s)')
    sys.exit(1)
print('PASS: repository structure and skill metadata are valid')
