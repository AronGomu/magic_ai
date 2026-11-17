"""Check exact-original preparation without compiling or claiming translations.
Semantic witness checks are NOT execution provenance; M03/companions and an exact
runtime comparison verifier remain hard blockers. Reads historical evidence only.
"""
import argparse,copy,hashlib,json,re
from pathlib import Path
from compare_damage_scenarios import ROOT,sha
from verify_m01_native import require,read
from verify_veil_original import validate_receipt,HEXPROOF
from prepare_r01_native import save
REQUIRED={'veilOfSummerOpponentCantTargetTest','veilOfSummerControllerCanTargetThemselfTest','test_AI_MustTargetOnlyValid_2'}
CONTRACTS=ROOT/'fixtures/veil-original/contracts'

def java_method(source,name):
    start=source.index('public void '+name+'(');brace=source.index('{',start);depth=1;i=brace+1
    while depth:depth+=(source[i]=='{')-(source[i]=='}');i+=1
    return source[start:i]

def java_calls(body):
    clean=re.sub(r'//[^\n]*','',body)
    pattern=r'\b(setStrictChooseMode|addCard|castSpell|activateAbility|aiPlayStep|setStopAt|execute|assertGraveyardCount|assertCounterCount)\s*\('
    result=[]
    for m in re.finditer(pattern,clean):
        i=m.end();start=i;depth=1;quote=False;escape=False
        while depth:
            ch=clean[i]
            if quote:
                if escape:escape=False
                elif ch=='\\':escape=True
                elif ch=='"':quote=False
            elif ch=='"':quote=True
            else:depth+=(ch=='(')-(ch==')')
            i+=1
        out='';quote=False;space=False
        for ch in clean[start:i-1]:
            if ch=='"':quote=not quote
            if ch.isspace() and not quote:space=True;continue
            if space and out:out+=' '
            space=False;out+=ch
        result.append(dict(api=m.group(1),arguments=out))
    return result

def contracts():
    rows={p.stem:read(p) for p in CONTRACTS.glob('*.json')}
    require(set(rows)==REQUIRED,'all three exact-original blockers required')
    return rows

def validate_contract(case,history):
    require(case['name'] in REQUIRED and case==contracts()[case['name']],'unknown/modified contract')
    require(case['contract_kind']=='exact-original-translation-preparation' and case['required_for_original_closure'] is True,'wrong original category/scope')
    require(case['original_translation_credit']==0 and case['whole_card_qualified'] is False,'preparation cannot grant credit')
    pin=read(ROOT/'data/reference-engines.json')['xmage']['revision'];require(case['source']['revision']==pin,'source pin')
    source=history/'.tmp/references/xmage'/case['source']['path'];require(sha(source)==case['source']['sha256'],'source bytes changed')
    body=java_method(source.read_text(),case['original_method']);require(hashlib.sha256(body.encode()).hexdigest()==case['source']['method_sha256'],'method bytes changed')
    calls=java_calls(body);require(case['source_directives']==calls,'setup/timeline/choice directives changed')
    require(case['source_assertions']==[c for c in calls if c['api'].startswith('assert')],'source assertions changed')
    for path,digest in case['harness_sources'].items():require(sha(history/'.tmp/references/xmage'/path)==digest,'harness semantics changed')
    for binding in case['companion_source_bindings'].values():require(sha(history/'.tmp/references/xmage'/binding['path'])==binding['sha256'],'real companion source changed')
    original=case['historical_original'];receipt=original['receipt'];require(sha(history/receipt['path'])==receipt['sha256'],'historical receipt changed')
    r=read(history/receipt['path']);validate_receipt(r,HEXPROOF,root=history)
    require(r['revision']==pin and original['action_trace_recorded'] is False and original['translation_credit']==0,'historical pass is not a translated action trace')
    report=next(x for x in r['reports'] if x['class']==case['original_class'])
    require(case['historical_original']['junit']==dict(path=report['path'],sha256=report['sha256']),'original JUnit binding')
    require(any(c['method']==case['original_method'] and c['status']=='passed' for c in report['cases']),'original method pass missing')
    return dict(name=case['name'],source_and_historical_pass_verified=True,translation_credit=0,execution_verified=False)

