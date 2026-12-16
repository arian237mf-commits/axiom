"""Audit classifications supplement the original six-state development ledger."""
from collections import Counter
from pathlib import Path
import json, re
doc=Path(__file__).resolve().parents[1]/'docs'
base=(doc/'IMPLEMENTATION_STATUS.md').read_text()
ids=list(dict.fromkeys(re.findall(r'\b[A-Z]+-\d\d\b',(doc/'SPEC.md').read_text())))
deps={'UI':'DATA-01','DASH':'DAY-02, ENG-05, ENG-07','MAP':'GOAL-01','GOAL':'ENG-01, ENG-05','KNOW':'ENG-04','STUDY':'KNOW-04, ENG-06','DAY':'ENG-02, ENG-03','CAL':'ENG-02','FOCUS':'ENG-09','PROJ':'DATA-01','LANG':'STUDY-05, ENG-06','IDEA':'PROJ-01','RES':'DATA-01, SEC-01','ANA':'ENG-05, ENG-07','REV':'ANA-01, ENG-10','REC':'DAY-02, ENG-08','JOUR':'SEC-01','SET':'DATA-01','WIN':'UI-01, Windows x64','NOT':'DATA-01, WIN-06','ENG':'DATA-01, validated inputs','DATA':'SQLite, local filesystem','SEC':'IPC, capabilities','SYNC':'DATA-01, audit','NFR':'Production build, §13','AT':'§15 fixtures'}
audit=json.loads((doc/'audit.json').read_text())
def classify(row):
 id,status,module,test,seen,gap=row
 group=id.split('-')[0]
 dep=deps[group]
 kind={'tested':'COMPLETE_VERIFIED','in_progress':'PARTIAL','implemented':'COMPLETE_UNVERIFIED','blocked':'ENVIRONMENT_BLOCKED'}[status]
 if group=='AT':
  dep=next((r[0] for r in matrix if r[3]==module and not r[0].startswith('AT-')),dep)
 if id in audit:
  kind,test2,seen2,gap=audit[id]
  test+=', '+test2
  seen+=' · '+seen2
 return [id,kind,dep,module,test,seen,gap]
matrix=[]
for line in base.splitlines():
 if line.startswith('| '):matrix.append(classify([s.strip() for s in line.strip('|').split('|')]))
assert [r[0] for r in matrix]==ids and len(ids)==156 and len([k for k in ids if k.startswith('AT-')])==40
assert not set(audit)-set(ids)
head="""Requirement | Audit class | Dependencies | Module | Evidence source | Observed scope | Defect or next check
---|---|---|---|---|---|---
"""
def render(rows):
 return head+''.join('| '+' | '.join(r)+' |\\n' for r in rows)
def write(name,body):(doc/name).write_text(body.replace('\\n','\n'))
write('REQUIREMENTS_TRACEABILITY.md',"""# V1 traceability

A verified case applies to the named layer and inputs. A route sweep proves navigation only. A compiled shell alone provides no native execution evidence. B and V references resolve in TEST_REPORT.md. IMPLEMENTATION_STATUS.md retains the original development vocabulary. The audit classifications here take precedence for release decisions.

"""+render(matrix))
counts=Counter(r[1] for r in matrix)
unresolved=[r for r in matrix if r[1]!='COMPLETE_VERIFIED']
write('RELEASE_READINESS.md',"""# QA only · release blocked

This build has open functional and environmental gates. No waiver has been applied. Native installation, restore on a clean Windows machine, shell behavior, offline traffic, accessibility and working-set measurements require Windows evidence. See WINDOWS_QA.md. An owner-approved plan is independent of software qualification.

"""+'\n'.join('- '+k+' · '+str(counts[k]) for k in ['COMPLETE_VERIFIED','COMPLETE_UNVERIFIED','PARTIAL','MISSING','ENVIRONMENT_BLOCKED','DEFECTIVE'])+'\n\n## Every open requirement and acceptance case\n\n'+render(unresolved))
print(dict(counts))
