"""Serial build/freeze/execute exact original translations; preserves failures."""
import argparse,json,os,shutil,subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT,sha
from prepare_r01_native import save
from run_veil_rust import sources as core_sources
TEST='veil_exact_original_native_choice_replays_and_retains_illegal_helper_disagreement'
PROBE=ROOT/'crates/mtg-replay/tests/veil_originals.rs'
COMMAND=['cargo','test','--locked','--offline','-j','1','-p','mtg-replay','--features','qualification','--test','veil_originals','--no-run','--message-format=json']
def sources():
 d=core_sources()
 for p in (ROOT/'crates/mtg-replay/src').rglob('*.rs'):d[str(p.relative_to(ROOT))]=sha(p)
 d['crates/mtg-replay/Cargo.toml']=sha(ROOT/'crates/mtg-replay/Cargo.toml');return d

def run(out):
 out.mkdir(parents=True,exist_ok=False);shutil.copytree(ROOT/'fixtures/veil-exact-observed',out/'inputs');shutil.copy2(PROBE,out/'probe.rs');shutil.copy2(Path(__file__),out/'runner.py');before=sources()
 context=dict(command=COMMAND,cwd=str(ROOT),sources=before,probe_sha256=sha(PROBE),inputs={p.name:sha(p) for p in (out/'inputs').glob('*.json')},runner_sha256=sha(Path(__file__)));save(out/'context.json',context)
 env={k:v for k,v in os.environ.items() if k not in ('DISPLAY','WAYLAND_DISPLAY')}
 with (out/'cargo.jsonl').open('x') as log,(out/'cargo.stderr').open('x') as err:r=subprocess.run(COMMAND,cwd=ROOT,env=env,stdout=log,stderr=err)
 receipt=dict(**context,build_exit_code=r.returncode,cargo_sha256=sha(out/'cargo.jsonl'),stderr_sha256=sha(out/'cargo.stderr'),results={})
 if r.returncode==0:
  artifacts=[json.loads(l) for l in (out/'cargo.jsonl').read_text().splitlines() if l.startswith('{')];matches=[a for a in artifacts if a.get('reason')=='compiler-artifact' and a.get('target',{}).get('name')=='veil_originals' and a.get('executable') and a.get('profile',{}).get('test')]
  if len(matches)!=1:raise ValueError('exact test artifact required')
  a=matches[0];shutil.copy2(a['executable'],out/'test-binary');command=[str(out/'test-binary'),TEST,'--exact','--nocapture'];receipt.update(artifact=a,binary_sha256=sha(out/'test-binary'),run_command=command)
  env['MAGIC_VEIL_ORIGINAL_RUST']=str(out/'results')
  with (out/'tests.log').open('x') as log:r=subprocess.run(command,cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
  receipt.update(exit_code=r.returncode,log_sha256=sha(out/'tests.log'),results={p.name:sha(p) for p in (out/'results').glob('*.json')})
 receipt['source_unchanged']=before==sources() and sha(PROBE)==context['probe_sha256'];save(out/'receipt.json',receipt)
 return receipt.get('exit_code',receipt['build_exit_code']) or (0 if receipt['source_unchanged'] else 1)
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('output',type=Path);a=p.parse_args();raise SystemExit(run(a.output.resolve()))
