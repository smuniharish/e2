#!/usr/bin/env python3
"""Validate jurisdiction starter packs without making legal applicability claims."""
from pathlib import Path
import json,sys
ROOT=Path(__file__).resolve().parents[1]
errors=[]
for path in sorted((ROOT/'jurisdiction').glob('*.json')):
 try: data=json.loads(path.read_text(encoding='utf-8'))
 except Exception as exc: errors.append(f'{path.name}: invalid JSON: {exc}'); continue
 if data.get('status')!='starter_reference_not_legal_advice': errors.append(f'{path.name}: invalid status')
 if len(data.get('primary_source_portals',[]))<3: errors.append(f'{path.name}: too few official discovery portals')
 for item in data.get('primary_source_portals',[]):
  if not item.get('url','').startswith('https://'): errors.append(f'{path.name}: non-HTTPS or missing URL')
 for key in ('mandatory_intake','workflow','approval_boundary','caveat'):
  if not data.get(key): errors.append(f'{path.name}: missing {key}')
print(f'Jurisdiction starter packs: {len(list((ROOT/"jurisdiction").glob("*.json")))}')
if errors:
 for e in errors: print('ERROR:',e)
 print(f'FAIL: {len(errors)} error(s)'); sys.exit(1)
print('PASS: jurisdiction pack structure and official portal URL metadata are valid')
print('NOTE: URL metadata validation is not legal research or applicability review.')
