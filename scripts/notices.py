"""Generate dependency inventory plus bundled upstream license texts."""
import json,subprocess,os,re,collections
from pathlib import Path
root=Path(os.environ.get('CARGO_HOME',str(Path.home()/'.cargo')))/'registry'/'src'
doc=['# AXIOM third-party notices','','The QA bundle includes local fonts and libraries. Upstream license files are collected in LICENSES.txt. Windows WebView2 is supplied under Microsoft terms. SQLite is in the public domain. The technical inventory includes transitive dependencies. This inventory still requires distribution review.','','Package | Version | Declared license | License text','---|---|---|---']
texts=collections.defaultdict(set)
supplement=json.loads(Path("licenses/sources.json").read_text())
def add(name,version,license,folder):
 sources=[]
 if folder:
  for file in sorted(folder.iterdir()):
   if file.is_file() and re.match(r'^(LICENSE|NOTICE|COPYING|LICENCE|OFL)',file.name.upper()) and file.stat().st_size<500000:
    texts[file.read_text(errors='replace').strip()].add(name+' '+version);sources.append(file.name)
 if not sources:
  key=name+' '+version
  expected,file,source=supplement[key]
  if license!=expected:raise ValueError("Check upstream license for "+key)
  body=Path(file).read_text().strip()
  # Preserve the upstream body when the bundled copy differs only in trailing spaces.
  canonical=next((t for t in texts if re.sub(r'[ \t]+$', '', t, flags=re.M)==body),body)
  texts[canonical].add(key)
  sources.append(f"[{expected}]({source})")
 doc.append(' | '.join([name,version,license,', '.join(sources)]))
modules=json.loads(subprocess.check_output(['pnpm','licenses','list','--prod','--json']))
for license,entries in modules.items():
 for x in entries:add(x['name'],', '.join(x['versions']),license,Path(x['paths'][0]))
crates=subprocess.check_output(['cargo','tree','--offline','--manifest-path','src-tauri/Cargo.toml','--locked','--target','x86_64-pc-windows-gnu','-e','normal','--prefix','none','--format','{p}|{l}'],text=True)
for line in sorted(set(crates.replace(' (*)','').splitlines())):
 p,l=line.split('|',1);name,version=p.split()[:2]
 if name!='axiom':add(name,version[1:],l,next(root.glob('*/'+name+'-'+version[1:]),None))
Path('THIRD_PARTY_NOTICES.md').write_text('\n'.join(doc)+'\n')
Path('LICENSES.txt').write_text('\n\n'.join('=== '+', '.join(sorted(packages))+' ===\n'+text for text,packages in texts.items()))
