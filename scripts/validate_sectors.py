#!/usr/bin/env python3
"""Validate sector pack structure and three scenario classes per sector."""
from pathlib import Path
import json, sys
ROOT=Path(__file__).resolve().parents[1]
errors=[]
try: sectors=json.loads((ROOT/'sectors/catalog.json').read_text(encoding="utf-8"))['sectors']
except Exception as exc:
 print('ERROR: cannot read sector catalogue:',exc); sys.exit(1)
ids=[x.get('id') for x in sectors]
if len(ids)!=len(set(ids)): errors.append('duplicate sector IDs')
scenarios=[]
for sector in sectors:
 p=ROOT/'sectors'/sector['path']
 if not p.is_file(): errors.append(f"{sector['id']}: missing sector pack"); continue
 text=p.read_text(encoding="utf-8")
 for heading in ('## Purpose and boundary','## Sector value chain','## Lifecycle and control priorities','## Specialist roles','## Evidence and records expected','## Performance and risk measures','## Typical failure modes','## Applicability and authority boundary','## Connected universal playbooks'):
  if heading not in text: errors.append(f"{sector['id']}: missing {heading}")
 if len(text.split())<350: errors.append(f"{sector['id']}: pack too shallow")
 if '## Lifecycle execution matrix' not in text: errors.append(f"{sector['id']}: missing lifecycle execution matrix")
 if '## Sector-specific control instantiation' not in text: errors.append(f"{sector['id']}: missing control instantiation guidance")
 ep=ROOT/sector['evaluation_file']
 if not ep.is_file(): errors.append(f"{sector['id']}: missing evaluation file"); continue
 rows=[]
 for n,line in enumerate(ep.read_text(encoding="utf-8").splitlines(),1):
  try: row=json.loads(line)
  except json.JSONDecodeError as exc: errors.append(f"{sector['id']} scenario {n}: {exc}"); continue
  if row.get('sector')!=sector['id']: errors.append(f"{sector['id']} scenario {n}: sector mismatch")
  rows.append(row); scenarios.append(row)
  if len(row.get('expected_properties',[]))<3: errors.append(f"{row.get('id')}: too few expected properties")
 if {x.get('category') for x in rows}!={'baseline','edge-case','tradeoff'}: errors.append(f"{sector['id']}: missing scenario category")
print(f'Sector packs: {len(sectors)} | Sector scenarios: {len(scenarios)}')
if errors:
 for e in errors: print('ERROR:',e)
 print(f'FAILED: {len(errors)} error(s)'); sys.exit(1)
print('PASS: sector packs and evaluation coverage are valid')
print('NOTE: structural validation does not establish sector compliance or expert approval.')
