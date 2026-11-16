#!/usr/bin/env python3
"""Acquire only unresolved explicit reference URIs from the bulk catalog."""
import hashlib,json,time
from datetime import datetime,timezone
from pathlib import Path
import requests
from normalize_oracle import atomic_json
ROOT=Path(__file__).resolve().parents[1]/'data/oracle'
def main():
    catalog=json.loads((ROOT/'bulk-catalog.json').read_text())
    urls=sorted({f['reference']['uri'] for f in catalog['failures'] if 'reference' in f})
    for meta in (ROOT/'responses').glob('*.meta.json'):
        record=json.loads(meta.read_text())
        if record['status']==429:
            retry=record.get('retry_after')
            delay=float(retry) if retry and str(retry).isdigit() else 60
            if time.time()<datetime.fromisoformat(record['captured_at']).timestamp()+delay:
                raise RuntimeError('Rate-limit cooldown active; no requests made')
    for url in urls:
        if not url.startswith('https://api.scryfall.com/cards/'):
            raise ValueError('Unexpected reference URI')
        time.sleep(1)
        response=requests.get(url,headers={'User-Agent':'Magic_AI/0.1 (local corpus research)','Accept':'application/json'},timeout=30)
        key=hashlib.sha256(url.encode()).hexdigest()
        path=ROOT/'responses'/(key+'.json')
        meta=ROOT/'responses'/(key+'.meta.json')
        if path.exists() or meta.exists():
            raise ValueError('Existing reference cache needs review: '+url)
        temporary=path.with_suffix('.tmp');temporary.write_bytes(response.content);temporary.replace(path)
        atomic_json(meta,{'url':url,'status':response.status_code,'captured_at':datetime.now(timezone.utc).isoformat(),'sha256':hashlib.sha256(response.content).hexdigest(),'retry_after':response.headers.get('Retry-After')})
        response.raise_for_status()  # Includes 429: terminate without requesting the next URI.
        print('Archived',url,flush=True)
if __name__=='__main__':main()
