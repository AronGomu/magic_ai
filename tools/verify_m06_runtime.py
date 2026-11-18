"""Bind actual paid runtime/replay executions to independent intermediate XMage results."""
import argparse,json,time
from pathlib import Path
from compare_damage_scenarios import ROOT,sha
from prepare_r01_native import check_snapshot
from verify_m01_native import require,pristine_archive,differences
ROOT_EVIDENCE=ROOT/'artifacts/m06-integration'
def read(path):return json.loads(path.read_text())
def rust(execution,results):
 receipt=read(execution/'receipt.json');command=read(execution/'command.json')
 require(receipt['exit_code']==0,'Rust execution failed')
 require(sha(execution/'sources.json')==receipt['source_manifest_sha256'],'Rust source manifest drift')
 require(sha(execution/'output.log')==receipt['log_sha256'],'Rust log drift')
 log=(execution/'output.log').read_text();require('paid_runtime_layers_both_observations_and_ordinary_replay ... ok' in log and 'actual_casts_change_daze_pitch_mana_fetch_price_wasteland_and_blast_consumers ... ok' in log,'missing actual runtime tests')
 require(receipt['binaries'] and any('/m06_runtime-' in p for p in receipt['binaries']),'missing frozen runtime executable')
 for path,digest in receipt['binaries'].items():require(sha(ROOT/path)==digest,'Rust executable drift')
 for path,digest in read(execution/'sources.json').items():
  if path.endswith(('.rs','.toml')) or path=='Cargo.lock' or path.startswith('fixtures/'):require(sha(ROOT/path)==digest,'current compilation input drift: '+path)
 expected={f'{prefix}-{seat}.json' for prefix in ('trace','record','case','definitions') for seat in ('One','Two')}
 require({p.name for p in results.iterdir()}==expected,'Rust result set')
 seal=read(results.parent/(results.name+'-receipt.json'))
 require(seal['execution_receipt_sha256']==sha(execution/'receipt.json'),'Rust result execution binding')
 require(seal['results']=={p.name:sha(p) for p in results.iterdir()},'Rust results drift')
 traces={}
 for seat in ('One','Two'):
  record=read(results/f'record-{seat}.json');case=read(results/f'case-{seat}.json');trace=read(results/f'trace-{seat}.json')
  require(record['schema']==43 and record['case']==case,'runtime schema/case binding')
  casts=[i for i,d in enumerate(case['decisions']) if 'Cast' in d['action']]
  require(len(casts)==3,'wrong paid cast sequence')
  require([case['decisions'][i]['action']['Cast']['payment'] for i in casts]==[[0,1,0,0,0,0],[0,2,0,0,0,0],[0,1,0,0,0,0]],'wrong payment sequence')
  require(all(case['decisions'][i]['actor']==seat for i in casts),'wrong caster')
  indices=[0]+[i+3 for i in casts]+[len(record['checkpoints'])-1]
  projected=[]
  for ordinal,index in enumerate(indices):
   cp=record['checkpoints'][index];one,two=cp['observations'];body=one['characteristics']['1']
   require(body==two['characteristics']['1'],'public perspectives disagree')
   require(one['state']['actor']=='One' and two['state']['actor']=='Two','not both observations')
   for view in (one,two):
    visible={str(o['id']) for o in view['state']['public_objects']+view['state']['own_hand']}
    require(set(view['characteristics'])<=visible,'hidden characteristics leaked')
   projected.append(dict(checkpoint=ordinal,power=body['stats'][0],toughness=body['stats'][1],blue='Blue' in body['colors'],green='Green' in body['colors'],flying='Flying' in body['abilities'],frog='Frog' in body['subtypes'],creature='Creature' in body['types'],tapped_islands=sum(o['card']=='Island' and o['tapped'] for o in one['state']['public_objects']),controller=body['controller'],stack_size=len(one['stack'])))
  require(not differences(projected,trace),'trace is not the actual ordinary replay observations')
  require(record['checkpoints'][-1]['observations'][0]['turn']['number']==2,'cleanup was not crossed')
  traces[seat]=trace
 return traces

def seal(execution,results):
 receipt=read(execution/'receipt.json');require(receipt['exit_code']==0,'cannot seal failed execution')
 started=read(execution/'command.json')['started_at'];finished=receipt['finished_at']
 for p in results.iterdir():require(started-2<=p.stat().st_mtime<=finished+2,'result not produced during execution')
 target=results.parent/(results.name+'-receipt.json')
 with target.open('x') as f:json.dump(dict(execution_receipt_sha256=sha(execution/'receipt.json'),results={p.name:sha(p) for p in results.iterdir()},sealed_at=time.time()),f,indent=2)

