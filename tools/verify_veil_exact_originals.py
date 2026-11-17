"""Executed exact-original method evidence; preserves the illegal native helper discrepancy.
Never grants whole-card qualification or substitutes authored grants/fixture edits.
"""
import argparse,json,tarfile,shutil,xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT,sha
from prepare_r01_native import check_snapshot,save
from verify_m01_native import require,pristine_archive,differences
from run_veil_exact_originals import CLASSES
from run_veil_exact_rust import sources,PROBE,COMMAND,TEST
from veil_exact_projection import project,ai_decisions
from veil_opponent_disposition import DISPOSITION,adjudicate,helper_pins
METHODS={'veilOfSummerControllerCanTargetThemselfTest','veilOfSummerOpponentCantTargetTest','test_AI_MustTargetOnlyValid_2'}
def read(p):return json.loads(p.read_text())
def required_loaded_classes(method):
 cls='MagicAiVeilAIOriginalTest' if method=='test_AI_MustTargetOnlyValid_2' else 'MagicAiVeilPlayerOriginalTest'
 observer='org.mage.test.magicai.'+cls
 return {observer,observer+'$RecordingPlayer','org.mage.test.player.TestComputerPlayer7','mage.player.ai.ComputerPlayer7','mage.cards.v.VeilOfSummer','mage.cards.v.VeilOfSummerCondition','mage.cards.v.VeilOfSummerWatcher','mage.cards.v.VeilOfSummerEffect','mage.watchers.Watchers','mage.game.GameState','mage.abilities.effects.common.DrawCardSourceControllerEffect','mage.abilities.effects.common.continuous.GainAbilityControllerEffect','mage.abilities.effects.common.CantBeCounteredControlledEffect','mage.abilities.effects.common.continuous.GainAbilityControlledEffect','mage.target.TargetImpl','mage.game.stack.Spell','mage.game.turn.CleanupStep','mage.game.turn.UntapStep','mage.players.PlayerImpl','mage.target.common.TargetCardInLibrary','mage.cards.CardsImpl','mage.players.PlayerImpl','mage.target.common.TargetCardInLibrary','mage.cards.CardsImpl','mage.cards.l.LilianaVess','mage.abilities.LoyaltyAbility','mage.abilities.costs.common.PayLoyaltyCost','mage.abilities.effects.common.discard.DiscardTargetEffect','mage.abilities.effects.common.search.SearchLibraryPutOnLibraryEffect','org.mage.test.cards.targets.HexproofPlayerTest','org.mage.test.cards.abilities.keywords.HexproofTest'}

def check_loaded(method,loaded,class_files):
 require(set(loaded)==required_loaded_classes(method),'incomplete/extra original loaded-class inventory')
 for cls,value in loaded.items():
  require(any(sha(p)==value for p in class_files.get(cls,[])),'loaded original class changed '+cls)