def validate_semantic_witness(case,witness,engine):
    """Protocol contract only. Even a conforming witness grants NO execution credit."""
    require(engine in ('xmage','rust'),'not a Forge original')
    require(witness['kind']=='exact-original-runtime-witness','authored fixtures are not originals')
    require(witness['original_class']==case['original_class'] and witness['original_method']==case['original_method'],'wrong original method')
    require(witness['contract_sha256']==sha(CONTRACTS/(case['name']+'.json')),'witness input contract changed')
    require(witness['source_directives']==case['source_directives'],'added/omitted setup, timing or choices')
    require(witness['assertion_results']==[dict(**a,passed=True) for a in case['source_assertions']],'missing/changed original assertions')
    require(witness['execution_mode']=='ordinary-rules' and witness['companion_model']=='real-bounded-Liliana+1/-2','no fake Liliana or fixture transitions')
    require(witness['harness_initial_state_captured'] is True and witness['private_state_visibility']=='actor-only','harness defaults/private information must be captured, not guessed')
    events=witness['events'];require(not any(e['event'] in ('fixture-transition','direct-state-edit','grant-substitute') for e in events),'fixture-only edits cannot translate originals')
    cursor=0
    for requirement in case['trace_requirements']:
        pattern={k:v for k,v in requirement.items() if k!='id'}
        if engine=='rust' and case['name']=='test_AI_MustTargetOnlyValid_2' and 'decision_origin' in pattern:
            pattern['decision_origin']='native-ai-observed-choice-replay'
        matches=[i for i in range(cursor,len(events)) if all(events[i].get(k)==v for k,v in pattern.items())]
        require(matches,'missing/out-of-order actual event '+requirement['id']);cursor=matches[0]+1
    ai=case['native_ai_attribution']
    if ai['mode']=='native-ai-step':
        require(witness['ai_attribution']['historical_action_observed'] is False,'old JUnit did not record -2 action')
        require(witness['ai_attribution']['native_assertion_loyalty']==3 and witness['ai_attribution']['local_bot_equivalence_claim'] is False,'native AI attribution changed')
        if engine=='rust':
            require(witness['ai_attribution']['mode']=='native-ai-observed-choice-replay' and re.fullmatch('[0-9a-f]{64}',witness['ai_attribution'].get('native_witness_sha256','')),'Rust must retain actual native choice provenance; local-policy run is separate')
        else:require(witness['ai_attribution']['mode']=='native-ai-step','native AI cannot be a scripted -2')
    return dict(semantic_contract_conformant=True,execution_verified=False,original_translation_credit=0,whole_card_qualified=False)

def verify(history,output):
    output.mkdir(parents=True,exist_ok=False)
    try:
        disposition=read(ROOT/'data/references/veil-implementation-dispositions.json')
        require(set(disposition['required_exact_methods'])==REQUIRED and disposition['ticket_complete'] is False,'original scope cannot be narrowed/completed')
        rows=[validate_contract(c,history) for c in contracts().values()]
        report=dict(status='exact-original contracts prepared; three runtime translation blockers remain',contracts=rows,blockers=['M03 stable foundational seam must be integrated before VEIL companion runtime edits','Real signed loyalty activation, target-player discard, private search/shuffle/top and bounded Liliana companions are not implemented','Exact original runtime exporters/comparison provenance verifier and ordinary host/replay validation await those seams'],historical_passes_revalidated_only=True,native_ai_action_observed=False,original_translation_credit=0,whole_card_qualified=False,ticket_complete=False,execution_verified=False)
        save(output/'receipt.json',report);return report
    except Exception as e:
        save(output/'failure.json',dict(accepted=False,error=type(e).__name__,message=str(e)));raise
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('--history',type=Path,default=Path('/home/aron/Projects/Magic_AI'));p.add_argument('output',type=Path);a=p.parse_args();print(json.dumps(verify(a.history.resolve(),a.output.resolve()),indent=2))
