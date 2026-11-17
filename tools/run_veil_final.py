"""Exclusive BUILD-slot serial validation. Never promotes whole-card qualification.
Fresh output root only; all failures and every subprocess result remain retained.
"""
import argparse
import json
import os
from pathlib import Path
import subprocess
from compare_damage_scenarios import ROOT, sha
from prepare_r01_native import save


def run(out, baseline=None):
    out.mkdir(parents=True, exist_ok=False)
    env={k:v for k,v in os.environ.items() if k not in ('DISPLAY','WAYLAND_DISPLAY')}
    env['QT_QPA_PLATFORM']='offscreen'
    (out/'veil-session-recordings').mkdir()
    env['MAGIC_VEIL_SESSION_ARTIFACTS']=str(out/'veil-session-recordings')
    env['MAGIC_VEIL_LOYALTY_SESSION_ARTIFACTS']=str(out/'loyalty-session-recordings')
    py=['python3']
    native=ROOT/'artifacts/veil/native-exec-01'
    originals=ROOT/'artifacts/veil/exact-originals-01'
    exact_rust=ROOT/'artifacts/veil/exact-rust-05'
    steps=[
        ('clippy',py+['tools/run_m02_check.py',str(out/'clippy'),'--','cargo','clippy','--locked','--offline','-j','1','--workspace','--all-features','--all-targets','--','-D','warnings']),
        ('workspace',py+['tools/run_m02_check.py',str(out/'workspace'),'--','cargo','test','--locked','--offline','-j','1','--workspace','--exclude','mtg-desktop','--all-features']),
        ('package',py+['tools/run_veil_hosts.py','build',str(out/'package')]),
        ('desktop',py+['tools/run_veil_hosts.py','run',str(out/'package'),str(out/'desktop'),'--target','test-test-veil_forms','--target','test-test-veil_live','--target','test-test-veil_loyalty_live']),
        ('desktop-check',py+['tools/verify_veil_hosts.py',str(out/'package'),str(out/'desktop'),str(out/'desktop-comparison')]),
        ('shared-build',py+['tools/build_veil_probe.py',str(out/'shared-build')]),
        ('shared-rust',py+['tools/run_veil_rust.py',str(out/'shared-build'),str(out/'shared-rust')]),
        ('shared-check',py+['tools/verify_veil_native.py',str(native),str(out/'shared-rust'),str(out/'shared-comparison'),'--xmage-attempt','sixth','--forge-attempt','first']),
        ('original-check',py+['tools/verify_veil_exact_originals.py',str(originals),str(exact_rust),str(out/'original-comparison'),'--attempt','third']),
        ('tooling',py+['tools/run_m02_check.py',str(out/'tooling'),'--','python3','tools/run_veil_non_native_checks.py','--history-root','/home/aron/Projects/Magic_AI']),
        ('format',py+['tools/run_m02_check.py',str(out/'format'),'--','cargo','fmt','--all','--','--check']),
        ('diff',py+['tools/run_m02_check.py',str(out/'diff'),'--','git','diff','--check']),
    ]
    reused=None
    if baseline:
        from run_veil_hosts import sources
        old=json.loads((baseline/'package/receipt.json').read_text())
        previous=json.loads((baseline/'workspace/receipt.json').read_text())
        assert previous['exit_code']==0 and previous['log_sha256']==sha(baseline/'workspace/check.log')
        assert old['sources_unchanged'] is True and all(b['exit_code']==0 for b in old['builds'])
        current=sources()
        assert set(old['sources'])==set(current)
        changed={k for k in current if old['sources'][k]!=current[k]}
        allowed={'crates/mtg-runner/tests/common/veil.rs','crates/mtg-desktop/tests/veil_live.rs'}
        assert changed<=allowed, 'runtime/other tests changed: full workspace rerun required'
        reused=dict(workspace_receipt_sha256=sha(baseline/'workspace/receipt.json'),source_snapshot_sha256=sha(baseline/'package/receipt.json'),changed_test_sources=sorted(changed),scope='Full non-desktop regression passed on identical runtime; changed strict Veil fixtures retested below.')
        steps=[step for step in steps if step[0]!='workspace']
        steps.insert(1,('sessions',py+['tools/run_m02_check.py',str(out/'sessions'),'--','cargo','test','--locked','--offline','-j','1','-p','mtg-runner','--test','veil_session','--test','veil_loyalty_session','--','--nocapture']))
    summary=dict(reused_regression=reused,runner_sha256=sha(Path(__file__)),steps=[],whole_card_qualified=False,ticket_complete=False,remaining_blocker='Required opponent original native-helper announcement discrepancy; no waiver.',focus_isolation='No host display sockets or input. Headless engine transport and empty application-local egui surfaces only.')
    for name,command in steps:
        print('Executing '+name,flush=True)
        log=out/(name+'.log')
        with log.open('x') as stdout:
            result=subprocess.run(command,cwd=ROOT,env=env,stdout=stdout,stderr=subprocess.STDOUT)
        step=dict(name=name,command=command,exit_code=result.returncode,log_sha256=sha(log))
        save(out/(name+'.execution.json'),step)
        summary['steps'].append(step)
        if result.returncode:
            summary['commands_succeeded']=False
            save(out/'receipt.json',summary)
            return result.returncode
    summary['commands_succeeded']=True
    save(out/'receipt.json',summary)
    return 0


if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('output',type=Path)
    parser.add_argument('--baseline',type=Path)
    args=parser.parse_args()
    raise SystemExit(run(args.output.resolve(),args.baseline.resolve() if args.baseline else None))
