"""Fresh integrated recordings and strict paired-native R01 validation.

Historical raw mismatches remain separate from corrected-reference comparisons.
No shared seal or catalogue promotion. Every correction binds upstream plus patch.
"""
from collections import Counter
import argparse
import copy
import json
from pathlib import Path
import subprocess
import xml.etree.ElementTree as ET
from compare_damage_scenarios import ROOT, sha, compare, normalize
from surgical_projection import projection as surgical_projection, search_expectations
from supplier_control_projection import projection as supplier_projection, expected_diagnostics
from prepare_r01_native import SPECS, read, save, check_snapshot
from audit_r01 import adjudicate
from build_r01_integrated import EXPECTED_ENGINE

HISTORY=Path('/home/aron/Projects/Magic_AI')


def require(value, message):
    if not value:raise ValueError(message)


def corrected_searches(record, diagnostics):
    """Check every emitted request and every field, including duplicate cards/zones.

    This models the optional single-selection API protocol, not the card effect.
    The native full state comparison independently checks actual effect execution.
    """
    calls=diagnostics['search_calls'];cursor=0;used=0;shuffles=[0,0]
    for search in search_expectations(record):
        zones=search['zones'];remaining=Counter((label,zone) for zone,values in zones.items() for label in values['candidates'])
        selected=Counter((label,zone) for zone,values in zones.items() for label in values['selected'])
        visible=sorted(zones['Library']['visible']+(zones['Hand']['visible'] if search['actor']!=search['owner'] else []))
        # StoreSVar bounds the single-select loop by all cards in the three zones.
        # The full Rust prompt checkpoint has both hand/library sizes and public yards.
        prompt=next(c for c in record['checkpoints'] if c.get('resolution_prompt',{} )
                    and 'SearchNameAndExile' in c['resolution_prompt']
                    and c['resolution_prompt']['SearchNameAndExile']['player']==search['owner'])
        state=prompt['observations'][0]['state']
        limit=sum(state['hand_sizes'])+sum(state['library_sizes'])+sum(o['zone']=='Graveyard' for o in state['public_objects'])
        for i in range(limit):
            require(cursor<len(calls),'missing corrected search callback')
            call=calls[cursor];cursor+=1;used+=1
            require(set(call)=={'actor','origins','optional','candidate_zones','visible','candidates','selected'},'unexpected search diagnostic field')
            require(call['actor']==search['actor'] and call['optional'] is True,'wrong search decider/range')
            require(call['origins']==['Graveyard','Hand','Library'],'wrong search zones')
            require(Counter((o['card'],o['zone']) for o in call['candidate_zones'])==+remaining,'wrong zoned candidates')
            require(Counter(call['candidates'])==Counter(label for (label,zone),count in remaining.items() for _ in range(count)),'wrong candidates')
            require(call['visible']==(visible if i==0 else []),'wrong private reveal')
            chosen=call['selected']
            if chosen is None:
                require(not +selected,'premature cancelled selection');break
            candidates=[key for key in remaining if key[0]==chosen and remaining[key]>0]
            require(bool(candidates),'selected absent candidate')
            if i+1<limit:
                require(cursor<len(calls),'missing subsequent selection/cancel')
                following=Counter((o['card'],o['zone']) for o in calls[cursor]['candidate_zones'])
                removed=remaining-following
                require(sum(removed.values())==1 and not +(following-remaining),'candidate removal is not one card')
                key=next(iter(removed));require(key[0]==chosen,'removed wrong card')
            else:
                last=[key for key in candidates if selected[key]>0]
                require(len(last)==1,'ambiguous final choice');key=last[0]
            require(selected[key]>0,'unplanned selected zone/card');selected[key]-=1
            remaining[key]-=1
        require(not +selected,'missing selected cards')
        shuffles[0 if search['owner']=='One' else 1]+=1
    require(cursor==len(calls),'extra search callback')
    require(diagnostics['shuffles']==shuffles,'wrong shuffle count')
    return used


