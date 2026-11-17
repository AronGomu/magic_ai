"""Recheck complete retained execution, including explicitly launched U02 fixtures.
Does not rewrite the old runner's failure flag or rerun/infer any test execution.
"""
import argparse
import json
from pathlib import Path
import shutil
from compare_damage_scenarios import ROOT, sha
from prepare_r01_native import save
from run_veil_hosts import commands, outcome, sources


def read(path):
    return json.loads(path.read_text())


def require(value, message):
    if not value:
        raise ValueError(message)


def spell_witnesses(record, human):
    """Inspect actual saved decisions; player-scoped grants never protect abilities."""
    index=0 if human=='One' else 1
    spell_kinds={'ReplicatedTargeted','DividedCreatureDamage','Modal','Targeted','Creature','Permanent','Instructions'}
    witnesses=[]
    for game_number,event in enumerate(record['events']):
        if 'Game' not in event:continue
        game=event['Game']
        for n,decision in enumerate(game['case']['decisions']):
            action=decision['action']
            if decision['actor']!=human or not isinstance(action,dict) or 'Cast' not in action:continue
            action=action['Cast']; target=action['target']
            if not isinstance(target,dict) or 'Object' not in target:continue
            view=game['checkpoints'][n]['observations'][index]
            if not any(o['id']==action['spell'] and o['card'].startswith('VEIL counter ') for o in view['state']['own_hand']):continue
            for item in view['stack']:
                kind=item['kind'] if isinstance(item['kind'],str) else next(iter(item['kind']))
                if item['object']!=target['Object'] or kind not in spell_kinds or item['controller']==human or item['controller'] not in view.get('uncounterable_players',[]):continue
                # The authored probe deals20. Its first disappearance must be
                # actual resolution, after the legal counter failed, not removal.
                after=next((cp['observations'][index] for cp in game['checkpoints'][n+1:] if not any(s['object']==item['object'] for s in cp['observations'][index]['stack'])),None)
                require(after is not None and after['state']['life'][index]<=0,'protected probe was countered instead of resolving')
                witnesses.append(dict(actor=human,game_event=game_number,decision=n,target=item['object'],kind=kind))
    return witnesses


