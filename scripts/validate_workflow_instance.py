#!/usr/bin/env python3
"""Validate a recorded workflow execution against its process definition."""
import argparse, json, re, sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
def main():
 p=argparse.ArgumentParser(description=__doc__); p.add_argument('--workflow',required=True); p.add_argument('--instance',required=True); a=p.parse_args()
 # Same name rule as export_skills.py: rejects separators and '..' so the path stays inside workflows/.
 if not re.fullmatch(r'[a-z0-9]+(?:-[a-z0-9]+)*',a.workflow): p.error(f'invalid workflow name: {a.workflow!r}')
 workflow_path=ROOT/'workflows'/f'{a.workflow}.json'
 if not workflow_path.is_file(): p.error(f'unknown workflow: {a.workflow}')
 workflow=json.loads(workflow_path.read_text(encoding='utf-8'))
 instance=json.loads(Path(a.instance).read_text(encoding='utf-8')); errors=[]
 if instance.get('process_id')!=workflow['process_id']: errors.append('process_id does not match workflow')
 if not instance.get('instance_id'): errors.append('instance_id is required')
 if instance.get('status') not in {'not_started','in_progress','blocked','completed','cancelled'}: errors.append('invalid status')
 step_map={x['step']:x for x in workflow['steps']}; seen=[]
 for row in instance.get('step_records',[]):
  n=row.get('step')
  if n not in step_map: errors.append(f'unknown step: {n}'); continue
  if n in seen: errors.append(f'duplicate step record: {n}')
  seen.append(n)
  if row.get('status') not in {'pending','in_progress','completed','blocked','skipped'}: errors.append(f'step {n}: invalid status')
  if row.get('status')=='completed' and (not row.get('owner') or not row.get('evidence')): errors.append(f'step {n}: completed step requires owner and evidence')
 if seen and seen!=sorted(seen): errors.append('step records must be ordered')
 completed=[x.get('step') for x in instance.get('step_records',[]) if x.get('status')=='completed']
 if completed and completed!=list(range(1,max(completed)+1)): errors.append('cannot complete a later step while an earlier step is incomplete')
 gates={g['gate'] for g in workflow['decision_gates']}; recorded=set()
 for row in instance.get('gate_records',[]):
  name=row.get('gate')
  if name not in gates: errors.append(f'unknown gate: {name}'); continue
  if name in recorded: errors.append(f'duplicate gate record: {name}')
  recorded.add(name)
  if row.get('decision') not in {'approved','rejected','deferred','not_applicable'}: errors.append(f'{name}: invalid decision')
  if row.get('decision')=='approved' and not all(row.get(k) for k in ('approver','evidence','decided_at')): errors.append(f'{name}: approval requires approver, evidence and decided_at')
 if instance.get('status')=='completed':
  if set(completed)!=set(step_map): errors.append('completed instance must have every workflow step completed')
  missing=gates-recorded
  if missing: errors.append(f'completed instance missing gate records: {sorted(missing)}')
  if any(x.get('decision') in {'rejected','deferred'} for x in instance.get('gate_records',[])): errors.append('cannot mark completed with rejected/deferred gate')
 if errors:
  print('FAIL'); [print('ERROR:',x) for x in errors]; return 1
 print(f'PASS: {instance.get("instance_id")} ({instance.get("status")}) conforms to {a.workflow}')
 print('NOTE: structural validation does not prove evidence authenticity, approval authority or outcome quality.')
 return 0
if __name__=='__main__': sys.exit(main())
