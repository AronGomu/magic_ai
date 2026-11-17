"""Negative mutations of already accepted, actually executed M03C evidence.

Copies only; never edits original receipts, native sources or frozen binaries.
"""
import argparse
import copy
import json
import shutil
from pathlib import Path
from compare_damage_scenarios import sha
from compare_m03c_trace import accept,load,native_gate,rust_gate
from m03c_trace_contract import compare_intermediate,protector_discrepancy
from prepare_r01_native import save


def run(rust,native,out):
    out.mkdir(parents=True,exist_ok=False)
    baseline=accept(rust,native);save(out/'baseline.json',baseline)
    results=[]
    def reject(name,fn):
        try:fn()
        except (ValueError,KeyError,StopIteration,FileNotFoundError) as e:
            results.append(dict(name=name,rejected=True,error=type(e).__name__,message=str(e)));return
        raise AssertionError(name+' incorrectly accepted')
    method='testAttackBattleBlock'
    r=load(rust/'results'/f'{method}.json');t=load(rust/'results'/f'{method}.trace.json');n=load(native/'results'/f'{method}.json')
    changes={
        'actual_destination':lambda r,t,n:next(row for row in n['checkpoints'] if row['phase']=='post_attack')['groups'][0].update(destination='stale-identity'),
        'attack_candidate_set':lambda r,t,n:next(row for row in n['checkpoints'] if row['phase']=='pre_attack')['attack_legality'].__setitem__(0,dict(attacker='wrong',destination='wrong',allowed=True)),
        'defender_route':lambda r,t,n:next(row for row in n['checkpoints'] if row['phase']=='post_attack')['groups'][0].update(defender='One'),
        'legal_blocker_set':lambda r,t,n:next(row for row in n['checkpoints'] if row['phase']=='pre_block').update(legal_blocks=[]),
        'accepted_blocks':lambda r,t,n:next(row for row in n['checkpoints'] if row['phase']=='post_block')['groups'][0].update(blockers=[]),
        'actual_damage_event':lambda r,t,n:next(row for row in n['checkpoints'] if row['phase']=='damage_event')['damage'].update(amount=1),
        'pre_sba_marked_damage':lambda r,t,n:next(o for row in n['checkpoints'] if row['phase']=='pre_sba' for o in row['battlefield'] if o['name']=='Grizzly Bears').update(damage=0),
        'missing_pre_damage':lambda r,t,n:n.update(checkpoints=[row for row in n['checkpoints'] if row['phase']!='pre_damage']),
        'snapshot_hash':lambda r,t,n:t['snapshots'].__setitem__(0,t['snapshots'][0]+' '),
        'public_counter':lambda r,t,n:next(v for c in r['checkpoints'] for v in c['observations'] if v.get('battles'))['battles'][0].update(protector='One'),
    }
    for name,change in changes.items():
        args=copy.deepcopy((r,t,n));change(*args);reject(name,lambda args=args:compare_intermediate(*args))
    p=load(native/'results/testCantAttackBattleYouProtect.json')
    next(row for row in p['checkpoints'] if row['phase']=='pre_attack' and row['turn']==2)['attack_legality'][0]['destination_in_defenders']=True
    reject('protector_discrepancy_predicate',lambda:protector_discrepancy(p))
    # Independent copies exercise full gates with actual logs/artifacts.
    nc=out/'native-copy';shutil.copytree(native,nc)
    original_r=load(nc/'receipt.json');original_t=load(nc/'trace-receipt.json')
    def reseal(receipt):
        (nc/'receipt.json').write_text(json.dumps(receipt));trace=copy.deepcopy(original_t);trace['base_receipt_sha256']=sha(nc/'receipt.json');(nc/'trace-receipt.json').write_text(json.dumps(trace))
    changed=copy.deepcopy(original_r);changed['exit_code']=1;reseal(changed)
    reject('native_failed_receipt',lambda:native_gate(nc));reseal(original_r)
    jp=nc/'junit.xml';jtext=jp.read_text();jp.write_text(jtext.replace('recordBlocked','wrongMethod'))
    changed=copy.deepcopy(original_r);changed['junit_sha256']=sha(jp);reseal(changed)
    reject('native_wrong_junit_case',lambda:native_gate(nc));jp.write_text(jtext);reseal(original_r)
    ip=nc/'inputs/testAttackBattle.json';before=ip.read_bytes();ip.write_bytes(before+b' ')
    reject('native_input_bytes',lambda:native_gate(nc));ip.write_bytes(before)
    op=nc/'results/testAttackBattle.json';before=op.read_bytes();op.write_bytes(before+b' ')
    reject('native_result_bytes',lambda:native_gate(nc));op.write_bytes(before)
    # Copy the frozen executable via reflink where available; it is never run.
    rc=out/'rust-copy';shutil.copytree(rust,rc)
    binpath=rc/'test-binary'
    with binpath.open('r+b') as stream:stream.seek(0);stream.write(b'FAIL')
    reject('rust_frozen_binary',lambda:rust_gate(rc))
    receipt=dict(baseline_sha256=sha(out/'baseline.json'),negative_checks=results,all_rejected=all(row['rejected'] for row in results),qualified_cards=0,
                 validator_sha256={f:sha(Path(__file__).parent/f) for f in ['check_m03c_executed_negatives.py','compare_m03c_trace.py','m03c_trace_contract.py']})
    save(out/'receipt.json',receipt)
    return 0

if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('rust',type=Path);p.add_argument('native',type=Path);p.add_argument('output',type=Path);a=p.parse_args();raise SystemExit(run(a.rust.resolve(),a.native.resolve(),a.output.resolve()))
