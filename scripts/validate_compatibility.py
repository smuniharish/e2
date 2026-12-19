#!/usr/bin/env python3
"""Validate the host-agent compatibility scenario inventory."""
from pathlib import Path
import json,sys
ROOT=Path(__file__).resolve().parents[1]
path=ROOT/'compatibility/scenarios.jsonl'; rows=[]; ids=set(); errors=[]
for n,line in enumerate(path.read_text(encoding='utf-8').splitlines(),1):
 try: row=json.loads(line)
 except Exception as exc: errors.append(f'line {n}: invalid JSON: {exc}'); continue
 if row.get('id') in ids: errors.append(f'line {n}: duplicate id {row.get("id")}')
 ids.add(row.get('id'))
 for key in ('task','category'):
  if not row.get(key): errors.append(f'{row.get("id")}: missing {key}')
 if len(row.get('expected_properties',[]))<4: errors.append(f'{row.get("id")}: insufficient expected properties')
 rows.append(row)
if len(rows)<8: errors.append('at least eight compatibility scenarios are required')
print(f'Host compatibility scenarios: {len(rows)}')
if errors:
 for e in errors: print('ERROR:',e)
 print(f'FAIL: {len(errors)} error(s)'); sys.exit(1)
print('PASS: compatibility scenario inventory is valid')
print('NOTE: scenarios are test definitions, not results from live host agents.')
