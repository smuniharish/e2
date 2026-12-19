#!/usr/bin/env python3
"""Validate machine-readable process workflows and cross-process handoff graph."""
from pathlib import Path
import json, re, sys
ROOT = Path(__file__).resolve().parents[1]
errors=[]
def err(message): errors.append(message)
catalog=json.loads((ROOT/'playbooks/catalog.json').read_text(encoding='utf-8'))
known={p['id']:p for p in catalog.get('processes',[])}
skills={p.parent.name for p in (ROOT/'skills').glob('*/SKILL.md')}
workflow_dir=ROOT/'workflows'
files=sorted(workflow_dir.glob('*.json'))
process_files=[p for p in files if p.name not in {'process-interfaces.json'}]
if len(process_files)!=len(known): err(f'expected {len(known)} process workflow specs, found {len(process_files)}')
for path in process_files:
 try: spec=json.loads(path.read_text(encoding='utf-8'))
 except Exception as exc: err(f'{path.name}: invalid JSON: {exc}'); continue
 pid=spec.get('process_id')
 if pid not in known: err(f'{path.name}: unknown process_id {pid}'); continue
 if path.stem!=pid: err(f'{path.name}: filename/process_id mismatch')
 if spec.get('specialist_skills')!=known[pid].get('skills'): err(f'{pid}: skill bundle differs from canonical catalogue')
 if set(spec.get('specialist_skills',[]))-skills: err(f'{pid}: unknown skills')
 steps=spec.get('steps',[])
 if not steps: err(f'{pid}: no workflow steps')
 if [s.get('step') for s in steps]!=list(range(1,len(steps)+1)): err(f'{pid}: steps must be contiguous and ordered')
 if not spec.get('required_inputs') or not spec.get('decision_gates') or not spec.get('expected_artifacts') or not spec.get('roles'): err(f'{pid}: missing inputs, roles, gates or artifacts')
 if not spec.get('agent_permissions',{}).get('must_not'): err(f'{pid}: missing agent prohibitions')
try:
 graph=json.loads((workflow_dir/'process-interfaces.json').read_text(encoding='utf-8'))
 seen=set()
 for edge in graph.get('edges',[]):
  a,b=edge.get('from'),edge.get('to')
  if a not in known or b not in known: err(f'interface references unknown process: {a} -> {b}')
  if a==b: err(f'self handoff not allowed: {a}')
  if (a,b) in seen: err(f'duplicate interface: {a} -> {b}')
  seen.add((a,b))
  if len(edge.get('required_contract',[]))<5: err(f'incomplete handoff contract: {a} -> {b}')
except Exception as exc: err(f'cannot load process interface graph: {exc}')
print(f'Process workflow specs: {len(process_files)} | Interfaces: {len(graph.get("edges",[])) if "graph" in locals() else 0}')
if errors:
 for item in errors: print('ERROR:',item)
 print(f'FAIL: {len(errors)} error(s)'); sys.exit(1)
print('PASS: workflow specs, skill references, ordered steps and handoff contracts are valid')
print('NOTE: this validates workflow definitions, not external execution or business outcomes.')
