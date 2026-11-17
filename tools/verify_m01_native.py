"""Fail-closed authored mechanic comparison; no original/card qualification credit."""
import argparse,copy,hashlib,json,tarfile,xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT,sha
from prepare_r01_native import check_snapshot,save
from run_m01_native import SPECS,CLASS
CASES={'blueBlackFixedObjects':9,'partialMultiTarget':5}
CHECKPOINT_FIELDS={'label','objects','candidates','life','stack_size','allocations','mana','library_sizes'}
OBJECT_FIELDS={'key','card','owner','controller','zone','tapped','original_battlefield_identity','colors','types','cost','subtypes','power','toughness','damage'}
def require(value,message):
 if not value:raise ValueError(message)
def read(p):return json.loads(p.read_text())
def differences(a,b,path=''):
 if type(a)!=type(b):return [path+':type']
 if isinstance(a,dict):
  if set(a)!=set(b):return [path+':fields']
  return [p for k in a for p in differences(a[k],b[k],path+'/'+k)]
 if isinstance(a,list):
  if len(a)!=len(b):return [path+':length']
  return [p for i,v in enumerate(a) for p in differences(v,b[i],path+'/'+str(i))]
 return [] if a==b else [path]
def compare_projections(case,projections):
 require(set(projections)=={'rust','forge','xmage'},'all three engines required')
 name=case['name'];require(name in CASES,'unknown case');require(case['contract']==1,'contract version')
 require(case['life']==[20,20] and case['active']=='One' and case['initial_library_sizes']==[2,2],'unsupported initial contract')
 keys=[o['key'] for o in case['objects']];contexts={c['key'] for c in case['contexts']}
 require(len(keys)==len(set(keys)) and len(contexts)==len(case['contexts']),'duplicate fixture identity')
 for engine,projection in projections.items():
  require(set(projection)=={'name','checkpoints'} and projection['name']==name,'projection envelope')
  rows=projection['checkpoints'];require(len(rows)==CASES[name]==len(case['operations'])+1,'checkpoint count')
  for i,row in enumerate(rows):
   require(set(row)==CHECKPOINT_FIELDS,'checkpoint fields')
   require(row['label']==('initial' if i==0 else str(i)+':'+case['operations'][i-1]['op']),'checkpoint order')
   require([o['key'] for o in row['objects']]==keys,'object identities/order')
   require(set(row['candidates'])==contexts,'context set')
   for candidates in row['candidates'].values():require(candidates==sorted(set(candidates)) and set(candidates)<=set(keys)|{'Player:One','Player:Two'},'candidate domain/order')
   for o in row['objects']:require(set(o)==OBJECT_FIELDS,'object fields')
  for actual,spec in zip(rows[0]['objects'],case['objects']):
   for field,value in spec['characteristics'].items():require(actual[field]==value,'initial characteristic '+engine+':'+spec['key']+':'+field)
   require(actual['card']==spec['card'] and actual['owner']==spec['owner']==actual['controller'] and actual['zone']==spec['zone'] and actual['tapped'] is False and actual['damage']==0 and actual['original_battlefield_identity']==(spec['zone']=='Battlefield'),'initial state '+engine+':'+spec['key'])
  require(rows[0]['life']==case['life'] and rows[0]['stack_size']==0 and rows[0]['allocations']==[] and rows[0]['mana']==[[0]*6,[0]*6] and rows[0]['library_sizes']==case['initial_library_sizes'],'initial life/stack/decision')
  if name=='partialMultiTarget':
   for row in rows[1:]:require(row['allocations']==case['operations'][0]['assignments'],'committed allocation/input mismatch')
 for engine in ('forge','xmage'):
  delta=differences(projections['rust'],projections[engine]);require(not delta,engine+' mismatch '+str(delta[:10]))
 return {'scenario':name,'exact':True,'checkpoints':len(projections['rust']['checkpoints']),'candidate_sets':sum(len(r['candidates']) for r in projections['rust']['checkpoints']),'input_scope':case['attribution']}
def pristine_archive(base,engine,files,expected):
 archive=base/(engine+'.tar');require(sha(archive)==expected['archive_sha256'],'native archive changed');count=0
 with tarfile.open(archive) as t:
  for m in t:
   if not m.isfile() or 'target' in Path(m.name).parts:continue
   digest=hashlib.sha256(t.extractfile(m).read()).hexdigest();require(files.get(m.name)==digest,'nonpristine native source: '+m.name);count+=1
 require(count>1000,'incomplete source archive');return dict(archive_sha256=sha(archive),original_files_checked=count)