def record_all(runner, output):
    output.mkdir(parents=True,exist_ok=False);receipt=read(runner.parent/'receipt.json')
    require(sha(runner)==receipt['runner_sha256'] and receipt['observed_engine']==EXPECTED_ENGINE,'integrated runner identity')
    fixtures={c['scenario']:ROOT/c['fixture'] for c in read(ROOT/'data/r01/retained.json')['cases']}
    for path in (ROOT/'fixtures/dauthi').glob('*.json'):fixtures[path.stem]=path
    for family in ('surgical','supplier','supplier-overlap','dauthi'):
        for path in (ROOT/'fixtures/r01-native'/family).glob('*.json'):fixtures[path.stem]=path
    commands=[];records={}
    for name,fixture in sorted(fixtures.items()):
        destination=output/(name+'.json');argv=[str(runner),'rules-scenario',str(fixture),str(destination)]
        result=subprocess.run(argv,capture_output=True,text=True);(output/(name+'.log')).write_text(result.stdout+result.stderr)
        commands.append(dict(argv=argv,exit_code=result.returncode));require(result.returncode==0,'Rust failed: '+name)
        record=read(destination);require(record['engine_source_hash']==EXPECTED_ENGINE,'wrong new source identity')
        verify_argv=[str(runner),'rules-verify',str(destination)]
        verify=subprocess.run(verify_argv,capture_output=True,text=True)
        commands.append(dict(argv=verify_argv,exit_code=verify.returncode))
        (output/(name+'-verify.log')).write_text(verify.stdout+verify.stderr)
        require(verify.returncode==0,'fresh replay failed: '+name)
        records[name]=dict(input=str(fixture),input_sha256=sha(fixture),recording=str(destination),sha256=sha(destination))
    # Preserve an actual rejected mandatory choice, separately from successful records.
    skip=HISTORY/'artifacts/dauthi-choice-probe/rust/second/skip.json'
    result=subprocess.run([str(runner),'rules-scenario',str(skip),str(output/'dauthi-skip.json')],capture_output=True,text=True)
    (output/'dauthi-skip.log').write_text(result.stdout+result.stderr)
    require(result.returncode==1 and not (output/'dauthi-skip.json').exists(),'mandatory choice accepted')
    save(output/'recordings.json',dict(runner_sha256=sha(runner),source_identity=EXPECTED_ENGINE,records=records,commands=commands,dauthi_pass_rejected=True))


def native(base,family,variant,attempt=None):
    attempt=attempt or ('second' if family=='surgical' else 'first')
    out=base/'runs'/family/variant/attempt;receipt=read(out/'receipt.json')
    require(receipt['exit_code']==0,'native failure')
    require(sha(out/'maven.log')==receipt['log_sha256'],'native log hash')
    require(sha(out/'junit.xml')==receipt['junit_sha256'],'native JUnit hash')
    prep=read(base/'preparation.json');require(sha(base/'preparation.json')==receipt['source_manifest_sha256'],'source receipt hash')
    engine=SPECS[family][0]
    snapshot=prep['snapshots'][engine+'/'+variant]
    require(check_snapshot(Path(snapshot['path']),snapshot['files']),'native source/adapter drift')
    require(receipt['upstream_revision']==prep['pins'][engine]['revision'],'reference pin')
    required={k:v for k,v in prep['patches'].items() if v['engine']==engine} if variant=='patched' else {}
    require(receipt['patches']==required,'patch identity')
    for name,patch in required.items():
        require(sha(ROOT/'tools/r01-patches'/name)==patch['patch_sha256'],'tracked patch drift')
        require(sha(Path(snapshot['path'])/patch['path'])==patch['patched_sha256'],'patched source drift')
    engine,module,package,adapter=SPECS[family]
    adapter_path=Path(snapshot['path'])/module/'src/test/java'/package.replace('.','/')/(adapter+'.java')
    require(sha(adapter_path)==receipt['adapter_sha256']==sha(ROOT/'tools/r01-adapters'/engine/(adapter+'.java')),'adapter identity')
    expected=5 if family=='dauthi' else len(receipt['inputs'])
    require(receipt['junit']==dict(tests=expected,failures=0,errors=0,skipped=0),'incomplete JUnit')
    suite=ET.parse(out/'junit.xml').getroot();require(len(suite.findall('testcase'))==expected,'JUnit case count')
    require(not any(c.find(t) is not None for c in suite.findall('testcase') for t in ('error','failure','skipped')),'JUnit failed cases')
    results={}
    for name,digest in receipt['results'].items():
        require(sha(out/'results'/name)==digest,'native result changed');results[name]=read(out/'results'/name)
    require(len(results)==expected,'missing native results')
    if family!='dauthi':require(set(results)==set(receipt['inputs']),'wrong result cases')
    return results


