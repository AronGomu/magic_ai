"""Execute/freeze default-feature desktop test artifacts with per-target exits.
No compilation, host display sockets or graphical input. Use a successful Cargo
--no-run --message-format=json receipt as the build input. Failed attempts remain.
"""
import argparse,json,os,re,shutil,subprocess,time
from pathlib import Path
from compare_damage_scenarios import ROOT,sha
from prepare_r01_native import save


def targets(build):
    receipt=json.loads((build/'receipt.json').read_text())
    if receipt['exit_code']!=0 or receipt['log_sha256']!=sha(build/'check.log'):raise ValueError('build receipt')
    found={}
    for line in (build/'check.log').read_text().splitlines():
        if not line.startswith('{'):continue
        row=json.loads(line)
        if row.get('reason')=='compiler-artifact' and row.get('executable') and '/mtg-desktop#' in row['package_id']:
            if not row['profile']['test']:continue
            if row['features']:raise ValueError('default-feature test artifacts required')
            key='-'.join(row['target']['kind'])+'-'+row['target']['name']
            found[key]=Path(row['executable'])
    if len(found)!=13:raise ValueError('incomplete desktop target inventory')
    return found


def run(build,out):
    inventory=targets(build);out.mkdir(parents=True,exist_ok=False)
    save(out/'context.json',dict(build_receipt_sha256=sha(build/'receipt.json'),targets={k:dict(path=str(v),sha256=sha(v)) for k,v in inventory.items()},focus_isolation='Default-feature tests only, no DISPLAY/WAYLAND_DISPLAY; engine and transport commands only'))
    env={k:v for k,v in os.environ.items() if k not in ('DISPLAY','WAYLAND_DISPLAY')}
    env['QT_QPA_PLATFORM']='offscreen';env['MAGIC_M02_LIVE_ARTIFACTS']=str(out/'live-recordings')
    for key,binary in sorted(inventory.items()):
        dest=out/key;dest.mkdir();frozen=dest/'test-binary';shutil.copy2(binary,frozen)
        command=[str(frozen)];start=time.time()
        print('Running desktop '+key,flush=True)
        with (dest/'check.log').open('x') as log:r=subprocess.run(command,cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
        save(dest/'execution.json',dict(exit_code=r.returncode,seconds=time.time()-start))
        log=(dest/'check.log').read_text();counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed',log)
        save(dest/'receipt.json',dict(command=command,exit_code=r.returncode,binary_sha256=sha(frozen),log_sha256=sha(dest/'check.log'),tests_passed=sum(map(int,counts))))
        print(key+' exit '+str(r.returncode),flush=True)
        if r.returncode or len(counts)!=1:raise ValueError('desktop target failed: '+key)
    return finalize(build,out)


def finalize(build,out):
    inventory=targets(build);context=json.loads((out/'context.json').read_text());rows={}
    if context['build_receipt_sha256']!=sha(build/'receipt.json'):raise ValueError('build identity changed')
    for key in inventory:
        dest=out/key;r=json.loads((dest/'receipt.json').read_text())
        if r['exit_code']!=0 or r['binary_sha256']!=sha(dest/'test-binary') or r['log_sha256']!=sha(dest/'check.log') or r['binary_sha256']!=context['targets'][key]['sha256']:raise ValueError('desktop target identity/outcome')
        rows[key]=dict(receipt_sha256=sha(dest/'receipt.json'),tests_passed=r['tests_passed'])
    total=sum(r['tests_passed'] for r in rows.values())
    if total!=19:raise ValueError('unexpected desktop coverage count')
    save(out/'receipt.json',dict(status='all default-feature desktop targets executed',tests_passed=total,targets=rows,build_receipt_sha256=sha(build/'receipt.json'),graphical_acceptance=False))
    return total

if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('action',choices=['run','finalize']);p.add_argument('build',type=Path);p.add_argument('output',type=Path);a=p.parse_args()
    print((run if a.action=='run' else finalize)(a.build.resolve(),a.output.resolve()))
