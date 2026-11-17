"""Bounded R02 completion gate; requires real native, current Rust and originals."""
import argparse
import copy
import json
from pathlib import Path
import subprocess
import xml.etree.ElementTree as ET
from r02 import ROOT, CASES, ENGINES, inputs, read, require, save, sha, projection, validate
from r02_provenance import verify
from build_r01_integrated import sources
from prepare_r01_native import check_snapshot


def shared(expected, actual, engine):
    require(actual == expected, engine+': intermediate/choice/final mismatch')


def recording_schema(records):
    versions = [record['schema'] for record in records]
    require(bool(versions) and all(type(v) is int and v > 0 for v in versions)
            and len(set(versions)) == 1,
            'inconsistent/invalid verified recording schemas')
    return versions[0]


def run(build, rust, native, originals, out):
    out.mkdir(parents=True,exist_ok=False)
    result = {'acceptance_complete':False,'scope':'R02 two controlled Mire/Falls branches; no card/deck qualification', 'negative_checks':[]}
    try:
        b=read(build/'receipt.json')
        require(b['sources']==sources(ROOT) and b['source_unchanged'], 'current Rust source drift')
        require(all(c['exit_code']==0 and sha(build/c['log'])==c['sha256'] for c in b['checks']), 'Rust host/fmt/Clippy failed')
        for name,digest in b['binaries'].items(): require(sha(build/'binaries'/name)==digest, 'Rust compiled binary changed')
        require(sha(build/'binaries/mtg-runner')==sha(rust/'mtg-runner'), 'recording runner not from current build')
        comparison=validate(rust,{e:native/'runs'/e/'accepted' for e in ENGINES})
        result['shared_comparison']={'passed':comparison['shared_comparison_passed'],'cases':comparison['cases']}
        # Legacy comparison helper deliberately grants no completion; this gate
        # independently supplies the current-build and original execution checks.
        expected={n:projection(read(rust/(n+'.json'))) for n in CASES}
        # Mutate actual captured native values AFTER their full receipt validation.
        # Reaching equality here (rather than hash rejection) catches final-only comparators.
        for engine in ENGINES:
            actual={n:read(native/'runs'/engine/'accepted/results'/(n+'.json')) for n in CASES}
            shared(expected,actual,engine)
            for label, mutate in [
                ('search-actor',lambda x:x['mireFallsKeep']['search_request'].update(actor='Two')),
                ('search-candidates',lambda x:x['mireFallsKeep']['search_request']['cards'].append('Island')),
                ('pending-entry-tap',lambda x:x['mireFallsKeep']['after_entry']['players'][0].update(battlefield=['Thundering Falls|false'])),
                ('surveil-top',lambda x:x['mireFallsKeep']['surveil_request'].update(cards=['Lightning Bolt'])),
                ('surveil-selection',lambda x:x['mireFallsKeep']['surveil_request'].update(top=[],graveyard=['Island'])),
            ]:
                changed=copy.deepcopy(actual);mutate(changed)
                try: shared(expected,changed,engine)
                except ValueError: result['negative_checks'].append(engine+':'+label)
                else: raise ValueError('accepted mutated native '+label)
        runner=rust/'mtg-runner'
        for name, mutate in [
            ('old-schema',lambda r:r.update(schema=41)),
            ('wrong-engine',lambda r:r.update(engine_source_hash='0'*64)),
            ('random-tape',lambda r:r['case'].update(random_outcomes=[1,0])),
            ('intermediate-hash',lambda r:r['checkpoints'][4].update(state_hash='0'*64)),
        ]:
            changed=read(rust/'mireFallsKeep.json');mutate(changed);path=out/(name+'.json');save(path,changed)
            command=[str(runner),'rules-verify',str(path)];r=subprocess.run(command,capture_output=True,text=True)
            (out/(name+'.log')).write_text(r.stdout+r.stderr);require(r.returncode!=0, 'accepted replay mutation '+name)
            result['negative_checks'].append({'name':name,'command':command,'exit_code':r.returncode})
        for label in ('stale-receipt','runner-tamper','record-tamper'):
            import shutil
            negative=out/label;negative.mkdir()
            receipt=read(rust/'receipt.json')
            if label=='stale-receipt': receipt['inputs']={}
            else:
                shutil.copy2(runner,negative/'mtg-runner')
                if label=='runner-tamper':
                    with (negative/'mtg-runner').open('ab') as stream: stream.write(b'tampered')
                else:
                    changed=read(rust/'mireFallsKeep.json');changed['checkpoints'][4]['state_hash']='0'*64
                    save(negative/'mireFallsKeep.json',changed)
            save(negative/'receipt.json',receipt)
            try: validate(negative,{})
            except ValueError as error: result['negative_checks'].append({'name':label,'rejected':str(error)})
            else: raise ValueError('accepted '+label)
        historical=read(ROOT/'artifacts/r02-final-manifest.json')
        preserved={path:digest for path,digest in historical.items() if path.startswith('artifacts/')}
        for path,digest in preserved.items():require(sha(ROOT/path)==digest,'historical schema41 evidence changed: '+path)
        result['historical_preserved_files']=preserved
        prep=read(native/'preparation.json');dispositions=[]
        for original in read(ROOT/'data/r02/originals/manifest.json')['cases']:
            engine=original['engine'];name=Path(original['source']).stem;path=originals/engine/name;r=read(path/'receipt.json')
            require(r['inputs']==inputs() and r['preparation_sha256']==sha(native/'preparation.json'), 'stale original receipt')
            require(r['exit_code']==0 and r['source_unchanged'], 'original failure/source drift')
            require(check_snapshot(native/engine,prep['sources'][engine]['files']), 'original source drift')
            require(sha(native/engine/original['source'])==original['sha256'], 'original source identity')
            verify(path,r['compiled'])
            for file,digest in r['files'].items():require(sha(path/file)==digest,'original evidence changed')
            actual=[]
            for xml in path.glob('TEST-*.xml'):
                for t in ET.parse(xml).getroot().iter('testcase'):
                    require(t.find('failure') is None and t.find('error') is None and t.find('skipped') is None,'original failed/skipped')
                    actual.append(t.attrib['name'])
            require(len(actual)==len(set(actual)) and set(actual)=={m['method'] for m in original['methods']}, 'missing/extra original methods')
            require(len(r['dispositions'])==len(actual) and all(d['status']=='passed' for d in r['dispositions']), 'wrong original disposition')
            dispositions.append({'engine':engine,'class':name,'methods':actual,'receipt_sha256':sha(path/'receipt.json')})
        result.update(acceptance_complete=True,originals=dispositions,
                      recording_schema=recording_schema(read(rust/(name+'.json')) for name in CASES),
                      historical_schema41_modified=False,current_source_build_receipt=sha(build/'receipt.json'),
                      native_preparation=sha(native/'preparation.json'),inputs=inputs(),
                      verifier_sha256=sha(Path(__file__)),
                      native_dependency_jars={str(p.relative_to(ROOT)):sha(p) for directory in [native/'runs/xmage/accepted/m2',native/'runs/forge/accepted/m2',originals/'m2'] for p in directory.rglob('*.jar')},
                      remaining_gaps=['No whole-card, deck, privacy, GUI, fail-to-find, replacement/restriction or response-branch qualification.'])
    except Exception as error:
        result['failure']=str(error);raise
    finally:
        result['files']={p.name:sha(p) for p in out.iterdir() if p.is_file()}
        save(out/'receipt.json',result)
    return result


if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    for name in ('build','rust','native','originals','output'):p.add_argument(name,type=Path)
    a=p.parse_args();print(json.dumps(run(a.build.resolve(),a.rust.resolve(),a.native.resolve(),a.originals.resolve(),a.output.resolve()),indent=2))