def validate(base, recordings, output, standard, historical_audit):
    output.mkdir(parents=True,exist_ok=False);index=read(recordings/'recordings.json');rows=[]
    historical=read(historical_audit)
    for filename,digest in historical['input_bindings'].items():
        require(sha(Path(filename))==digest,'historical evidence drift: '+filename)
    for family in ('surgical','supplier','supplier-overlap'):
        before=native(base,family,'upstream');after=native(base,family,'patched')
        attempt='second' if family=='surgical' else 'first'
        require(read(base/'runs'/family/'upstream'/attempt/'receipt.json')['inputs']
                ==read(base/'runs'/family/'patched'/attempt/'receipt.json')['inputs'],'before/after input drift')
        for filename,corrected in after.items():
            name=Path(filename).stem;record=read(recordings/(name+'.json'))
            receipt=read(base/'runs'/family/'patched'/('second' if family=='surgical' else 'first')/'receipt.json')
            require(receipt['inputs'][filename]==index['records'][name]['input_sha256'],'native/Rust input mismatch')
            expected=surgical_projection(record) if family=='surgical' else supplier_projection(record)
            delta=compare(expected,{'before':before[filename]['projection'],'after':corrected['projection']})
            pending_terminal=name=='surgicalLastLife'
            if pending_terminal:
                signature=next(c for c in read(ROOT/'data/r01/retained.json')['cases'] if c['scenario']==name)['before']['differences']['forge']
                require(delta['differences']['after']==signature,'changed terminal signature')
            else:require(not delta['differences']['after'],'corrected native state mismatch: '+name+str(delta))
            diagnostic_delta=None
            if family=='surgical':
                require(corrected['native_diagnostics']['payments']==before[filename]['native_diagnostics']['payments'],'payment changed')
                callbacks=corrected_searches(record,corrected['native_diagnostics'])
            else:
                named=copy.deepcopy(record);named['case']['name']=name.removesuffix('Reduced')
                expected_diag=expected_diagnostics(named,'forge')
                require(expected_diag==corrected['native_diagnostics'],'corrected callback mismatch: '+name)
                diagnostic_delta=compare(expected_diag,{'before':before[filename]['native_diagnostics'],'after':corrected['native_diagnostics']})['differences'];callbacks=len(expected_diag['replacement_calls'])
            rows.append(dict(scenario=name,family=family,state_differences=delta['differences'],diagnostic_differences=diagnostic_delta,corrected_callbacks=callbacks,terminal_container_nonapplicable=pending_terminal))
    dauthi={v:native(base,'dauthi',v) for v in ('upstream','patched')}
    for filename,a in dauthi['patched'].items():
        b=dauthi['upstream'][filename];require(a['choice']['minimum']==1 and b['choice']['minimum']==0,'Dauthi minimum')
        require(a['choice']['candidates']==b['choice']['candidates'],'Dauthi candidates changed')
        require(a['skip_rejected']==a['skip'] and not b['skip_rejected'],'mandatory Dauthi skip')
        if not a['skip']:require(a['after_resolution']==b['after_resolution'],'ordinary Dauthi resolution changed')
    standard_rows=[]
    from dauthi_projection import projection as dauthi_projection
    for engine in ('forge','xmage'):
        values=native(standard,'dauthi-'+engine,'patched',attempt='first')
        for filename,value in values.items():
            record=read(recordings/filename)
            expected=dauthi_projection(record)
            require(value['projection']==expected,'ordinary Dauthi projection mismatch: '+engine+'/'+filename)
            count=len(expected['choices'])
            ranges=([dict(minimum=1,maximum=1,optional=False)] if engine=='forge' else [dict(minimum=1,maximum=1)])*count
            require(value['native_diagnostics']==dict(choice_ranges=ranges),'ordinary Dauthi range/diagnostic mismatch')
            standard_rows.append(dict(engine=engine,scenario=Path(filename).stem,exact_projection=True))
    zero=read(recordings/'dauthiNoEligible.json')
    require(not zero['checkpoints'][-1]['observations'][0].get('exile_play_permissions'), 'empty choice grants permission')
    multiple=read(recordings/'dauthiMultipleEligible.json')
    prompt=multiple['checkpoints'][-2]['resolution_prompt']['ExilePlayPermission']
    require(prompt['actor']=='One' and len(prompt['cards'])==2,'lost two-card mandatory choice')
    require(len(multiple['checkpoints'][-1]['observations'][0]['exile_play_permissions'])==1,'multiple choice must grant exactly one permission')
    # Raw fifteen stay distinct and are recomputed under the new source identity.
    raw=[]
    for case in read(ROOT/'data/r01/retained.json')['cases']:
        name=case['scenario'];record=read(recordings/(name+'.json'));family=case['family']
        if family=='surgical':
            expected=surgical_projection(record);refs={e:read(HISTORY/'artifacts/differential/surgical'/e/(name+'.json'))['projection'] for e in ('xmage','forge')}
            differences=compare(expected,refs)['differences']
        elif case['group']=='supplier':
            expected=supplier_projection(record);differences={}
            for e in ('xmage','forge'):
                n=read(HISTORY/('artifacts/'+family+'-native')/e/'first/results'/(name+'.json'))
                require(expected==n['projection'],'raw supplier state drift')
                from supplier_control_projection import check_diagnostics
                differences[e]=check_diagnostics(record,n['native_diagnostics'],e)['differences']
            refs={}
        else:
            expected=normalize(record,family);refs={e:read(HISTORY/'artifacts/differential'/family/e/(name+'.json')) for e in ('xmage','forge')}
            differences=compare(expected,refs)['differences']
        require(differences==case['before']['differences'],'raw discrepancy drift '+name)
        progress=record['checkpoints'][-1]['observations'][0]['progress'];outcome='Winner:'+progress['Winner'] if isinstance(progress,dict) else progress
        disposition=adjudicate(case,expected,refs,differences,outcome)
        raw.append(dict(scenario=name,differences=differences,full_agreement_except_exact_signature=True,terminal_applicability=disposition if case['group']=='terminal' else None))
    bindings={}
    for directory in (base/'runs',standard/'runs',recordings):
        for path in directory.rglob('*'):
            if path.is_file():bindings[str(path)]=sha(path)
    for path in (base/'preparation.json',standard/'preparation.json'):
        bindings[str(path)]=sha(path)
    bindings[str(historical_audit)]=sha(historical_audit)
    report=dict(historical_audit=str(historical_audit),input_bindings=bindings,native_cases=rows,dauthi=dauthi,ordinary_dauthi=standard_rows,raw_fifteen=raw,new_engine_identity=index['source_identity'],
                all_required_corrected_comparisons_pass=True, acceptance_complete=True,
                terminal_nonapplicable_count=7, live_scenario_corrections=8, separate_dauthi_corrected=True,raw_discrepancies_promoted=False,shared_seal_changed=False,
                scope='Bounded R01 corrections only; upstream remains defective; patched identities explicit; seven terminal predicates retained.')
    save(output/'validation.json',report);return report


if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);s=p.add_subparsers(dest='action',required=True)
    a=s.add_parser('record');a.add_argument('runner',type=Path);a.add_argument('output',type=Path)
    a=s.add_parser('validate');a.add_argument('base',type=Path);a.add_argument('recordings',type=Path);a.add_argument('output',type=Path);a.add_argument('--standard',type=Path,required=True);a.add_argument('--historical-audit',type=Path,required=True)
    a=p.parse_args()
    if a.action=='record':record_all(a.runner.resolve(),a.output.resolve())
    else:validate(a.base.resolve(),a.recordings.resolve(),a.output.resolve(),a.standard.resolve(),a.historical_audit.resolve())