def native(base,engine,attempt):
 out=base/'runs'/engine/attempt;r=read(out/'receipt.json');pins=read(ROOT/'data/reference-engines.json');prep=read(base/'preparation.json')
 require(r['exit_code']==0 and r['sources_unchanged'] is True,'native execution/source failure')
 require(r['pin']==prep[engine] and r['pin']['revision']==pins[engine]['revision'],'native pin')
 require(r['log_sha256']==sha(out/'maven.log') and r['junit_sha256']==sha(out/'junit.xml'),'native log/JUnit changed')
 require(r['junit']==dict(tests=2,failures=0,errors=0,skipped=0),'native incomplete/skipped JUnit')
 suite=ET.parse(out/'junit.xml').getroot();require(len(suite.findall('testcase'))==2 and not any(c.find(tag) is not None for c in suite.findall('testcase') for tag in ('error','failure','skipped')),'JUnit case integrity')
 expected={p.name:sha(p) for p in (ROOT/'fixtures/m01-native').glob('*.json')};require(r['inputs']==expected and set(r['results'])==set(expected),'native input/result set')
 for name,digest in expected.items():require(sha(out/'inputs'/name)==digest,'native input changed')
 adapter=ROOT/'tools/m01-adapters'/engine/(CLASS+'.java');require(r['adapter_sha256']==sha(adapter)==sha(out/adapter.name),'native adapter identity')
 require(r['source_manifest_sha256']==sha(out/'sources.json'),'native source manifest changed');files=read(out/'sources.json');require(check_snapshot(base/engine,files),'native source drift after execution')
 module,package=SPECS[engine];require(files[module+'/src/test/java/'+package.replace('.','/')+'/'+adapter.name]==sha(adapter),'source manifest adapter binding')
 pristine=pristine_archive(base,engine,files,r['pin'])
 result={}
 for name,digest in r['results'].items():require(sha(out/'results'/name)==digest,'native result changed');result[Path(name).stem]=read(out/'results'/name)
 classes={}
 for directory in [base/engine/module/'target/test-classes',base/engine/('forge-game' if engine=='forge' else 'Mage')/'target/classes']:
  for p in directory.rglob('*.class'):
   if p.name.startswith(CLASS) or p.name in {'SpellAbility.class','TargetImpl.class','PumpEffect.class','DamageDealEffect.class','DamageMultiEffect.class','HexproofBaseAbility.class','HexproofFromBlueAbility.class','GainAbilityControlledEffect.class','GainAbilityControllerEffect.class','CleanupStep.class','PhaseHandler.class'}:classes[str(p.relative_to(base/engine))]=sha(p)
 require(len(classes)>=5,'missing native compiled artifacts')
 return result,dict(receipt=str(out/'receipt.json'),receipt_sha256=sha(out/'receipt.json'),pristine=pristine,compiled_class_sha256=classes)
def verify(base,rust,forge_attempt,xmage_attempt,output):
 output.mkdir(parents=True,exist_ok=False);natives={};bindings={}
 for engine,attempt in [('forge',forge_attempt),('xmage',xmage_attempt)]:natives[engine],bindings[engine]=native(base,engine,attempt)
 rows=[];rust_bindings={}
 core={str(p.relative_to(ROOT)):sha(p) for p in (ROOT/'crates/mtg-core/src').rglob('*.rs') if p.name!='tests.rs' and not p.name.endswith('_tests.rs')}
 for name in CASES:
  path=ROOT/'fixtures/m01-native'/(name+'.json');trace=read(rust/(name+'.json'));require(trace['input_sha256']==sha(path),'Rust input identity');require(trace['compiled_core_sources']==core,'Rust compiled core differs from current core');require(trace['compiled_probe_sha256']==sha(ROOT/'crates/mtg-core/src/game/targeting_shared_native_tests.rs'),'Rust compiled probe identity');require(len(trace['snapshot_hashes'])==CASES[name] and all(len(h)==64 for h in trace['snapshot_hashes']),'Rust trace checkpoints')
  rows.append(compare_projections(read(path),{'rust':trace['projection'],'forge':natives['forge'][name],'xmage':natives['xmage'][name]}));rust_bindings[name]=dict(path=str(rust/(name+'.json')),sha256=sha(rust/(name+'.json')),input_sha256=sha(path),definitions_sha256=trace['definitions_sha256'])
 report=dict(status='authored mechanic comparisons exact in all three engines',whole_card_or_deck_qualified=False,original_translation_credit=False,contract=1,cases=rows,native_bindings=bindings,rust_bindings=rust_bindings,compiled_core_sources=core,limitations=['Predicate-only source fixtures reproduce declared printed characteristics and target domains; their spell bodies are not card implementations.','Blue/black invokes native Veil targeting clause only; red grant is an authored GainAbility/Pump component, not Veil text.','Trace outputs are test-only mechanic checkpoints, not production rules recordings. Existing schema42 host replay evidence remains separate.'])
 save(output/'comparison.json',report);return report
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('base',type=Path);p.add_argument('rust',type=Path);p.add_argument('output',type=Path);p.add_argument('--forge-attempt',required=True);p.add_argument('--xmage-attempt',required=True);a=p.parse_args();print(json.dumps(verify(a.base.resolve(),a.rust.resolve(),a.forge_attempt,a.xmage_attempt,a.output.resolve())['cases'],indent=2))
