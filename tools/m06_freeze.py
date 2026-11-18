"""Freeze all compilation inputs before every attempt. Never replace a receipt."""
import hashlib,json,shutil,subprocess,sys
from pathlib import Path
root=Path(__file__).resolve().parents[1];dest=root/'artifacts/m06-integration'/sys.argv[1];dest.mkdir(parents=True,exist_ok=False)
files=subprocess.check_output(['git','ls-files','--cached','--others','--exclude-standard'],cwd=root,text=True).splitlines()
manifest={}
for name in files:
 p=root/name
 if not p.is_file():continue
 manifest[name]=hashlib.sha256(p.read_bytes()).hexdigest()
 if p.suffix in ('.rs','.toml','.java','.py') or p.name=='Cargo.lock':
  target=dest/'source'/name;target.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(p,target)
(dest/'sources.json').write_text(json.dumps(manifest,sort_keys=True,indent=2)+'\n')
