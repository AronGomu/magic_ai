"""Fail-closed bounded companion comparison; never grants original/card credit."""
import argparse,json,xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT,sha
from prepare_r01_native import check_snapshot
from verify_m01_native import require,pristine_archive,differences

def verify(base,rust):
 oracle=ROOT/'artifacts/m06/sources/Belenon-02.json'
 pins=json.loads((ROOT/'artifacts/m06/sources/oracle-attempt-02.json').read_text())
 require(sha(oracle)==next(p['sha256'] for p in pins if p['name'].startswith('Invasion of Belenon')),'Oracle source drift')
 text=json.loads(oracle.read_text())
 require(text['oracle_id']=='e462e78d-2d26-4a2d-8d8f-5f31abe5c924' and text['card_faces'][1]['color_indicator']==['W'] and text['card_faces'][1]['oracle_text']=='Creatures you control get +1/+1.','wrong Oracle face')
 out=base/'runs/xmage/m06-original-01';receipt=json.loads((out/'receipt.json').read_text());context=json.loads((out/'context.json').read_text())
 require(sha(out/'dependencies.json')==context['dependency_manifest_sha256'],'native dependency manifest drift')
 require(sha(out/'toolchain.json')==context['toolchain_manifest_sha256'],'native toolchain manifest drift')
 dependencies=json.loads((out/'dependencies.json').read_text())
 require(dependencies and all(sha(base/p)==digest for p,digest in dependencies.items()),'native dependency drift')
 require(receipt['exit_code']==0 and receipt['sources_unchanged'] is True,'execution/source failure')
 require(sha(out/'maven.log')==receipt['log_sha256'],'native log drift')
 require(sha(out/'sources.json')==context['source_manifest_sha256'],'source manifest drift')
 require(sha(out/'MagicAiM06BelenonTest.java')==context['adapter_sha256'],'adapter drift')
 require(context['pin']==json.loads((base/'preparation.json').read_text())['xmage'],'reference pin drift')
 require(sha(base/'xmage.tar')==context['pin']['archive_sha256'],'archive drift')
 require(sha(out/'junit.xml')==receipt['junit_sha256'],'JUnit drift')
 files=json.loads((out/'sources.json').read_text())
 stable={k:v for k,v in files.items() if not k.startswith('Mage.Tests/db/') and not k.startswith('Mage.Tests/magetest')}
 require(check_snapshot(base/'xmage',stable),'native source drift')
 pristine_archive(base,'xmage',files,context['pin'])
 require(context['pin']['revision']==json.loads((ROOT/'data/reference-engines.json').read_text())['xmage']['revision'],'wrong configured reference revision')
 suite=ET.parse(out/'junit.xml').getroot()
 require({k:int(suite.attrib[k]) for k in ('tests','failures','errors','skipped')}==dict(tests=1,failures=0,errors=0,skipped=0),'JUnit not exactly one passing original')
 require(suite.find('testcase').attrib['name']=='testDefeated','wrong original')
 require(receipt['compiled'] and any(p.endswith('/MagicAiM06BelenonTest.class') for p in receipt['compiled']),'missing compiled adapter')
 require(all(sha(base/'xmage'/p)==digest for p,digest in receipt['compiled'].items()),'compiled native drift')
 require(receipt['results'].keys()=={'belenon.json'},'missing/extra native result')
 require(sha(out/'results/belenon.json')==receipt['results']['belenon.json'],'native result drift')
 rust_receipt=json.loads((rust.parent/'receipt.json').read_text())
 require(rust_receipt['exit_code']==0 and sha(rust.parent/'core-tests')==rust_receipt['binary_sha256'],'Rust execution/binary drift')
 require(sha(rust.parent/'tests.log')==rust_receipt['log_sha256'] and '1 passed; 0 failed' in (rust.parent/'tests.log').read_text(),'Rust test not executed')
 require(sha(rust.parent/'sources.json')==rust_receipt['source_manifest_sha256'],'Rust source manifest drift')
 require(all(sha(ROOT/p)==digest for p,digest in json.loads((rust.parent/'sources.json').read_text()).items()),'current Rust source drift')
 require(sha(rust)==rust_receipt['result_sha256'],'Rust result drift')
 native=json.loads((out/'results/belenon.json').read_text());core=json.loads(rust.read_text())
 require(not differences(native,core) and not differences(native,dict(anthem_white=True,anthem_enchantment=True,power=3,toughness=3)),'companion mismatch')
 return dict(exact_companion=True,original_translation_credit=0,card_qualification_credit=0,native_receipt_sha256=sha(out/'receipt.json'),rust_result_sha256=sha(rust))
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('base',type=Path);p.add_argument('rust',type=Path);p.add_argument('output',type=Path);a=p.parse_args();result=verify(a.base.resolve(),a.rust.resolve());a.output.write_text(json.dumps(result,indent=2)+'\n')
