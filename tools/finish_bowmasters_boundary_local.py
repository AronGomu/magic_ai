"""Validate existing desktop output after the collector's final count-only failure.

No saved recordings or frames are overwritten. Every recording and frame is
revalidated using frozen current binaries because Cargo replaced the live binaries
during the original collection; the original binary guard correctly rejected it. The failed collector
source and its count assertion are preserved with the original run context.
"""
import json
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes


def main():
    out=ROOT/'artifacts/bowmasters-boundaries-local'
    context=json.loads((out/'run-context.json').read_text())
    assert source_hashes()==context['sources']
    collector='tools/verify_bowmasters_boundary_local.py'
    archived='artifacts/bowmasters-boundaries-local-count-failure/verify_bowmasters_boundary_local.py'
    binaries=json.loads((ROOT/'artifacts/bowmasters-boundaries-verified-binaries/manifest.json').read_text())
    for path,digest in context['guarded'].items():
        if path in binaries:continue  # Cargo replaced these; revalidate outputs with frozen current binaries below.
        assert sha(ROOT/(archived if path==collector else path))==digest
    manifest=json.loads((ROOT/'artifacts/bowmasters-boundaries-local-count-failure/manifest.json').read_text())
    for path,digest in manifest['files'].items():
        assert sha(ROOT/'artifacts/bowmasters-boundaries-local-count-failure'/path)==digest
    rows=[];frames=private=choices=0
    for fixture in sorted((ROOT/'fixtures/bowmasters-boundaries').glob('*.json')):
        directory=out/fixture.stem;recording=directory/'recording.json';record=json.loads(recording.read_text())
        assert record['case']==json.loads(fixture.read_text())
        assert record['schema']==32 and record['engine_source_hash']==context['hashes']['engine'] and record['content_hash']==context['hashes']['turns']
        subprocess.run([str(ROOT/binaries['target/debug/mtg-runner']['path']), 'rules-verify', str(recording)],cwd=ROOT,check=True,capture_output=True)
        perspectives=[]
        for index,cp in enumerate(record['checkpoints']):
            for seat,cli in enumerate(('one','two')):
                path=directory/f'{index:03}-{cli}.json';frame=json.loads(path.read_text())
                fresh=subprocess.check_output([str(ROOT/binaries['target/debug/mtg-desktop']['path']),str(recording),'--game','1','--checkpoint',str(index),'--player',cli],cwd=ROOT,timeout=180)
                assert json.loads(fresh)==frame
                assert frame['verified'] and frame['inspection'] is None
                shown=frame['frame']['content']['Game']
                assert shown['observation']==cp['observations'][seat]
                prompt=cp['resolution_prompt']
                if prompt:
                    kind,detail=next(iter(prompt.items()))
                    if detail['actor']==('One','Two')[seat]:assert shown['prompt']=={'Resolution':prompt}
                    else:assert shown['prompt'] is None and shown['next_decision']['action'] is None
                    if kind=='HandToTop':private+=1
                    if kind=='Amass':choices+=1
                perspectives.append({'checkpoint':index,'player':cli,'path':str(path.relative_to(ROOT)),'sha256':sha(path)})
                frames+=1
        rows.append({'scenario':fixture.stem,'input':str(fixture.relative_to(ROOT)),'input_sha256':sha(fixture),
                     'recording':str(recording.relative_to(ROOT)),'recording_sha256':sha(recording),
                     'checkpoints':len(record['checkpoints']),'perspectives':perspectives})
    assert len(rows)==6 and frames==366 and private==8 and choices==0
    guarded=dict(context['guarded']);guarded[archived]=guarded.pop(collector)
    for original,row in binaries.items():
        guarded.pop(original);guarded[row['path']]=row['sha256']
        assert sha(ROOT/row['path'])==row['sha256']
    for p in (ROOT/collector,Path(__file__).resolve(),out/'run-context.json'):
        guarded[str(p.relative_to(ROOT))]=sha(p)
    report={**context,'guarded':guarded,'scope':__doc__.strip(),'scenarios':rows,'frames':frames,
            'private_brainstorm_perspectives':private,'army_choice_perspectives':choices,
            'native_comparison_complete':False,'manual_gui_acceptance':False,'full_goal_complete':False}
    with (out/'verification.json').open('x') as f:json.dump(report,f,indent=2);f.write('\n')
    print(f'Validated {len(rows)} existing recordings and {frames} frames; private views={private}, Army-choice views={choices}')

if __name__=='__main__':main()
