"""Prepare pristine and patched reference snapshots; never write shared references.

Preparation performs no compilation. run-one is explicit and runs one Maven reactor
serially into a fresh receipt directory. Full source and patch identities retained.
"""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import time
import xml.etree.ElementTree as ET
from compare_damage_scenarios import ROOT, sha

HISTORY = Path('/home/aron/Projects/Magic_AI')
SPECS = {
    'surgical': ('forge','forge-gui-desktop','forge.ai.simulation','MagicAiR01SurgicalAdapterTest'),
    'supplier': ('forge','forge-gui-desktop','forge.ai.simulation','MagicAiR01SupplierAdapterTest'),
    'supplier-overlap': ('forge','forge-gui-desktop','forge.ai.simulation','MagicAiR01SupplierOverlapAdapterTest'),
    'dauthi-forge': ('forge','forge-gui-desktop','forge.ai.simulation','MagicAiR01DauthiStandardAdapterTest'),
    'dauthi-xmage': ('xmage','Mage.Tests','org.mage.test.magicai','MagicAiR01DauthiStandardAdapterTest'),
    'dauthi': ('xmage','Mage.Tests','org.mage.test.magicai','MagicAiR01DauthiBoundaryTest'),
}


def save(p, data):
    with p.open('x') as stream: json.dump(data,stream,indent=2); stream.write('\n')


def read(p): return json.loads(p.read_text())


def inventory(directory):
    return {str(p.relative_to(directory)):sha(p) for p in sorted(directory.rglob('*'))
            if p.is_file() and 'target' not in p.relative_to(directory).parts}


def check_snapshot(directory, expected):
    actual=inventory(directory)
    allowed={'Mage.Tests/db/cards.h2.mv.db','Mage.Tests/db/cards.h2.trace.db',
             'Mage.Tests/magetest.log','Mage.Tests/magetestErrors.log'}
    return (all(actual.get(k)==v for k,v in expected.items())
            and set(actual)-set(expected)<=allowed)


def prepare(output):
    output.mkdir(parents=True,exist_ok=False)
    pins=read(ROOT/'data/reference-engines.json')
    patches=read(ROOT/'tools/r01-patches/manifest.json')
    result={'pins':pins,'patches':{},'snapshots':{},'source_preparation_only':True}
    for engine in ('forge','xmage'):
        reference=HISTORY/'.tmp/references'/engine
        archive=output/(engine+'-upstream.tar')
        subprocess.run(['git','archive','--format=tar','--output='+str(archive),pins[engine]['revision']],cwd=reference,check=True)
        upstream=output/engine/'upstream'; upstream.mkdir(parents=True)
        with tarfile.open(archive) as tar: tar.extractall(upstream,filter='data')
        patched=output/engine/'patched';shutil.copytree(upstream,patched)
        for name,patch in patches.items():
            if patch['engine']!=engine: continue
            if sha(upstream/patch['path'])!=patch['source_sha256']: raise ValueError('patch source hash: '+name)
            path=ROOT/'tools/r01-patches'/name
            subprocess.run(['git','apply','--check',str(path)],cwd=patched,check=True)
            subprocess.run(['git','apply',str(path)],cwd=patched,check=True)
            result['patches'][name]={**patch,'patch_sha256':sha(path),'patched_sha256':sha(patched/patch['path'])}
        for variant,directory in [('upstream',upstream),('patched',patched)]:
            for family,(eng,module,package,name) in SPECS.items():
                if eng!=engine:continue
                adapter=ROOT/'tools/r01-adapters'/engine/(name+'.java')
                target=directory/module/'src/test/java'/package.replace('.','/')/adapter.name
                target.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(adapter,target)
            result['snapshots'][engine+'/'+variant]={'path':str(directory),'files':inventory(directory),'upstream_archive_sha256':sha(archive)}
    for family in ('surgical','supplier','supplier-overlap'):
        directory=output/'inputs'/family;shutil.copytree(ROOT/'fixtures/r01-native'/family,directory)
        save(output/(family+'-inputs.json'),{p.name:sha(p) for p in sorted(directory.glob('*.json'))})
    # Copy the Maven cache; do not let Maven write into historical .tmp/m2.
    subprocess.run(['cp','-a','--reflink=auto',str(HISTORY/'.tmp/m2'),str(output/'m2')],check=True)
    save(output/'preparation.json',result)
    return result


