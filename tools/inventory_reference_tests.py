#!/usr/bin/env python3
"""Inventory pinned Java test sources without claiming applicability or execution."""
import hashlib,json,re,subprocess
from pathlib import Path
from normalize_oracle import atomic_json
ROOT=Path(__file__).resolve().parents[1]
def inventory():
    pins=json.loads((ROOT/'data/reference-engines.json').read_text())
    results={}
    for name,pin in sorted(pins.items()):
        root=ROOT/'.tmp/references'/name
        revision=subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip()
        if revision!=pin['revision']:raise ValueError('Reference revision mismatch: '+name)
        ledger_path=ROOT/'data/references'/name/'dispositions.json'
        ledger=json.loads(ledger_path.read_text()) if ledger_path.exists() else {}
        executed={(case['file'],case.get('source_sha256')) for case in ledger.get('cases',[])} if ledger.get('revision')==revision else set()
        records=[]
        tracked=subprocess.check_output(['git','ls-tree','-r','--name-only','HEAD'],cwd=root,text=True).splitlines()
        for relative in sorted(name for name in tracked if name.endswith('.java')):
            path=root/relative
            if '/src/test/' not in '/'+relative or '/target/' in relative:continue
            raw=path.read_bytes();text=raw.decode('utf-8',errors='replace')
            markers=[{'line':i,'text':line.strip()} for i,line in enumerate(text.splitlines(),1)
                     if re.search(r'@(Test|Ignore|Disabled)\b|enabled\s*=\s*false',line)]
            source_hash=hashlib.sha256(raw).hexdigest()
            records.append({'path':relative,'sha256':source_hash,
                            'test_markers':markers,'applicability':'unreviewed',
                            'disposition':'see per-case dispositions.json; baseline execution recorded' if (relative,source_hash) in executed else 'not_run',
                            'source':pin['source']+'/blob/'+revision+'/'+relative})
        if not records:raise ValueError('No test sources: '+name)
        license_path=root/('LICENSE.txt' if name=='xmage' else 'LICENSE')
        license_bytes=license_path.read_bytes()
        destination=ROOT/'data/references'/name;destination.mkdir(parents=True,exist_ok=True)
        (destination/license_path.name).write_bytes(license_bytes)
        result={'revision':revision,'source':pin['source'],'license_file':license_path.name,
                'license_sha256':hashlib.sha256(license_bytes).hexdigest(),
                'inventory_method':'All Java sources under src/test; lexical annotations include comments and require review',
                'files':records}
        atomic_json(destination/'test-inventory.json',result)
        results[name]={'java_test_source_files':len(records),'files_with_disable_markers':sum(any(re.search(r'@(Ignore|Disabled)\b|enabled\s*=\s*false',m['text']) for m in r['test_markers']) for r in records)}
    print(json.dumps(results,indent=2))
if __name__=='__main__':inventory()
