"""Normalize observed engine IDs, never change original method behavior."""
import json
from pathlib import Path
from compare_damage_scenarios import ROOT,sha
PHASE={'Upkeep':'Upkeep','Precombat Main':'PrecombatMain','Draw':'Draw','Begin Combat':'BeginningCombat','Declare Attackers':'DeclareAttackers','Declare Blockers':'DeclareBlockers','Combat Damage':'CombatDamage','End Combat':'EndCombat','Postcombat Main':'PostcombatMain','End Turn':'End'}
def project(row):
    stack=[]
    for s in row['stack']:
        loyalty=s['kind']=='LoyaltyAbility';rule=s['rule']
        stack.append(dict(card='Liliana Vess' if loyalty else 'Veil of Summer',controller=s['controller'],kind='loyalty' if loyalty else 'spell',mode=('+1' if rule.startswith('+1:') else '-2') if loyalty else 'spell',targets=s['targets']))
    battle=sorted(row['battlefield'],key=lambda o:(o['owner'],o['card'],o['controller']))
    return dict(turn=row['turn'],phase=PHASE[row['phase']],battlefield=battle,hands=row['hands_test_inspector_only'],graveyards=row['graveyards'],libraries=row['libraries_test_inspector_only'],stack=stack,discard_targets=row['liliana_discard_targets'])
def ai_decisions(trace):
    """Extract observed public announcements, including native AI ordering."""
    actions=[];seen=set()
    if trace['original_method']!='test_AI_MustTargetOnlyValid_2':return actions
    for row in trace['checkpoints']:
        for spell in row['stack']:
            if spell['kind']=='LoyaltyAbility' and 'loyalty' not in seen:
                assert spell['controller']=='One' and spell['rule'].startswith('-2:') and not spell['targets']
                actions.append(dict(actor='One',action='ActivateLoyalty',ability=1));seen.add('loyalty')
        if any(o['card']=='Swamp' and o['owner']=='One' for o in row['battlefield']) and 'land' not in seen:
            actions.append(dict(actor='One',action='PlayLand',card='Swamp'));seen.add('land')
    assert seen=={'loyalty','land'}
    return actions

def prepare(native,out):
    out.mkdir(parents=True,exist_ok=False)
    for path in (native/'results').glob('*.json'):
        trace=json.loads(path.read_text());require=trace['original_assertions_passed'];assert require
        data=dict(original_method=trace['original_method'],native_trace_sha256=sha(path),native_receipt_sha256=sha(native/'receipt.json'),source_contract_sha256=sha(ROOT/'fixtures/veil-original/contracts'/path.name),initial=trace['checkpoints'][0],native_operations_test_inspector_only=trace['operations_test_inspector_only'],observed_ai_decisions=ai_decisions(trace),expected=[project(r) for r in trace['checkpoints']],attribution='Executed pinned original through unchanged super method. Private fields are inspector-only. Rust replays observed native actions, not local-policy equivalence.')
        (out/path.name).write_text(json.dumps(data,indent=2)+'\n')
if __name__=='__main__':
    import argparse
    p=argparse.ArgumentParser();p.add_argument('native',type=Path);p.add_argument('output',type=Path);a=p.parse_args();prepare(a.native,a.output)
