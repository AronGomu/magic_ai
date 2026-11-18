"""Run one serial build/check against a pre-frozen input inventory and retain executables."""
import hashlib,json,os,shutil,subprocess,sys,time,re
from pathlib import Path
root=Path(__file__).resolve().parents[1];name=sys.argv[1];command=sys.argv[2:]
subprocess.run([sys.executable,str(root/'tools/m05_freeze.py'),name],cwd=root,check=True)
out=root/'artifacts/m05'/name;start=time.time()
(out/'command.json').write_text(json.dumps(dict(command=command,cwd=str(root),started_at=start),indent=2)+'\n')
env={k:v for k,v in os.environ.items() if k not in ('DISPLAY','WAYLAND_DISPLAY','WAYLAND_SOCKET')};env['QT_QPA_PLATFORM']='offscreen'
with (out/'output.log').open('x') as log:r=subprocess.run(command,cwd=root,env=env,stdout=log,stderr=subprocess.STDOUT)
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();binaries={}
executed={root/p for p in re.findall(r'\((target/debug/[^) ]+)\)',(out/'output.log').read_text())}
for path in (root/'target/debug').rglob('*'):
 if path.is_file() and (path.stat().st_mtime>=start-2 or path in executed) and os.access(path,os.X_OK) and 'incremental' not in path.parts:
  target=out/'binaries'/path.relative_to(root/'target');target.parent.mkdir(parents=True,exist_ok=True);subprocess.run(["cp", "--reflink=auto", "--preserve=all", str(path), str(target)], check=True);binaries[str(target.relative_to(root))]=sha(target)
(out/'receipt.json').write_text(json.dumps(dict(command=command,exit_code=r.returncode,finished_at=time.time(),source_manifest_sha256=sha(out/'sources.json'),log_sha256=sha(out/'output.log'),binaries=binaries),indent=2)+'\n')
print(json.dumps(dict(attempt=name,exit_code=r.returncode,binaries=len(binaries))),flush=True)
raise SystemExit(r.returncode)
