#!/usr/bin/env python3
"""Regenerate structured workflow specs from the canonical process catalogue/playbooks."""
from pathlib import Path
import json,re
ROOT=Path(__file__).resolve().parents[1]
catalog=json.loads((ROOT/'playbooks/catalog.json').read_text(encoding='utf-8'))
def section(body, heading):
 m=re.search(r'^'+re.escape(heading)+r'\n(.*?)(?=\n## |\Z)',body,re.M|re.S)
 return m.group(1) if m else ''
def bullets(body):
 out=[]
 for line in body.splitlines():
  m=re.match(r'\s*-\s*\*\*(.+?):\*\*\s*(.+)',line)
  if m: out.append({'role':m.group(1).strip(),'accountability':m.group(2).strip()})
 return out
for p in catalog['processes']:
 pid=p['id']; body=(ROOT/'playbooks'/f'{pid}.md').read_text(encoding='utf-8')
 steps=[]
 for line in section(body,'## End-to-end workflow').splitlines():
  m=re.match(r'\s*(\d+)\.\s+(.+)',line)
  if m: steps.append({'step':int(m.group(1)),'activity':m.group(2).strip(),'completion_criteria':'Activity completed; output and evidence reference recorded; exceptions documented.'})
 gates=[]
 for line in section(body,'## Decision gates and human approvals').splitlines():
  m=re.match(r'\s*-\s*\*\*(.+?):\*\*\s*(.+)',line)
  if m: gates.append({'gate':m.group(1).strip(),'criterion':m.group(2).strip(),'approval_required':True,'approver':'Named accountable human with delegated authority'})
 spec={'schema_version':'1.0','process_id':pid,'title':p['title'],'lifecycle_status':'reference_workflow','trigger':p['trigger'],'outcome':p['outcome'],'applicability':'Select only after confirming entity, jurisdiction, sector, scope, policy and risk tier.','required_inputs':['request_or_trigger','process_owner','decision_authority','scope_and_boundary','jurisdiction_and_sector','risk_tier','applicable_policy_and_contracts','known_constraints','evidence_access'],'roles':bullets(section(body,'## Accountable roles')),'steps':steps,'decision_gates':gates,'specialist_skills':p['skills'],'expected_artifacts':p['artifacts'],'measures':p['metrics'],'handoff_contract':{'required_fields':['source_record_id','decision_or_status','owner','effective_at','evidence_location','exceptions','receiving_acknowledgement'],'rule':'A receiving process must acknowledge ownership, validate completeness and reject or quarantine ambiguous/incomplete handoffs.'},'exception_handling':['Pause affected work when a hard constraint, safety concern, authority gap, material data issue or control failure is detected.','Record the exception, impact, owner, containment, due date and escalation route.','Do not invent missing approvals or evidence. Resume only after the authorized owner resolves or explicitly accepts the exception.'],'agent_permissions':{'may':['classify and summarize evidence','draft artifacts','identify gaps and options','run reversible checks within granted permissions','prepare bounded work packages'],'must_not':['self-approve high-impact gates','make reserved professional determinations','fabricate evidence or approvals','execute external, destructive, costly or production-impacting actions without authorization']},'completion_record':['outcome','decisions','artifacts_and_locations','accountable_owners','evidence_reviewed','controls_checked','metrics_and_baseline','exceptions_and_residual_risks','assumptions','not_performed']}
 (ROOT/'workflows'/f'{pid}.json').write_text(json.dumps(spec,indent=2,ensure_ascii=False)+'\n',encoding='utf-8')
print(f'Generated {len(catalog["processes"])} workflow specifications')
