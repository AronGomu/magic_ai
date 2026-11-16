"""Build integrated main serially in an isolated target, bind source and binary identity."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
from compare_damage_scenarios import ROOT, sha

EXPECTED_ENGINE='b36af26ee8c4e5a74ff87023a1b1f24b789b669e20741f7e54f234d0ec2434bc'


def sources(root):
    files=list((root/'crates').rglob('*.rs'))+list((root/'crates').rglob('Cargo.toml'))+[root/'Cargo.toml',root/'Cargo.lock']
    return {str(p.relative_to(root)):sha(p) for p in sorted(files)}


def build(main, output):
    output.mkdir(parents=True,exist_ok=False)
    head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=main,text=True).strip()
    before=sources(main)
    command=['cargo','build','--manifest-path',str(main/'Cargo.toml'),'--locked','--offline','-j1','-p','mtg-runner','--bin','mtg-runner']
    context=dict(head=head,sources_before=before,argv=command,cargo_target_dir=str(output/'target'),expected_engine=EXPECTED_ENGINE)
    (output/'context.json').write_text(json.dumps(context,indent=2)+'\n')
    with (output/'cargo.log').open('x') as log:
        result=subprocess.run(command,env={**os.environ,'CARGO_TARGET_DIR':str(output/'target')},cwd=main,stdout=log,stderr=subprocess.STDOUT)
    after=sources(main);head_after=subprocess.check_output(['git','rev-parse','HEAD'],cwd=main,text=True).strip()
    receipt={**context,'exit_code':result.returncode,'head_after':head_after,'sources_unchanged':after==before,
             'sources_after':after,'build_log_sha256':sha(output/'cargo.log')}
    if result.returncode==0 and before==after and head==head_after:
        shutil.copy2(output/'target/debug/mtg-runner',output/'mtg-runner');receipt['runner_sha256']=sha(output/'mtg-runner')
        probe=output/'identity-probe.json'
        subprocess.run([str(output/'mtg-runner'),'rules-scenario',str(ROOT/'fixtures/surgical/surgicalSingleZero.json'),str(probe)],check=True,capture_output=True)
        record=json.loads(probe.read_text());receipt['observed_engine']=record['engine_source_hash'];receipt['content_hash']=record['content_hash']
        receipt['expected_identity_matches']=receipt['observed_engine']==EXPECTED_ENGINE
        receipt['probe_sha256']=sha(probe)
    (output/'receipt.json').write_text(json.dumps(receipt,indent=2)+'\n')
    if result.returncode or before!=after or head!=head_after or not receipt.get('expected_identity_matches'):raise SystemExit(1)


if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('output',type=Path);p.add_argument('--main',type=Path,default=Path('/home/aron/Projects/Magic_AI'));a=p.parse_args();build(a.main.resolve(),a.output.resolve())
