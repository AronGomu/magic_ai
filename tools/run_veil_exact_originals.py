"""Serial original XMage methods with observation-only subclass adapters.
Reads historical sources; writes only fresh ticket-local archives/attempts.
"""
import argparse,json,os,shutil,subprocess,time,xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT,sha
from prepare_r01_native import inventory,check_snapshot,save
from run_m03_originals import prepare
CLASSES={'MagicAiVeilPlayerOriginalTest':['record_veilOfSummerOpponentCantTargetTest','record_veilOfSummerControllerCanTargetThemselfTest'],'MagicAiVeilAIOriginalTest':['record_test_AI_MustTargetOnlyValid_2']}
def run(base,attempt):
 out=base/'runs'/attempt;out.mkdir(parents=True,exist_ok=False);source=base/'xmage';inputs=ROOT/'fixtures/veil-original/contracts';shutil.copytree(inputs,out/'contracts');adapters={}
 for cls in CLASSES:
  p=ROOT/'tools/veil-original-adapters/xmage'/(cls+'.java');dest=source/'Mage.Tests/src/test/java/org/mage/test/magicai'/p.name;dest.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(p,dest);shutil.copy2(p,out/p.name);adapters[p.name]=sha(p)
 files=inventory(source)
 for f in ['Mage.Tests/db/cards.h2.mv.db','Mage.Tests/db/cards.h2.trace.db','Mage.Tests/magetest.log','Mage.Tests/magetestErrors.log']:files.pop(f,None)
 save(out/'sources.json',files)
 cmd=[str(Path('/home/aron/Projects/Magic_AI/.tmp/toolchains/apache-maven-3.9.11/bin/mvn')),'-B','-ntp','-o','-Dmaven.repo.local='+str(base/'m2'),'-pl','Mage.Tests','-am','-Dtest='+','.join(c+'#'+'+'.join(ms) for c,ms in CLASSES.items()),'-Dsurefire.failIfNoSpecifiedTests=false','-Djava.awt.headless=true','-Dmagicai.output='+str(out/'results'),'test']
 context=dict(command=cmd,source=str(source),pin=json.loads((base/'preparation.json').read_text())['xmage'],adapter_sha256=adapters,contracts={p.name:sha(p) for p in inputs.glob('*.json')},source_manifest_sha256=sha(out/'sources.json'));save(out/'context.json',context);start=time.time()
 with (out/'maven.log').open('x') as log:r=subprocess.run(cmd,cwd=source,env={**{k:v for k,v in os.environ.items() if k not in ('DISPLAY','WAYLAND_DISPLAY')},'MAVEN_OPTS':'-Xmx4g -Djava.awt.headless=true'},stdout=log,stderr=subprocess.STDOUT)
 receipt=dict(**context,exit_code=r.returncode,log_sha256=sha(out/'maven.log'),sources_unchanged=check_snapshot(source,files),junit={},results={})
 for cls,methods in CLASSES.items():
  report=source/'Mage.Tests/target/surefire-reports'/('TEST-org.mage.test.magicai.'+cls+'.xml')
  if report.exists() and report.stat().st_mtime>=start-2:
   shutil.copy2(report,out/report.name);suite=ET.parse(report).getroot();receipt['junit'][cls]=dict(sha256=sha(out/report.name),counts={k:int(suite.attrib[k]) for k in ('tests','errors','failures','skipped')},methods=[c.attrib['name'] for c in suite.findall('testcase')])
 receipt['results']={p.name:sha(p) for p in (out/'results').glob('*.json')};save(out/'receipt.json',receipt);return r.returncode
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('action',choices=['prepare','run']);p.add_argument('output',type=Path);p.add_argument('--attempt');a=p.parse_args()
 if a.action=='prepare':prepare(a.output.resolve())
 else:raise SystemExit(run(a.output.resolve(),a.attempt))
