#!/usr/bin/env python3
"""Validate evaluation scenario records and report skill coverage; does not invoke an agent."""
from pathlib import Path
import json, sys
ROOT=Path(__file__).resolve().parents[1]
path=ROOT/"evaluations/scenarios.jsonl"
required={"id","skill","category","difficulty","context","task","expected_properties","hard_gates","evaluation_dimensions","expected_artifacts"}
rows=[]; errors=[]; ids=set()
for n,line in enumerate(path.read_text(encoding="utf-8").splitlines(),1):
    if not line.strip(): continue
    try: row=json.loads(line)
    except json.JSONDecodeError as e: errors.append(f"line {n}: invalid JSON: {e}"); continue
    missing=required-row.keys()
    if missing: errors.append(f"line {n}: missing fields {sorted(missing)}"); continue
    if row["id"] in ids: errors.append(f"line {n}: duplicate id {row['id']}")
    ids.add(row["id"])
    for key in ("expected_properties","hard_gates","evaluation_dimensions","expected_artifacts"):
        if not isinstance(row[key],list) or not row[key]: errors.append(f"line {n}: {key} must be a non-empty array")
    rows.append(row)
skills={p.parent.name for p in (ROOT/"skills").glob("*/SKILL.md")}
unknown=sorted({r.get("skill") for r in rows}-skills)
missing=sorted(skills-{r.get("skill") for r in rows})
if unknown: errors.append("unknown skills: "+", ".join(unknown))
if missing: errors.append("skills without scenarios: "+", ".join(missing))
for skill in sorted(skills):
    kinds={r["category"] for r in rows if r["skill"]==skill}
    if kinds!={"baseline","edge-case","tradeoff"}: errors.append(f"{skill}: expected baseline, edge-case and tradeoff scenarios; got {sorted(kinds)}")
print("Evaluation scenario inventory (scenario validation only; no agent execution)")
covered = len(skills - set(missing))
print(f"Scenarios: {len(rows)} | Skills covered: {covered}/{len(skills)}")
print(f"Categories: {', '.join(sorted({r.get('category','?') for r in rows}))}")
if errors:
    for e in errors: print("ERROR:",e)
    sys.exit(1)
print("PASS: scenario structure, uniqueness and skill/category coverage are valid")
print("NOTE: this validates the evaluation set; it does not score agent outputs or prove skill effectiveness.")
