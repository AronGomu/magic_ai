"""Fresh pinned XMage execution of authored paid spell sequences for both seats.
Exports actual intermediate characteristics and cleanup; no original-test credit.
Serial BUILD ownership and headless execution are mandatory.
"""
import argparse,json,os,shutil,subprocess,time
from pathlib import Path
from compare_damage_scenarios import ROOT,sha
from prepare_r01_native import inventory,check_snapshot,save
from run_m02_native import HISTORY

def run(base):
 source=base/'xmage'; out=base/'runs/xmage/m06-runtime-01';out.mkdir(parents=True,exist_ok=False)
 adapter=ROOT/'tools/m06-runtime-adapters/xmage/MagicAiM06RuntimeTest.java'
 target=source/'Mage.Tests/src/test/java/org/mage/test/magicai'/adapter.name;target.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(adapter,target);shutil.copy2(adapter,out/adapter.name)
 files=inventory(source);save(out/'sources.json',files)
 save(out/'dependencies.json',{str(p.relative_to(base)):sha(p) for p in (base/'m2').rglob('*') if p.suffix in ('.jar','.pom')})
 toolchain={str(Path(shutil.which(name)).resolve()):sha(Path(shutil.which(name))) for name in ('java','javac')}
 maven=HISTORY/'.tmp/toolchains/apache-maven-3.9.11/bin/mvn';toolchain[str(maven)]=sha(maven)
 save(out/'toolchain.json',toolchain)
 for name in files:
  path=source/name
  if path.is_file():path.chmod(path.stat().st_mode & ~0o222)
 command=[str(HISTORY/'.tmp/toolchains/apache-maven-3.9.11/bin/mvn'),'-B','-ntp','-o','-Dmaven.repo.local='+str(base/'m2'),'-pl','Mage.Tests','-am','-Dtest=MagicAiM06RuntimeTest#paidEffectsAcrossCleanup','-Dsurefire.failIfNoSpecifiedTests=false','-Djava.awt.headless=true','-Dmagicai.output='+str(out/'results'),'test']
 save(out/'context.json',dict(command=command,cwd=str(source),adapter_sha256=sha(adapter),source_manifest_sha256=sha(out/'sources.json'),dependency_manifest_sha256=sha(out/'dependencies.json'),toolchain_manifest_sha256=sha(out/'toolchain.json'),pin=json.loads((base/'preparation.json').read_text())['xmage'],started_at=time.time()))
 env={k:v for k,v in os.environ.items() if k not in ('DISPLAY','WAYLAND_DISPLAY','WAYLAND_SOCKET')};env.update(MAVEN_OPTS='-Xmx4g -Djava.awt.headless=true',QT_QPA_PLATFORM='offscreen')
 with (out/'maven.log').open('x') as log:r=subprocess.run(command,cwd=source,env=env,stdout=log,stderr=subprocess.STDOUT)
 save(out/'execution.json',dict(exit_code=r.returncode,finished_at=time.time()))
 report=source/'Mage.Tests/target/surefire-reports/TEST-org.mage.test.magicai.MagicAiM06RuntimeTest.xml'
 if report.exists():shutil.copy2(report,out/'junit.xml')
 # Databases/logs are generated runtime files, kept in the copy but not sources.
 stable={k:v for k,v in files.items() if not k.startswith('Mage.Tests/db/') and not k.startswith('Mage.Tests/magetest')}
 save(out/'receipt.json',dict(exit_code=r.returncode,sources_unchanged=check_snapshot(source,stable),log_sha256=sha(out/'maven.log'),junit_sha256=sha(out/'junit.xml') if (out/'junit.xml').exists() else None,compiled={str(p.relative_to(source)):sha(p) for p in source.rglob('*.class')},results={p.name:sha(p) for p in (out/'results').glob('*.json')}))
 return r.returncode
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('base',type=Path);a=p.parse_args();raise SystemExit(run(a.base.resolve()))
