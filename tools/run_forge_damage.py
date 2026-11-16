#!/usr/bin/env python3
"""Run the limited project-owned adapter against the pinned Forge checkout."""
import hashlib,json,os,shutil,subprocess
from pathlib import Path
import xml.etree.ElementTree as ET
from normalize_oracle import atomic_json
ROOT=Path(__file__).resolve().parents[1]
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def main():
    repo=ROOT/'.tmp/references/forge'
    pin=json.loads((ROOT/'data/reference-engines.json').read_text())['forge']['revision']
    if subprocess.check_output(['git','rev-parse','HEAD'],cwd=repo,text=True).strip()!=pin:
        raise ValueError('Wrong Forge revision')
    if subprocess.check_output(['git','diff','--name-only','HEAD'],cwd=repo,text=True).strip():
        raise ValueError('Tracked Forge sources are modified')
    adapter=ROOT/'tools/adapters/forge/MagicAiDamageAdapterTest.java'
    target=repo/'forge-gui-desktop/src/test/java/forge/ai/simulation'/adapter.name
    if target.exists() and target.read_bytes()!=adapter.read_bytes():
        previous=ROOT/'artifacts/differential/forge/receipt.json'
        if not previous.exists() or sha(target)!=json.loads(previous.read_text())['adapter_sha256']:
            raise ValueError('Conflicting adapter in checkout')
    target.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(adapter,target)
    inputs={p.name:sha(p) for p in sorted((ROOT/'fixtures/rules').glob('*.json'))}
    output=ROOT/'artifacts/differential/forge';output.mkdir(parents=True,exist_ok=True)
    command=[str(ROOT/'.tmp/toolchains/apache-maven-3.9.11/bin/mvn'),'-B','-ntp','-f',str(repo/'pom.xml'),
             '-Dmaven.repo.local='+str(ROOT/'.tmp/m2'),'-pl','forge-gui-desktop','-am','-Dtest=MagicAiDamageAdapterTest',
             '-Dsurefire.failIfNoSpecifiedTests=false','-Djava.awt.headless=true',
             '-Dmagicai.scenarios='+str(ROOT/'fixtures/rules'),'-Dmagicai.output='+str(output),'test']
    log=ROOT/'artifacts/reference-tests/forge-adapter.log'
    with log.open('w') as stream:
        result=subprocess.run(command,cwd=repo,env={**os.environ,'MAVEN_OPTS':'-Xmx4g'},stdout=stream,stderr=subprocess.STDOUT)
    receipt={'revision':pin,'adapter_sha256':sha(adapter),'inputs':inputs,'command':command,
             'exit_code':result.returncode,'log_sha256':sha(log),'results':{}}
    if result.returncode==0:
        report=repo/'forge-gui-desktop/target/surefire-reports/TEST-forge.ai.simulation.MagicAiDamageAdapterTest.xml'
        document=ET.fromstring(report.read_bytes())
        receipt['junit']={k:int(document.attrib[k]) for k in ('tests','failures','errors','skipped')}
        if receipt['junit']!={'tests':len(inputs),'failures':0,'errors':0,'skipped':0}:raise ValueError('Unexpected JUnit result')
        if inputs!={p.name:sha(p) for p in (ROOT/'fixtures/rules').glob('*.json')}:raise ValueError('Scenario inputs changed during execution')
        for name in inputs:receipt['results'][name]=sha(output/name)
        archived=ROOT/'artifacts/reference-tests'/report.name;shutil.copy2(report,archived)
        receipt['report_sha256']=sha(archived)
    atomic_json(output/'receipt.json',receipt)
    print(json.dumps({'exit_code':result.returncode,'junit':receipt.get('junit')}))
    return result.returncode
if __name__=='__main__':raise SystemExit(main())
