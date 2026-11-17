"""V2 trace run. Native BUILD authorization required; fresh attempts only."""
import argparse
import json
import shutil
from pathlib import Path
import run_m03c_originals as base
from compare_damage_scenarios import ROOT, sha
from prepare_r01_native import save

GENERATED={'Mage.Tests/db/cards.h2.mv.db','Mage.Tests/db/cards.h2.trace.db','Mage.Tests/magetest.log','Mage.Tests/magetestErrors.log'}

def source_inventory(directory):
    # mage/target is a Java SOURCE package, not Maven output. Exclude a target
    # directory only when its parent is a Maven module (contains pom.xml).
    result={}
    for p in sorted(directory.rglob('*')):
        if not p.is_file(): continue
        if any(a.name=='target' and (a.parent/'pom.xml').is_file() for a in p.parents if a!=directory): continue
        result[str(p.relative_to(directory))]=sha(p)
    return result

def source_unchanged(directory, expected):
    actual=source_inventory(directory)
    return all(actual.get(p)==h for p,h in expected.items()) and set(actual)-set(expected)<=GENERATED

CLASS = 'MagicAiM03CCombatTraceTest'
CLASSES = [
 'Mage.Tests/target/test-classes/org/mage/test/magicai/'+CLASS+'.class',
 'Mage.Tests/target/test-classes/org/mage/test/magicai/'+CLASS+'$RecordingPlayer.class',
 'Mage.Tests/target/test-classes/org/mage/test/magicai/'+CLASS+'$CombatWatcher.class',
 'Mage.Tests/target/test-classes/org/mage/test/cards/battle/BattleDuelTest.class',
 'Mage.Tests/target/test-classes/org/mage/test/player/TestPlayer.class',
 'Mage/target/classes/mage/game/combat/CombatGroup.class',
 'Mage/target/classes/mage/game/turn/CombatDamageStep.class',
 'Mage/target/classes/mage/game/combat/Combat.class',
 'Mage/target/classes/mage/game/permanent/PermanentImpl.class',
 'Mage/target/classes/mage/players/PlayerImpl.class',
 'Mage/target/classes/mage/game/GameImpl.class',
 'Mage/target/classes/mage/game/turn/Phase.class',
 'Mage/target/classes/mage/game/permanent/token/KnightToken.class',
 'Mage.Tests/target/test-classes/org/mage/test/cards/battle/BattleBaseTest.class',
 'Mage.Sets/target/classes/mage/cards/i/InvasionOfBelenon.class',
 'Mage.Sets/target/classes/mage/cards/g/GrizzlyBears.class',
]

def run(out, attempt):
    base.CLASS=CLASS
    base.inventory=source_inventory
    base.check_snapshot=source_unchanged
    code=base.run(out,'xmage',attempt)
    dest=out/'runs/xmage'/attempt
    source=out/'xmage'
    shutil.copy2(Path(__file__),dest/'trace-runner.py')
    for path in CLASSES:
        if (source/path).is_file():
            frozen=dest/'frozen-classes'/path;frozen.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(source/path,frozen)
    receipt=dict(base_receipt_sha256=sha(dest/'receipt.json'),runner_sha256=sha(Path(__file__)),
                 base_runner_sha256=sha(ROOT/'tools/run_m03c_originals.py'),
                 classes={p:sha(source/p) for p in CLASSES if (source/p).is_file()},
                 source=str(source),format='m03c-intermediate-v2')
    save(dest/'trace-receipt.json',receipt)
    return code or (0 if len(receipt['classes'])==len(CLASSES) else 1)

if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('output',type=Path);p.add_argument('--attempt',required=True)
    a=p.parse_args();raise SystemExit(run(a.output.resolve(),a.attempt))