def native(base,attempt):
 out=base/'runs'/attempt;r=read(out/'receipt.json');ctx=read(out/'context.json');files=read(out/'sources.json');pins=read(ROOT/'data/reference-engines.json')
 require(r['exit_code']==0 and r['sources_unchanged'] is True,'native original execution/source failed')
 require(all(r[k]==v for k,v in ctx.items()),'native context changed')
 expected_command=[str(Path('/home/aron/Projects/Magic_AI/.tmp/toolchains/apache-maven-3.9.11/bin/mvn')),'-B','-ntp','-o','-Dmaven.repo.local='+str(base/'m2'),'-pl','Mage.Tests','-am','-Dtest='+','.join(c+'#'+'+'.join(ms) for c,ms in CLASSES.items()),'-Dsurefire.failIfNoSpecifiedTests=false','-Djava.awt.headless=true','-Dmagicai.output='+str(out/'results'),'test']
 require(r['command']==expected_command and r['source']==str(base/'xmage'),'native command/source mismatch')
 contracts={p.name:sha(p) for p in (ROOT/'fixtures/veil-original/contracts').glob('*.json')}
 require(r['contracts']==contracts and {p.name:sha(p) for p in (out/'contracts').glob('*.json')}==contracts,'native exact contracts changed')
 require(r['pin']==read(base/'preparation.json')['xmage'] and r['pin']['revision']==pins['xmage']['revision'],'original pin mismatch')
 require(r['log_sha256']==sha(out/'maven.log') and r['source_manifest_sha256']==sha(out/'sources.json') and check_snapshot(base/'xmage',files),'native source/log drift')
 require(set(r['junit'])==set(CLASSES),'both original classes required')
 for cls,methods in CLASSES.items():
  p=out/('TEST-org.mage.test.magicai.'+cls+'.xml');binding=r['junit'][cls];require(sha(p)==binding['sha256'],'JUnit changed');suite=ET.parse(p).getroot();require({k:int(suite.attrib[k]) for k in ('tests','errors','failures','skipped')}==dict(tests=len(methods),errors=0,failures=0,skipped=0),'original JUnit skipped/failed');rows=suite.findall('testcase');require({c.attrib['name'] for c in rows}==set(methods) and len(rows)==len(methods),'missing/duplicate original methods');require(all(c.attrib['classname']=='org.mage.test.magicai.'+cls and not any(c.find(k) is not None for k in ('failure','error','skipped')) for c in rows),'JUnit class/result')
  a=ROOT/'tools/veil-original-adapters/xmage'/(cls+'.java');require(sha(a)==sha(out/a.name)==r['adapter_sha256'][a.name],'observer adapter changed')
 archive=pristine_archive(base,'xmage',files,r['pin'])
 with tarfile.open(base/'xmage.tar') as tar:
  original_paths={m.name for m in tar if m.isfile() and 'target' not in Path(m.name).parts}
 allowed={'Mage.Tests/src/test/java/org/mage/test/magicai/'+cls+'.java' for cls in CLASSES}
 require(set(files)-original_paths==allowed,'unexpected additions to pristine original source')
 for cls in CLASSES:
  require(files['Mage.Tests/src/test/java/org/mage/test/magicai/'+cls+'.java']==r['adapter_sha256'][cls+'.java'],'compiled observer source not bound')
 require(set(r['results'])=={m+'.json' for m in METHODS},'three originals required')
 # Bind the classes actually loaded by the observer to this native build.
 class_files={}
 for p in (base/'xmage').rglob('*.class'):
  rel=str(p.relative_to(base/'xmage'))
  for marker in ('/target/classes/','/target/test-classes/'):
   if marker in rel:class_files.setdefault(rel.split(marker,1)[1].removesuffix('.class').replace('/','.'),[]).append(p)
 traces={}
 for name,h in r['results'].items():
  require(sha(out/'results'/name)==h,'native original result changed');t=read(out/'results'/name);require(t['original_method']==Path(name).stem and t['original_assertions_passed'] is True,'super original assertions did not pass')
  check_loaded(Path(name).stem,t['loaded_classes'],class_files)
  require(any(c.startswith('mage.cards.l.LilianaVess') for c in t['loaded_classes']),'real Liliana binary missing')
  if name.startswith('test_AI'):require(t['native_backend_class']=='org.mage.test.player.TestComputerPlayer7' and 'mage.player.ai.ComputerPlayer7' in t['loaded_classes'],'native AI replaced')
  method=Path(name).stem
  operations=t['operations_test_inspector_only']
  if method=='test_AI_MustTargetOnlyValid_2':
   require(operations==[dict(kind=k,actor='One',success=True,selected_test_inspector_only=cards) for k,cards in [('search_chosen',['Mountain']),('shuffle',[]),('top',['Mountain'])]],'actual native search/shuffle/top not observed in order')
  elif method=='veilOfSummerControllerCanTargetThemselfTest':
   require(operations==[dict(kind='discard',actor='One',success=True,selected_test_inspector_only=['Memnite'])],'actual native Memnite discard not observed')
  else:require(operations==[],'opponent original unexpectedly discarded/searched')
  traces[method]=t
 return traces,dict(receipt_sha256=sha(out/'receipt.json'),pristine=archive)
