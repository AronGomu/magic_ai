"""Run a frozen already-built Rust unit-test executable; no concurrent build."""
import json,os,shutil,subprocess,sys
from pathlib import Path
from compare_damage_scenarios import ROOT,sha
from prepare_r01_native import save
binary=Path(sys.argv[1]).resolve();out=ROOT/'artifacts/m06/rust';out.mkdir(parents=True,exist_ok=False)
shutil.copy2(binary,out/'core-tests')
files={str(p.relative_to(ROOT)):sha(p) for p in (ROOT/'crates/mtg-core/src').rglob('*.rs')};save(out/'sources.json',files)
command=[str(out/'core-tests'),'m06_belenon_companion_and_metadata_roundtrip','--exact']
# Exact fully qualified name prevents zero-test passes.
command[1]='game::characteristics::m06_tests::m06_belenon_companion_and_metadata_roundtrip'
env={k:v for k,v in os.environ.items() if k not in ('DISPLAY','WAYLAND_DISPLAY','WAYLAND_SOCKET')};env['MAGIC_M06_OUTPUT']=str(out/'belenon.json')
with (out/'tests.log').open('x') as log:r=subprocess.run(command,cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
save(out/'receipt.json',dict(command=command,exit_code=r.returncode,binary_sha256=sha(out/'core-tests'),source_manifest_sha256=sha(out/'sources.json'),log_sha256=sha(out/'tests.log'),result_sha256=sha(out/'belenon.json') if (out/'belenon.json').exists() else None))
raise SystemExit(r.returncode)
