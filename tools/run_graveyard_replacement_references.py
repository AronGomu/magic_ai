"""Run original, unmodified tests before implementing graveyard replacements.

This is a bounded inventory from tracked textual references to Rest in Peace,
Leyline of the Void and Dauthi Voidwalker, with the Grist constant use inspected
manually. It is not an exhaustive semantic replacement-test inventory.
"""
import json
import os
import re
import shutil
import subprocess
import time
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha

XMAGE = {
 'abilities/keywords/DiscardTest':['testRestInPeaceAndCycle','testRestInPeaceAndDiscard'],
 'abilities/oneshot/OneShotNonTargetTest':['MuseVesselPermissionEndsOnZoneChangeTest'],
 'abilities/oneshot/counterspell/CardMovementTest':['testCounterWithRestInPeace'],
 'control/ItThatBetraysTest':['testExileItThatBetraysEffect'],
 'copy/LazavDimirMastermindTest':['testCopyCreatureExiled'],
 'copy/PhantasmalImageTest':['test_SelfExploit_SidisiUndeadVizier_Exile'],
 'replacement/LeylineOfTheVoidTest':['testGrindstoneProgenius','testIllgottenGains','testMorbidAbility','testMorbidAbilityWithAwakeningZoneTokens'],
 'single/bok/PatronOfTheNezumiTest':['testEffectWithRIP'],
 'single/eld/SyrKonradTheGrimTest':['leavesOwnGraveyardTriggerTest'],
 'single/mh2/DauthiVoidwalkerTest':['test_FromBattlefield','test_FromStack','test_MakeSureNoTriggerInWrongZones'],
 'single/mh2/GristTheHungerTideTest':['testGristInExile'],
 'single/mir/CinderCloudTest':['testNoDamageWhenWhiteCreatureDoesntDie'],
 'single/rex/IndominusRexAlphaTests':['testIndominusRexAlphaGraveyardMovement'],
 'single/shm/FracturingGustTest':['testWithRestInPeace'],
 'single/zen/KalitasBloodchiefOfGhetTest':['testTokenCreatedOnlyIfTargetDies'],
}
FORGE = {'forge/gamesimulationtests/util/PerfPatchRulesTest':[
 'restInPeace_exilesInsteadOfGraveyard_andStopsWhenGone','randomizedFuzz_cachesStayCoherent']}


def save(path,value):
    with path.open('x') as f:json.dump(value,f,indent=2);f.write('\n')


def run():
    out=ROOT/'artifacts/graveyard-replacement-reference-original';out.mkdir(exist_ok=False)
    pins=json.loads((ROOT/'data/reference-engines.json').read_text())
    receipts=[]
    for engine,mapping,module,prefix in [('xmage',XMAGE,'Mage.Tests','org/mage/test/cards/'),('forge',FORGE,'forge-gui-desktop','')]:
        repo=ROOT/'.tmp/references'/engine
        def check():
            assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=repo,text=True).strip()==pins[engine]['revision']
            assert not subprocess.check_output(['git','diff','--name-only','HEAD'],cwd=repo,text=True)
        check();directory=out/engine;directory.mkdir();sources={};expected={};selected=[]
        for cls,methods in mapping.items():
            relative=module+'/src/test/java/'+prefix+cls+'.java';source=repo/relative
            raw=source.read_text();fqcn=prefix.replace('/','.')+cls.replace('/','.')
            for method in methods:
                assert re.search(r'\bvoid\s+'+re.escape(method)+r'\s*\(',raw),method
            dest=directory/'sources'/relative;dest.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(source,dest)
            sources[relative]={'original_sha256':sha(source),'archive':str(dest.relative_to(ROOT)),'archive_sha256':sha(dest)}
            expected[fqcn]=methods;selected.append(cls.split('/')[-1]+'#'+'+'.join(methods))
        license_file=repo/('LICENSE.txt' if engine=='xmage' else 'LICENSE');shutil.copy2(license_file,directory/license_file.name)
        command=[str(ROOT/'.tmp/toolchains/apache-maven-3.9.11/bin/mvn'),'-B','-ntp','-Dmaven.repo.local='+str(ROOT/'.tmp/m2'),'-pl',module,'-am','-Dtest='+','.join(selected),'-Dsurefire.failIfNoSpecifiedTests=false','-Djava.awt.headless=true','test']
        context={'engine':engine,'revision':pins[engine]['revision'],'sources':sources,'expected':expected,'command':command,
                 'license':str((directory/license_file.name).relative_to(ROOT)),'license_sha256':sha(directory/license_file.name)}
        save(directory/'run-context.json',context);started=time.time()
        with (directory/'maven.log').open('x') as f:
            result=subprocess.run(command,cwd=repo,env={**os.environ,'MAVEN_OPTS':'-Xmx4g'},stdout=f,stderr=subprocess.STDOUT)
        check();reports=[];observed=[]
        for cls,methods in expected.items():
            report=repo/module/'target/surefire-reports'/('TEST-'+cls+'.xml')
            if not report.exists() or report.stat().st_mtime<started-2:
                reports.append({'class':cls,'missing_fresh_report':True});continue
            dest=directory/report.name;shutil.copy2(report,dest);root=ET.parse(dest).getroot()
            cases=[]
            for case in root.findall('testcase'):
                status=next((tag for tag in ('failure','error','skipped') if case.find(tag) is not None),'passed')
                cases.append({'method':case.attrib['name'],'status':status})
            observed += [(cls,c['method']) for c in cases]
            reports.append({'class':cls,'path':str(dest.relative_to(ROOT)),'sha256':sha(dest),'cases':cases})
        required={(cls,m) for cls,methods in expected.items() for m in methods}
        receipt={**context,'exit_code':result.returncode,'log_sha256':sha(directory/'maven.log'),'reports':reports,
                 'missing_cases':sorted(required-set(observed)),'unexpected_cases':sorted(set(observed)-required),
                 'duplicate_cases':len(observed)-len(set(observed)),'tracked_sources_unchanged':True}
        save(directory/'receipt.json',receipt);receipts.append(receipt)
        print(engine,'exit',result.returncode,'observed',len(observed),'expected',len(required),flush=True)
    save(out/'summary.json',{'scope':__doc__.strip(),'receipts':{r['engine']:{'path':str((out/r['engine']/'receipt.json').relative_to(ROOT)),'sha256':sha(out/r['engine']/'receipt.json')} for r in receipts},
                            'local_implementation_complete':False,'full_goal_complete':False})

if __name__=='__main__':run()
