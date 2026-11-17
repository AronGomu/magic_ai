"""Serial source-bound replay build/freeze/run. Requires native BUILD grant."""
import argparse
import json
import os
import shutil
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from prepare_r01_native import save

TEST='m03c_real_belenon_attack_and_block_replay'
PROBE=ROOT/'crates/mtg-replay/tests/m03c.rs'
COMMAND=['cargo','test','--locked','--offline','-j','1','-p','mtg-replay','--test','m03c','--no-run','--message-format=json']

def sources():
    paths=[p for crate in ['mtg-core','mtg-replay'] for p in (ROOT/'crates'/crate).rglob('*.rs') if 'target' not in p.parts]
    paths += [ROOT/p for p in ['Cargo.toml','Cargo.lock','crates/mtg-core/Cargo.toml','crates/mtg-replay/Cargo.toml','fixtures/m03c/definitions.json']]
    return {str(p.relative_to(ROOT)):sha(p) for p in sorted(paths)}


def run(out):
    out.mkdir(parents=True,exist_ok=False)
    shutil.copytree(ROOT/'fixtures/m03c',out/'inputs');shutil.copy2(PROBE,out/'probe.rs');shutil.copy2(Path(__file__),out/'runner.py')
    before=sources();env={k:v for k,v in os.environ.items() if k not in ('DISPLAY','WAYLAND_DISPLAY')}
    receipt=dict(format='m03c-intermediate-v2',command=COMMAND,cwd=str(ROOT),sources=before,
                 runner_sha256=sha(Path(__file__)),inputs={str(p.relative_to(out/'inputs')):sha(p) for p in (out/'inputs').rglob('*.json')})
    save(out/'context.json',receipt)
    with (out/'cargo.jsonl').open('x') as log,(out/'cargo.stderr').open('x') as err:
        result=subprocess.run(COMMAND,cwd=ROOT,env=env,stdout=log,stderr=err)
    receipt.update(build_exit_code=result.returncode,cargo_sha256=sha(out/'cargo.jsonl'),stderr_sha256=sha(out/'cargo.stderr'))
    if result.returncode==0:
        artifacts=[json.loads(line) for line in (out/'cargo.jsonl').read_text().splitlines() if line.startswith('{')]
        matches=[a for a in artifacts if a.get('reason')=='compiler-artifact' and a.get('target',{}).get('name')=='m03c' and a.get('executable') and a.get('profile',{}).get('test')]
        if len(matches)!=1:save(out/'receipt.json',receipt);raise ValueError('one exact m03c test artifact required')
        artifact=matches[0];shutil.copy2(artifact['executable'],out/'test-binary')
        command=[str(out/'test-binary'),TEST,'--exact','--nocapture']
        env['MAGIC_M03C_RUST']=str(out/'results')
        with (out/'tests.log').open('x') as log:
            result=subprocess.run(command,cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
        receipt.update(artifact=artifact,binary_sha256=sha(out/'test-binary'),run_command=command,exit_code=result.returncode,
                       log_sha256=sha(out/'tests.log'),results={p.name:sha(p) for p in (out/'results').glob('*.json')})
    receipt['source_unchanged']=before==sources();save(out/'receipt.json',receipt)
    return receipt.get('exit_code',receipt['build_exit_code']) or (0 if receipt['source_unchanged'] else 1)

if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('output',type=Path);a=p.parse_args();raise SystemExit(run(a.output.resolve()))
