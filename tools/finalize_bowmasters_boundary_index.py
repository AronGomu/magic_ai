"""Finalize the evidence index after its redirected seal log has closed.

The indexer included its own still-open stdout log before printing its completion
line. Preserve that initial index, permit exactly that one log hash to advance,
and verify every other indexed byte before publishing the corrected index.
"""
import json
import shutil
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes


def main():
    index=ROOT/'artifacts/bowmasters-boundaries-evidence.json'
    value=json.loads(index.read_text())
    log='artifacts/bowmasters-boundaries-seal-second.log'
    changed=[p for p,h in value['evidence'].items() if sha(ROOT/p)!=h]
    assert changed==[log], changed
    assert (ROOT/log).read_text()=='Sealed 1502 evidence files, 183 archived sources, four binaries; 214 scenarios, 202 exact and 12 preserved discrepancies\n'
    assert value['runtime_sources']==source_hashes()
    archive=ROOT/'artifacts/bowmasters-boundaries-seal-finalization';archive.mkdir(exist_ok=False)
    before=archive/'initial-evidence.json';shutil.copy2(index,before)
    script=Path(__file__).resolve();saved=archive/script.name;shutil.copy2(script,saved)
    value['evidence'][log]=sha(ROOT/log)
    for path in (before,script,saved):value['evidence'][str(path.relative_to(ROOT))]=sha(path)
    value['seal_finalization']={'reason':__doc__.strip(),'initial_index':str(before.relative_to(ROOT)),
                                'initial_index_sha256':sha(before),'closed_log':log}
    assert all(sha(ROOT/p)==h for p,h in value['evidence'].items())
    temporary=archive/'final-evidence.json'
    with temporary.open('x') as stream:json.dump(value,stream,indent=2);stream.write('\n')
    shutil.copy2(temporary,index)
    assert all(sha(ROOT/p)==h for p,h in json.loads(index.read_text())['evidence'].items())
    print(f'Finalized and checked {len(value["evidence"])} immutable evidence entries')

if __name__=='__main__':main()
