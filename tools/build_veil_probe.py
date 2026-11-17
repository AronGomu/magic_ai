"""BUILD-slot-only compilation, not invoked during preparation. Fresh receipts.
Run AFTER U02 grants BUILD. No graphics or host display/input.
"""
import argparse,json,os,shutil,subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT,sha
from prepare_r01_native import save
from run_veil_rust import sources,PROBE
COMMAND=['cargo','test','--locked','--offline','-j','1','-p','mtg-cards','--features','qualification','--test','veil_native','--no-run','--message-format=json']
def artifact(log):
    rows=[json.loads(line) for line in log.splitlines() if line.startswith('{')]
    if not any(r.get('reason')=='build-finished' and r.get('success') is True for r in rows):raise ValueError('Cargo did not finish successfully')
    tests=[r for r in rows if r.get('reason')=='compiler-artifact' and r.get('target',{}).get('name')=='veil_native' and r.get('target',{}).get('kind')==['test'] and r.get('profile',{}).get('test') is True and r.get('executable') and 'qualification' in r.get('features',[]) and 'mtg-cards' in r.get('package_id','')]
    if len(tests)!=1:raise ValueError('exactly one feature-gated Veil test artifact required')
    return tests[0]
def build(out):
    out.mkdir(parents=True,exist_ok=False);before=sources();probe=sha(PROBE)
    save(out/'context.json',dict(command=COMMAND,cwd=str(ROOT),sources=before,probe_sha256=probe))
    with (out/'cargo.jsonl').open('x') as log,(out/'cargo.stderr').open('x') as err:
        r=subprocess.run(COMMAND,cwd=ROOT,env={k:v for k,v in os.environ.items() if k not in ('DISPLAY','WAYLAND_DISPLAY')},stdout=log,stderr=err)
    receipt=dict(exit_code=r.returncode,command=COMMAND,source_sha256=before,probe_sha256=probe,sources_unchanged=before==sources() and probe==sha(PROBE),log_sha256=sha(out/'cargo.jsonl'),stderr_sha256=sha(out/'cargo.stderr'),build_tool_sha256=sha(Path(__file__)))
    if r.returncode==0:
        try:
            a=artifact((out/'cargo.jsonl').read_text());binary=Path(a['executable']);shutil.copy2(binary,out/'veil-tests');receipt.update(artifact=a,binary_sha256=sha(out/'veil-tests'))
        except (OSError,ValueError) as e:receipt['artifact_error']=str(e)
    shutil.copy2(Path(__file__),out/'build_veil_probe.py');save(out/'receipt.json',receipt)
    return r.returncode or (0 if receipt.get('binary_sha256') and receipt['sources_unchanged'] else 1)
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('output',type=Path);a=p.parse_args();raise SystemExit(build(a.output.resolve()))