def verify(package, execution, out):
    out.mkdir(parents=True, exist_ok=False)
    try:
        binding = read(package/'receipt.json')
        require(binding['sources_unchanged'] and binding['sources']==sources(), 'source drift')
        require(binding['commands']==commands() and binding['cwd']==str(ROOT), 'build command/cwd')
        require(binding['runner_sha256']==sha(package/'runner.py'), 'retained build runner changed')
        require(len(binding['builds'])==2, 'both builds required')
        inventory = {}
        for index, build in enumerate(binding['builds']):
            log=package/f'build-{index}.jsonl'
            require(build['exit_code']==0 and build['log_sha256']==sha(log) and build['stderr_sha256']==sha(package/f'build-{index}.stderr'), 'build failed/log changed')
            rows=[json.loads(line) for line in log.read_text().splitlines() if line.startswith('{')]
            require(any(r.get('reason')=='build-finished' and r.get('success') is True for r in rows), 'build not finished')
            for row in rows:
                if row.get('reason')=='compiler-artifact' and row.get('executable') and '/mtg-desktop#' in row.get('package_id',''):
                    name=('test-' if row['profile']['test'] else 'client-')+'-'.join(row['target']['kind'])+'-'+row['target']['name']
                    inventory[name]=row
        clients={'mtg-desktop','mtg-desktop-worker','mtg-play','mtg-replay-viewer'}
        expected={prefix+'bin-'+name for name in clients for prefix in ('client-','test-')}
        expected|={'test-test-'+p.stem for p in (ROOT/'crates/mtg-desktop/tests').glob('*.rs')}
        expected.add('test-lib-mtg_desktop')
        require(set(binding['binaries'])==set(inventory)==expected, 'incomplete paired package')
        for name, item in binding['binaries'].items():
            require(item['artifact']==inventory[name] and item['sha256']==sha(package/name) and (package/name).read_bytes()[:4]==b'\x7fELF', 'frozen binary/artifact changed '+name)
        witness_rows={}
        for human in ('One','Two'):
            directory=execution/'veil-recordings'/human
            if human=='One' and not directory.exists():directory=execution/'veil-recordings'
            a=directory/'ordinary.json'; b=directory/'rejected-inspected.json'
            require(a.exists() and b.exists() and a.read_bytes()==b.read_bytes(),'both-seat byte-identical exports required')
            found=spell_witnesses(read(a),human)
            require(found,'no actual protected-spell counter witness for '+human)
            witness_rows[human]=dict(witnesses=found,ordinary_sha256=sha(a),rejected_sha256=sha(b))
        context=read(execution/'context.json')
        require(context['package_sha256']==sha(package/'receipt.json') and context['helper_sha256']==sha(package/'client-bin-mtg-desktop-worker'), 'execution/helper mismatch')
        original=read(execution/'receipt.json')
        require(original['package_sha256']==context['package_sha256'] and original['sources_unchanged'] is True, 'execution source drift')
        require(original['binaries_unchanged'] is True,'binary drift during execution')
        tests=set(context.get('selected_targets',[name for name in expected if name.startswith('test-')]))
        required={'test-test-veil_forms','test-test-veil_live','test-test-veil_loyalty_live'}
        require(required<=tests<=expected, 'required Veil host targets missing')
        require(set(original['tests'])==tests, 'incomplete executed target set')
        rows={}
        for name in sorted(tests):
            record=original['tests'][name]
            require(record==read(execution/(name+'.receipt.json')), 'per-target execution receipt mismatch')
            require(record['binary_sha256']==binding['binaries'][name]['sha256'] and record['command']==[str(package/name),'--test-threads=1'], 'executed target mismatch')
            folder='veil-recordings' if name=='test-test-veil_live' else 'loyalty-recordings' if name=='test-test-veil_loyalty_live' else None
            actual={str(p.relative_to(execution)):sha(p) for p in (execution/folder).rglob('*') if p.is_file()} if folder else {}
            require(record['exports']==actual,'incomplete or changed exported recording inventory')
            if folder:
                expected_exports={folder+'/'+seat+'/'+file for seat in ('One','Two') for file in ('ordinary.json','rejected-inspected.json','counts.json')}
                require(set(actual)==expected_exports,'both-seat exports missing')
                for seat in ('One','Two'):
                    directory=execution/folder/seat
                    require((directory/'ordinary.json').read_bytes()==(directory/'rejected-inspected.json').read_bytes(),'inspection/rejection changed recording')
                    require(read(directory/'counts.json')['restricted_choices']>0,'private/counter decisions absent')

            log=execution/(name+'.log')
            require(record['log_sha256']==sha(log), 'execution log changed')
            checked=outcome(name,log.read_text(),record['exit_code'])
            require(checked['passed'], 'actual test failure/incomplete results '+name)
            if name.startswith('test-test-'):
                require(checked['tests_passed']>0, 'zero integration tests')
            rows[name]=dict(**checked,execution_receipt_sha256=sha(execution/(name+'.receipt.json')),binary_sha256=record['binary_sha256'],log_sha256=sha(log))
        shutil.copy2(Path(__file__),out/'checker.py')
        result=dict(protected_spell_witnesses=witness_rows,all_executed_targets_passed=True,tests_passed=sum(r['tests_passed'] for r in rows.values()),targets=rows,package_sha256=sha(package/'receipt.json'),execution_receipt_sha256=sha(execution/'receipt.json'),original_runner_all_passed=original['all_passed'],retained_orchestration_failure=read(execution/'failure.json') if (execution/'failure.json').exists() else None,checker_sha256=sha(Path(__file__)),outcome_checker_sha256=sha(ROOT/'tools/run_veil_hosts.py'),whole_card_qualified=False,manual_graphical_acceptance=False,focus_isolation=context['focus_isolation'])
        save(out/'comparison.json',result)
        return result
    except Exception as error:
        save(out/'failure.json',dict(accepted=False,error=type(error).__name__,message=str(error)))
        raise


if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('package',type=Path)
    parser.add_argument('execution',type=Path)
    parser.add_argument('output',type=Path)
    args=parser.parse_args()
    print(json.dumps(verify(args.package.resolve(),args.execution.resolve(),args.output.resolve()),indent=2))
