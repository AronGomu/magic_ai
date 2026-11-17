"""Serial printed-Veil execution. Requires exclusive BUILD, no host display/input."""
import argparse, json, shutil
from pathlib import Path
from run_m02_native import prepare, run as run_shared
from compare_damage_scenarios import ROOT, sha
from prepare_r01_native import save
from veil_evidence import CLASS, compiled, tooling, TOOLS

def run(out,engine,attempt):
    before=tooling()
    code=run_shared(out,engine,attempt,'veil',CLASS)
    dest=out/'runs'/engine/attempt
    binding=dict(shared_receipt_sha256=sha(dest/'receipt.json'),execution_sha256=sha(dest/'execution.json'),tooling_sha256=before,tooling_unchanged=tooling()==before,compiled_classes={},loaded_classes_verified=False)
    try:
        binding['compiled_classes']=compiled(out,engine)
        expected={k:v['sha256'] for k,v in binding['compiled_classes'].items()}
        results=list((dest/'results').glob('*.json'))
        binding['loaded_classes_verified']=bool(results) and all(json.loads(p.read_text())['loaded_classes']==expected for p in results)
    except (ValueError,KeyError,OSError) as e:binding['binding_error']=str(e)
    (dest/'tooling').mkdir()
    for name in TOOLS:
        p=dest/'tooling'/name;p.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(ROOT/name,p)
    save(dest/'veil-bindings.json',binding)
    return code or (0 if binding['loaded_classes_verified'] and binding['tooling_unchanged'] else 1)
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('action',choices=['prepare','run']);p.add_argument('output',type=Path);p.add_argument('--engine',choices=['forge','xmage']);p.add_argument('--attempt');a=p.parse_args()
    if a.action=='prepare':prepare(a.output.resolve())
    else:
        if not a.engine or not a.attempt:p.error('run requires --engine and --attempt')
        raise SystemExit(run(a.output.resolve(),a.engine,a.attempt))