def native(base):
 out=base/'runs/xmage/m06-runtime-01';receipt=read(out/'receipt.json');context=read(out/'context.json')
 require(receipt['exit_code']==0 and receipt['sources_unchanged'] is True,'native execution/source failure')
 require(sha(out/'maven.log')==receipt['log_sha256'],'native log drift')
 require(sha(out/'junit.xml')==receipt['junit_sha256'],'native JUnit drift')
 import xml.etree.ElementTree as ET
 suite=ET.parse(out/'junit.xml').getroot();require({k:int(suite.attrib[k]) for k in ('tests','failures','errors','skipped')}==dict(tests=2,failures=0,errors=0,skipped=0),'native test coverage')
 require(len(suite.findall('testcase'))==2 and all(c.attrib['classname']=='org.mage.test.magicai.MagicAiM06RuntimeTest' and c.attrib['name'].startswith('paidEffectsAcrossCleanup') and not any(c.find(tag) is not None for tag in ('failure','error','skipped')) for c in suite.findall('testcase')),'native class/method/outcome')
 require(context['pin']==read(base/'preparation.json')['xmage'] and context['pin']['revision']==read(ROOT/'data/reference-engines.json')['xmage']['revision'],'native revision binding')
 require(sha(out/'sources.json')==context['source_manifest_sha256'],'native source manifest drift')
 files=read(out/'sources.json');stable={k:v for k,v in files.items() if not k.startswith(('Mage.Tests/db/','Mage.Tests/magetest'))}
 require(check_snapshot(base/'xmage',stable),'native source drift');pristine_archive(base,'xmage',files,context['pin'])
 adapter=ROOT/'tools/m06-runtime-adapters/xmage/MagicAiM06RuntimeTest.java'
 require(context['adapter_sha256']==sha(adapter)==sha(out/adapter.name)==files['Mage.Tests/src/test/java/org/mage/test/magicai/'+adapter.name],'adapter identity binding')
 for name in ('dependencies','toolchain'):require(sha(out/(name+'.json'))==context[('dependency' if name=='dependencies' else 'toolchain')+'_manifest_sha256'],'native '+name+' manifest drift')
 require(all(sha(base/p)==digest for p,digest in read(out/'dependencies.json').items()),'native dependencies drift')
 require(receipt['compiled'] and any(p.endswith('/MagicAiM06RuntimeTest.class') for p in receipt['compiled']),'missing native compiled test')
 require(all(sha(base/'xmage'/p)==digest for p,digest in receipt['compiled'].items()),'native binary drift')
 require(set(receipt['results'])=={'trace-One.json','trace-Two.json'},'native result coverage')
 require(all(sha(out/'results'/p)==digest for p,digest in receipt['results'].items()),'native result drift')
 return {seat:read(out/f'results/trace-{seat}.json') for seat in ('One','Two')}

def verify(base,execution,results):
 for pin in read(ROOT_EVIDENCE/'oracle/pins.json'):
  require('error' not in pin and sha(ROOT_EVIDENCE/'oracle'/pin['file'])==pin['sha256'],'Oracle pin drift/failure')
 core=rust(execution,results);reference=native(base)
 for seat in ('One','Two'):require(not differences(core[seat],reference[seat]),'actual intermediate native mismatch: '+seat+' '+str(differences(core[seat],reference[seat])[:10]))
 return dict(exact_runtime_intermediate=True,seats=2,checkpoints_per_seat=5,ordinary_replay_schema=43,original_translation_credit=0,card_qualification_credit=0,native_receipt_sha256=sha(base/'runs/xmage/m06-runtime-01/receipt.json'),rust_receipt_sha256=sha(execution/'receipt.json'),rust_result_receipt_sha256=sha(results.parent/(results.name+'-receipt.json')))
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('action',choices=['seal','verify']);p.add_argument('--base',type=Path,default=ROOT_EVIDENCE/'native');p.add_argument('--execution',type=Path,default=ROOT_EVIDENCE/'final-runtime-v11');p.add_argument('--results',type=Path,default=ROOT_EVIDENCE/'rust-results-v11');p.add_argument('--output',type=Path,default=ROOT_EVIDENCE/'comparison-v11.json');a=p.parse_args()
 if a.action=='seal':seal(a.execution,a.results)
 else:
  result=verify(a.base,a.execution,a.results)
  with a.output.open('x') as f:json.dump(result,f,indent=2)
