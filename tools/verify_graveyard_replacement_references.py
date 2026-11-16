"""Verify the exact original graveyard-replacement test execution, including skips."""
import json
import xml.etree.ElementTree as ET
from compare_damage_scenarios import ROOT, sha
from run_graveyard_replacement_references import XMAGE, FORGE


def verify(root=ROOT):
    base=root/'artifacts/graveyard-replacement-reference-original'
    summary=json.loads((base/'summary.json').read_text());pins=json.loads((root/'data/reference-engines.json').read_text())
    totals={}
    for engine,mapping,prefix in [('xmage',XMAGE,'org.mage.test.cards.'),('forge',FORGE,'')]:
        binding=summary['receipts'][engine];path=root/binding['path'];assert sha(path)==binding['sha256']
        receipt=json.loads(path.read_text());assert receipt['engine']==engine and receipt['revision']==pins[engine]['revision']
        assert receipt['exit_code']==0 and receipt['tracked_sources_unchanged']
        expected={prefix+c.replace('/','.'):methods for c,methods in mapping.items()}
        assert receipt['expected']==expected
        assert receipt['missing_cases']==receipt['unexpected_cases']==[] and receipt['duplicate_cases']==0
        assert sha(base/engine/'maven.log')==receipt['log_sha256']
        assert sha(root/receipt['license'])==receipt['license_sha256']
        for source,row in receipt['sources'].items():
            assert sha(root/row['archive'])==row['archive_sha256']==row['original_sha256']
        assert len(receipt['reports'])==len(expected)
        found=set()
        for report in receipt['reports']:
            cls=report['class'];assert cls in expected and cls not in found;found.add(cls)
            assert sha(root/report['path'])==report['sha256']
            suite=ET.parse(root/report['path']).getroot();cases=suite.findall('testcase')
            names=[c.attrib['name'] for c in cases]
            assert len(names)==len(set(names))==len(expected[cls]) and set(names)==set(expected[cls])
            assert int(suite.attrib['tests'])==len(names)
            assert all(int(suite.attrib[k])==0 for k in ('errors','failures','skipped'))
            assert all(not any(c.find(t) is not None for t in ('error','failure','skipped')) for c in cases)
            assert report['cases']==[{'method':n,'status':'passed'} for n in names]
        assert found==set(expected);totals[engine]=sum(map(len,expected.values()))
    assert totals=={'xmage':21,'forge':2}
    return totals

if __name__=='__main__':print(json.dumps(verify(),sort_keys=True))
