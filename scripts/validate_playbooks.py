#!/usr/bin/env python3
"""Validate end-to-end playbook catalogue, cross-references and scenarios."""
from pathlib import Path
import json, re, sys
ROOT = Path(__file__).resolve().parents[1]
errors = []
def error(message): errors.append(message)
try:
    catalog = json.loads((ROOT / 'playbooks/catalog.json').read_text(encoding='utf-8'))
except Exception as exc:
    print(f'ERROR: cannot load process catalogue: {exc}')
    sys.exit(1)
processes = catalog.get('processes', [])
ids = [p.get('id') for p in processes]
if len(ids) != len(set(ids)): error('duplicate process IDs')
known_skills = {p.parent.name for p in (ROOT/'skills').glob('*/SKILL.md')}
for process in processes:
    pid = process.get('id', '<missing>')
    path = ROOT/'playbooks'/f'{pid}.md'
    if not path.is_file():
        error(f'{pid}: missing playbook file')
        continue
    body = path.read_text(encoding='utf-8')
    for heading in ('## Trigger and intended outcome','## Accountable roles','## Required context','## End-to-end workflow','## Decision gates and human approvals','## Specialist skills to load','## Required artifacts','## Measures and review cadence','## Common failure modes','## Agent and automation boundaries','## Completion report'):
        if heading not in body: error(f'{pid}: missing {heading}')
    if len(body.split()) < 450: error(f'{pid}: playbook is too shallow')
    refs = set(re.findall(r'^- `([a-z0-9-]+)`$', body, re.M))
    if refs - known_skills: error(f'{pid}: unknown skill references {sorted(refs-known_skills)}')
    if sorted(refs) != sorted(process.get('skills', [])): error(f'{pid}: catalogue skills differ from playbook')
for p in processes:
    if not p.get('artifacts') or not p.get('metrics') or not p.get('skills'):
        error(f"{p.get('id')}: missing skill/artifact/metric catalogue entries")
scenario_path = ROOT/'evaluations/process-scenarios.jsonl'
scenarios=[]; scenario_ids=set()
if not scenario_path.is_file(): error('missing process-scenarios.jsonl')
else:
    for line_no,line in enumerate(scenario_path.read_text(encoding='utf-8').splitlines(),1):
        try: row=json.loads(line)
        except json.JSONDecodeError as exc:
            error(f'process scenario line {line_no}: {exc}'); continue
        if row.get('id') in scenario_ids: error(f"duplicate process scenario ID: {row.get('id')}")
        scenario_ids.add(row.get('id'))
        if row.get('process') not in ids: error(f"scenario {row.get('id')}: unknown process")
        if row.get('category') not in {'baseline','edge-case','tradeoff'}: error(f"scenario {row.get('id')}: invalid category")
        if len(row.get('expected_properties', [])) < 3: error(f"scenario {row.get('id')}: insufficient expected properties")
        scenarios.append(row)
for pid in ids:
    categories={r.get('category') for r in scenarios if r.get('process')==pid}
    if categories != {'baseline','edge-case','tradeoff'}: error(f'{pid}: missing process scenario categories {sorted(categories)}')
print(f'Process playbooks: {len(processes)} | Process scenarios: {len(scenarios)}')
print(f'Role cards: {len(re.findall(r"^## ", (ROOT/"playbooks/ROLE_CARDS.md").read_text(encoding="utf-8"), re.M))}')
if errors:
    for item in errors: print('ERROR:', item)
    print(f'FAILED: {len(errors)} error(s)')
    sys.exit(1)
print('PASS: process playbooks, skill references, catalogue and scenario coverage are valid')
print('NOTE: this validates the authored inventory, not real process performance or agent outcomes.')
