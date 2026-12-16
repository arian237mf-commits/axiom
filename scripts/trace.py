from pathlib import Path
import re
spec=Path("docs/SPEC.md").read_text()
rows=[]
for key in dict.fromkeys(re.findall(r'\b[A-Z]+-\d\d\b',spec)):
 rows.append(f"| {key} | planned | — | — | — | Pending |")
Path("docs/IMPLEMENTATION_STATUS.md").write_text("# AXIOM V1 traceability\n\nRequirement | Status | Code | Test | Evidence | Blocker\n---|---|---|---|---|---\n"+"\n".join(rows)+"\n")
Path("docs/ROUTES.md").write_text("# Navigation\n\nDashboard links to execution and review. Today and Focus sit beside Dashboard. Planning and review routes group the remaining tools.\n\n"+"\n".join("- "+r for r in re.findall(r'^### 5\.\d+ (.+)',spec,re.M)))