def extend_standard(base, output):
    """Fresh copies preserve every first-round source/receipt, including failures."""
    output.mkdir(parents=True,exist_ok=False)
    prior=read(base/'preparation.json')
    prep={'pins':prior['pins'],'patches':prior['patches'],'snapshots':{},
          'm2_path':str(base/'m2'),'extended_from':str(base/'preparation.json'),
          'extended_from_sha256':sha(base/'preparation.json')}
    for engine in ('forge','xmage'):
        source=output/engine/'patched';source.parent.mkdir(parents=True)
        subprocess.run(['cp','-a','--reflink=auto',str(base/engine/'patched'),str(source)],check=True)
        module,package=('forge-gui-desktop','forge.ai.simulation') if engine=='forge' else ('Mage.Tests','org.mage.test.magicai')
        adapter=ROOT/'tools/r01-adapters'/engine/'MagicAiR01DauthiStandardAdapterTest.java'
        target=source/module/'src/test/java'/package.replace('.','/')/adapter.name
        shutil.copy2(adapter,target)
        # Do not treat generated test DB/log contents as reference source inputs.
        files=inventory(source)
        for name in ['Mage.Tests/db/cards.h2.mv.db','Mage.Tests/db/cards.h2.trace.db',
                     'Mage.Tests/magetest.log','Mage.Tests/magetestErrors.log']:files.pop(name,None)
        prep['snapshots'][engine+'/patched']={'path':str(source),'files':files}
        family='dauthi-'+engine;inputs=output/'inputs'/family
        shutil.copytree(ROOT/'fixtures/dauthi',inputs)
        save(output/(family+'-inputs.json'),{p.name:sha(p) for p in inputs.glob('*.json')})
    save(output/'preparation.json',prep)


def run_one(base, family, variant, attempt, input_dir=None):
    engine,module,package,name=SPECS[family]
    prep=read(base/'preparation.json'); source=base/engine/variant
    expected=prep['snapshots'][engine+'/'+variant]['files']
    if not check_snapshot(source,expected): raise ValueError('source/adapter drift before native execution')
    out=base/'runs'/family/variant/attempt;out.mkdir(parents=True,exist_ok=False)
    input_source=input_dir if input_dir is not None else base/'inputs'/family
    inputs={}
    if family!='dauthi':
        shutil.copytree(input_source,out/'inputs')
        inputs={p.name:sha(p) for p in sorted((out/'inputs').glob('*.json'))}
    save(out/'inputs.json',inputs)
    command=[str(HISTORY/'.tmp/toolchains/apache-maven-3.9.11/bin/mvn'),'-B','-ntp',
             '-Dmaven.repo.local='+str(prep.get('m2_path',base/'m2')),'-pl',module,'-am','-Dtest='+name,
             '-Dsurefire.failIfNoSpecifiedTests=false','-Djava.awt.headless=true',
             '-Dmagicai.patched='+str(variant=='patched').lower(),
             '-Dmagicai.scenarios='+str(out/'inputs'),
             '-Dmagicai.inputs='+str(out/'inputs.json'),
             '-Dmagicai.output='+str(out/'results'),'test']
    context=dict(engine=engine,variant=variant,family=family,upstream_revision=prep['pins'][engine]['revision'],
                 patches={k:v for k,v in prep['patches'].items() if v['engine']==engine} if variant=='patched' else {},
                 source_manifest_sha256=sha(base/'preparation.json'),inputs=inputs,command=command,cwd=str(source),
                 adapter_sha256=sha(ROOT/'tools/r01-adapters'/engine/(name+'.java')))
    save(out/'context.json',context);started=time.time()
    with (out/'maven.log').open('x') as log:
        completed=subprocess.run(command,cwd=source,env={**os.environ,'MAVEN_OPTS':'-Xmx4g'},stdout=log,stderr=subprocess.STDOUT)
    receipt={**context,'exit_code':completed.returncode,'log_sha256':sha(out/'maven.log'),'results':{}}
    report=source/module/'target/surefire-reports'/('TEST-'+package+'.'+name+'.xml')
    if report.exists() and report.stat().st_mtime>=started-2:
        shutil.copyfile(report,out/'junit.xml');suite=ET.parse(report).getroot()
        receipt['junit']={k:int(suite.attrib[k]) for k in ('tests','failures','errors','skipped')}
        receipt['junit_sha256']=sha(out/'junit.xml')
    if (out/'results').exists():receipt['results']={p.name:sha(p) for p in (out/'results').glob('*.json')}
    receipt['source_unchanged_after']=check_snapshot(source,expected)
    receipt['generated_runtime_files']={k:v for k,v in inventory(source).items() if k not in expected}
    save(out/'receipt.json',receipt)
    print(json.dumps({k:receipt.get(k) for k in ('family','variant','exit_code','junit','source_unchanged_after')}),flush=True)
    return completed.returncode


if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);sub=p.add_subparsers(dest='action',required=True)
    a=sub.add_parser('prepare');a.add_argument('output',type=Path)
    a=sub.add_parser('extend-standard');a.add_argument('base',type=Path);a.add_argument('output',type=Path)
    a=sub.add_parser('run-one');a.add_argument('base',type=Path);a.add_argument('family',choices=SPECS);a.add_argument('variant',choices=('upstream','patched'));a.add_argument('attempt');a.add_argument('--input-dir',type=Path)
    args=p.parse_args()
    if args.action=='prepare':prepare(args.output.resolve())
    elif args.action=='extend-standard':extend_standard(args.base.resolve(),args.output.resolve())
    else:raise SystemExit(run_one(args.base.resolve(),args.family,args.variant,args.attempt,args.input_dir.resolve() if args.input_dir else None))