def verify(base,attempt,rust,out):
 out.mkdir(parents=True,exist_ok=False)
 try:
  natives,binding=native(base,attempt);helper_binding=helper_pins(base);r=read(rust/'receipt.json');ctx=read(rust/'context.json')
  require(r['build_exit_code']==r['exit_code']==0 and r['source_unchanged'] is True,'Rust failed/interrupted/source drift')
  require(all(r[k]==v for k,v in ctx.items()) and r['sources']==sources(),'Rust context/source mismatch')
  require(r['cwd']==str(ROOT) and r['run_command']==[str(rust/'test-binary'),TEST,'--exact','--nocapture'],'Rust execution command/cwd mismatch')
  artifacts=[json.loads(line) for line in (rust/'cargo.jsonl').read_text().splitlines() if line.startswith('{')]
  require(any(a.get('reason')=='build-finished' and a.get('success') is True for a in artifacts),'Cargo did not finish successfully')
  candidates=[a for a in artifacts if a.get('reason')=='compiler-artifact' and a.get('target',{}).get('name')=='veil_originals' and a.get('executable') and a.get('profile',{}).get('test')]
  require(candidates==[r['artifact']] and r['artifact']['target']['kind']==['test'] and 'mtg-replay' in r['artifact']['package_id'],'Cargo artifact inventory mismatch')
  require(r['command']==COMMAND and r['artifact']['target']['name']=='veil_originals' and r['artifact']['profile']['test'] is True and 'qualification' in r['artifact']['features'],'wrong Cargo target/features')
  require(r['binary_sha256']==sha(rust/'test-binary') and (rust/'test-binary').read_bytes()[:4]==b'\x7fELF','Rust binary mismatch')
  require(r['cargo_sha256']==sha(rust/'cargo.jsonl') and r['stderr_sha256']==sha(rust/'cargo.stderr') and r['log_sha256']==sha(rust/'tests.log'),'Rust logs changed')
  require('1 passed; 0 failed; 0 ignored;' in (rust/'tests.log').read_text() and TEST+' ... ok' in (rust/'tests.log').read_text(),'Rust exact test absent')
  require(r['probe_sha256']==sha(PROBE)==sha(rust/'probe.rs') and r['runner_sha256']==sha(ROOT/'tools/run_veil_exact_rust.py')==sha(rust/'runner.py'),'Rust probe/runner mismatch')
  require(set(r['inputs'])==set(r['results'])=={m+'.json' for m in METHODS},'original input/output set')
  rows=[]
  for method in sorted(METHODS):
   name=method+'.json';p=ROOT/'fixtures/veil-exact-observed'/name;require(r['inputs'][name]==sha(p)==sha(rust/'inputs'/name),'observed inputs changed');i=read(p);require(i['native_receipt_sha256']==binding['receipt_sha256'] and i['native_trace_sha256']==sha(base/'runs'/attempt/'results'/name),'Rust expected input not bound to executed original')
   require(i['observed_ai_decisions']==ai_decisions(natives[method]),'native AI announcement order changed')
   require(i['native_operations_test_inspector_only']==natives[method]['operations_test_inspector_only'],'native private operation evidence changed')
   contract=ROOT/'fixtures/veil-original/contracts'/name
   require(i['source_contract_sha256']==sha(contract),'original source contract mismatch')
   require(i['expected']==[project(cp) for cp in natives[method]['checkpoints']],'native normalized stages changed')
   require(r['results'][name]==sha(rust/'results'/name),'Rust result changed');t=read(rust/'results'/name);require(t['input_sha256']==sha(p) and t['probe_sha256']==sha(PROBE),'compiled original input/probe changed')
   require(t['recording']['schema']==42 and t['recording']['case']['source']['method']==method and t['recording']['case']['flow']=='BeginningTurns','not an ordinary exact-method recording')
   source=t['recording']['case']['source']; pinned=read(contract)['source']
   require(source['engine']==pinned['engine'] and source['revision']==pinned['revision'] and source['file']==pinned['path'],'recording source attribution mismatch')
   delta=differences(i['expected'],t['projection']);expected_disagreement=method=='veilOfSummerOpponentCantTargetTest'
   disposition=None
   if expected_disagreement:
    disposition=adjudicate(natives[method],i['expected'],t)
    save(out/'harness-adjudication.json',dict(**disposition,helper_binding=helper_binding))
   else:require(not delta and t['exact'] is True,'required exact original diverged '+method+str(delta[:5]))
   rows.append(dict(method=method,native_operations_test_inspector_only=natives[method]['operations_test_inspector_only'],exact=not delta,stages=len(t['projection']),original_translation_credit=0 if delta else 1,harness_disposition=disposition,status=DISPOSITION if expected_disagreement else 'executed bounded exact original native-choice translation',differences=delta[:20],attribution=t['attribution']))
  satisfied=all(c['exact'] or (c['harness_disposition'] and c['harness_disposition']['legal_play_agreement']) for c in rows)
  report=dict(cases=rows,native_binding=binding,helper_binding=helper_binding,rust_receipt_sha256=sha(rust/'receipt.json'),original_translation_credit=sum(c['original_translation_credit'] for c in rows),harness_dispositions=1,original_method_gate_satisfied=satisfied,whole_card_qualified=False,ticket_complete=False,status='proposed parent acceptance in pinned supported model',remaining_blocker=None,scope_waivers=[],qualification_scope='Pinned two-player schema42 printed-color model and the documented bounded interactions; no broader engine/card capability claim.',remaining_review='Parent independent acceptance; genuine model limits and unexercised companion abilities remain documented.')
  report['checker_sha256']=sha(Path(__file__));report['disposition_checker_sha256']=sha(ROOT/'tools/veil_opponent_disposition.py')
  shutil.copy2(Path(__file__),out/'checker.py');shutil.copy2(ROOT/'tools/veil_opponent_disposition.py',out/'disposition_checker.py')
  save(out/'comparison.json',report);return report
 except Exception as e:save(out/'failure.json',dict(accepted=False,error=type(e).__name__,message=str(e)));raise
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('native',type=Path);p.add_argument('rust',type=Path);p.add_argument('output',type=Path);p.add_argument('--attempt',required=True);a=p.parse_args();print(json.dumps(verify(a.native.resolve(),a.attempt,a.rust.resolve(),a.output.resolve()),indent=2))
