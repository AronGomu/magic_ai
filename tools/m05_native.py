"""Serial headless native companion; fresh source archive and preserved cache copy."""
import hashlib,json,os,shutil,subprocess,time,sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];OUT=ROOT/'artifacts/m05'/sys.argv[1];H=Path('/home/aron/Projects/Magic_AI');CACHE=Path('/home/aron/.t3/worktrees/Magic_AI/t3-bd3d1a7e-d595b7a8c1c5dfa6/artifacts/m06-integration/mirrors/xmage')
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def save(p,v):p.write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
def run():
 OUT.mkdir(parents=True,exist_ok=False)
 pin=json.loads((ROOT/'data/reference-engines.json').read_text())['xmage']['revision']
 archive=OUT/'upstream.tar';subprocess.run(['git','archive','--output='+str(archive),pin],cwd=H/'.tmp/references/xmage',check=True)
 source=OUT/'xmage';source.mkdir();subprocess.run(['tar','xf',str(archive),'-C',str(source)],check=True)
 for target in ([] if '--clean' in sys.argv else CACHE.glob('*/target')):
  subprocess.run(['cp','-a','--reflink=auto',str(target),str(source/target.parent.name/'target')],check=True)
 subprocess.run(['cp','-a','--reflink=auto',str(H/'.tmp/m2'),str(OUT/'m2')],check=True)
 adapter=ROOT/'tools/m05-adapters/MagicAiM05Test.java';dest=source/'Mage.Tests/src/test/java/org/mage/test/magicai'/adapter.name;dest.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(adapter,dest)
 files={str(p.relative_to(source)):sha(p) for p in source.rglob('*') if p.is_file() and 'target' not in p.relative_to(source).parts}
 save(OUT/'sources.json',files)
 save(OUT/'dependencies.json',{str(p.relative_to(OUT/'m2')):sha(p) for p in (OUT/'m2').rglob('*') if p.is_file()})
 mvn=H/'.tmp/toolchains/apache-maven-3.9.11/bin/mvn'
 cmd=[str(mvn),'-B','-ntp','-o','-Dmaven.repo.local='+str(OUT/'m2'),'-pl','Mage.Tests','-am','-Dtest=MagicAiM05Test','-Dsurefire.failIfNoSpecifiedTests=false','-Djava.awt.headless=true','-Dmagicai.output='+str(OUT/'results'),'test']
 save(OUT/'context.json',dict(command=cmd,cwd=str(source),revision=pin,archive_sha256=sha(archive),adapter_sha256=sha(adapter),toolchains={str(Path(shutil.which(t)).resolve()):sha(Path(shutil.which(t)).resolve()) for t in ['java','javac']},maven_sha256=sha(mvn)))
 env={k:v for k,v in os.environ.items() if k not in ['DISPLAY','WAYLAND_DISPLAY','WAYLAND_SOCKET']};env['MAVEN_OPTS']='-Xmx4g -Djava.awt.headless=true'
 with (OUT/'output.log').open('x') as log:r=subprocess.run(cmd,cwd=source,env=env,stdout=log,stderr=subprocess.STDOUT)
 for report in (source/'Mage.Tests/target/surefire-reports').glob('*MagicAiM05Test*'):shutil.copy2(report,OUT/report.name)
 # Reflink the final executables, including failed attempts.
 for target in source.glob('*/target'):
  dest=OUT/'compiled'/target.parent.name;dest.mkdir(parents=True);subprocess.run(['cp','-a','--reflink=auto',str(target),str(dest/'target')],check=True)
 save(OUT/'receipt.json',dict(exit_code=r.returncode,sources_unchanged=all(sha(source/n)==h for n,h in files.items()),log_sha256=sha(OUT/'output.log'),compiled={str(p.relative_to(OUT/'compiled')):sha(p) for p in (OUT/'compiled').rglob('*') if p.is_file() and p.suffix in ['.class','.jar']},results={p.name:sha(p) for p in (OUT/'results').glob('*.json')}))
 return r.returncode
if __name__=='__main__':raise SystemExit(run())
