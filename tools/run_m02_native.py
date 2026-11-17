"""Ticket-local pinned native copies; serial, fresh outputs, no historical writes."""
import argparse,json,os,shutil,subprocess,tarfile,time,xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT,sha
from prepare_r01_native import inventory,check_snapshot,save
HISTORY=Path('/home/aron/Projects/Magic_AI')
SPECS={'forge':('forge-gui-desktop','forge.ai.simulation'), 'xmage':('Mage.Tests','org.mage.test.magicai')}
CLASS='MagicAiM02CounteringTest'
def prepare(out):
 out.mkdir(parents=True,exist_ok=False);pins=json.loads((ROOT/'data/reference-engines.json').read_text());rows={}
 for engine in SPECS:
  archive=out/(engine+'.tar');subprocess.run(['git','archive','--format=tar','--output='+str(archive),pins[engine]['revision']],cwd=HISTORY/'.tmp/references'/engine,check=True)
  directory=out/engine;directory.mkdir()
  with tarfile.open(archive) as t:t.extractall(directory,filter='data')
  rows[engine]={'revision':pins[engine]['revision'],'archive_sha256':sha(archive)}
 subprocess.run(['cp','-a','--reflink=auto',str(HISTORY/'.tmp/m2'),str(out/'m2')],check=True)
 save(out/'preparation.json',rows)
def run(out,engine,attempt,family="m02",test_class=CLASS):
 module,package=SPECS[engine];source=out/engine;adapter=ROOT/('tools/'+family+'-adapters')/engine/(test_class+'.java')
 dest=out/'runs'/engine/attempt;dest.mkdir(parents=True,exist_ok=False);shutil.copytree(ROOT/('fixtures/'+family+'-native/scenarios'),dest/'inputs');shutil.copy2(adapter,dest/adapter.name)
 target=source/module/'src/test/java'/package.replace('.','/')/adapter.name;target.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(adapter,target)
 files=inventory(source)
 for generated in ['Mage.Tests/db/cards.h2.mv.db','Mage.Tests/db/cards.h2.trace.db','Mage.Tests/magetest.log','Mage.Tests/magetestErrors.log']:files.pop(generated,None)
 save(dest/'sources.json',files);inputs={p.name:sha(p) for p in (dest/'inputs').glob('*.json')};save(dest/'inputs.json',inputs)
 cmd=[str(HISTORY/'.tmp/toolchains/apache-maven-3.9.11/bin/mvn'),'-B','-ntp','-o','-Dmaven.repo.local='+str(out/'m2'),'-pl',module,'-am','-Dtest='+test_class,'-Dsurefire.failIfNoSpecifiedTests=false','-Djava.awt.headless=true','-Dmagicai.scenarios='+str(dest/'inputs'),'-Dmagicai.output='+str(dest/'results'),'test']
 context=dict(command=cmd,cwd=str(source),inputs=inputs,adapter_sha256=sha(adapter),source_manifest_sha256=sha(dest/'sources.json'),pin=json.loads((out/'preparation.json').read_text())[engine]);start=time.time();context['started_at']=start;save(dest/'context.json',context)
 with (dest/'maven.log').open('x') as log:r=subprocess.run(cmd,cwd=source,env={**{k:v for k,v in os.environ.items() if k not in ('DISPLAY','WAYLAND_DISPLAY')},'MAVEN_OPTS':'-Xmx4g -Djava.awt.headless=true','QT_QPA_PLATFORM':'offscreen'},stdout=log,stderr=subprocess.STDOUT)
 save(dest/'execution.json',dict(exit_code=r.returncode,seconds=round(time.time()-start,2)));print('native command exit '+str(r.returncode),flush=True)
 report=source/module/'target/surefire-reports'/('TEST-'+package+'.'+test_class+'.xml');receipt={**context,'exit_code':r.returncode,'seconds':round(time.time()-start,2),'log_sha256':sha(dest/'maven.log'),'sources_unchanged':check_snapshot(source,files),'results':{}}
 if report.exists() and report.stat().st_mtime>=start-2:
  shutil.copy2(report,dest/'junit.xml');suite=ET.parse(report).getroot();receipt['junit']={k:int(suite.attrib[k]) for k in ('tests','failures','errors','skipped')};receipt['junit_sha256']=sha(dest/'junit.xml')
 if (dest/'results').exists():receipt['results']={p.name:sha(p) for p in (dest/'results').glob('*.json')}
 receipt['acceptance_checks']={'junit_complete':receipt.get('junit')==dict(tests=len(inputs),failures=0,errors=0,skipped=0),'all_results_present':set(receipt['results'])==set(inputs),'sources_unchanged':receipt['sources_unchanged']}
 save(dest/'receipt.json',receipt);print(json.dumps({k:receipt.get(k) for k in ('exit_code','junit','sources_unchanged')}),flush=True);return r.returncode or (0 if all(receipt['acceptance_checks'].values()) else 1)
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('action',choices=['prepare','run']);p.add_argument('output',type=Path);p.add_argument('--engine',choices=SPECS);p.add_argument('--attempt');a=p.parse_args()
 if a.action=='prepare':prepare(a.output.resolve())
 else:raise SystemExit(run(a.output.resolve(),a.engine,a.attempt))
