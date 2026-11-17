#!/usr/bin/env python3
"""Archive public MTGO event pages and recover every published list in a fixed window.
The source's published results are not a census of entrants or paper events.
"""
from pathlib import Path
from datetime import datetime, timezone
import argparse, collections, gzip, hashlib, json, re, time
import requests
from bs4 import BeautifulSoup

ROOT = Path(__file__).resolve().parents[1]
BASE = 'https://deckscout.fyi'

def digest(data):
    return hashlib.sha256(data).hexdigest()

def deck_rows(text):
    rows = {'main': collections.Counter(), 'sideboard': collections.Counter()}
    zone = 'main'
    for line in text.strip().splitlines():
        if not line.strip():
            zone = 'sideboard'
            continue
        match = re.fullmatch(r'(\d+) (.+)', line.strip())
        if not match or int(match[1]) < 1:
            raise ValueError(f'Invalid card row: {line!r}')
        rows[zone][match[2]] += int(match[1])
    if sum(rows['main'].values()) < 60 or sum(rows['sideboard'].values()) > 15:
        raise ValueError('Unexpected main/sideboard size')
    return {k: dict(sorted(v.items())) for k,v in rows.items()}

class Archive:
    def __init__(self, root, encoding=None):
        self.root = root
        self.encoding = encoding
        root.mkdir(parents=True, exist_ok=True)
        self.session = requests.Session()
        self.session.headers['User-Agent'] = 'Magic_AI-CorpusResearch/0.1 (local research; archived requests)'
    def get(self, url):
        key = digest(url.encode())
        meta = self.root / (key+'.json')
        body = self.root / (key+'.html.gz')
        if meta.exists() and body.exists():
            record = json.loads(meta.read_text())
            data = gzip.decompress(body.read_bytes())
            if digest(data) != record['sha256']:
                raise ValueError('Archive checksum mismatch: '+url)
        else:
            time.sleep(.2)
            response = self.session.get(url, timeout=30)
            data = response.content
            record = {'url':url,'final_url':response.url,'status':response.status_code,
                      'captured_at':datetime.now(timezone.utc).isoformat(),'sha256':digest(data)}
            body.write_bytes(gzip.compress(data,mtime=0))
            meta.write_text(json.dumps(record,indent=2)+'\n')
        if record['status'] != 200:
            raise ValueError(f"HTTP {record['status']}: {url}")
        return BeautifulSoup(data,'html.parser',from_encoding=self.encoding), record

def collect(output, start, end):
    archive = Archive(output/'sources')
    events = {}
    boundary = False
    failures = []
    for page in range(1, 31):
        url = BASE+f'/mtgo/legacy/page/{page}/'
        soup,meta = archive.get(url)
        links = soup.select('a[href^="/mtgo/tournament/"]')
        if not links:
            raise ValueError('No event links on index '+url)
        dates = []
        for link in links:
            date_node = link.find('h4')
            if date_node is None:
                raise ValueError('Missing event date')
            date_text = date_node.get_text(' ',strip=True)
            date = None
            for fmt in ('%B %d, %Y', '%b %d, %Y %I:%M %p'):
                try: date = datetime.strptime(date_text,fmt).date().isoformat(); break
                except ValueError: pass
            if date is None: raise ValueError('Unknown date: '+date_text)
            dates.append(date)
            if start <= date <= end:
                text = link.get_text(' ',strip=True)
                count = re.search(r'(\d+) Decks',text)
                if not count: raise ValueError('No published deck count')
                events[link['href']]={'date':date,'name':link.h3.get_text(' ',strip=True),
                    'expected_decks':int(count[1]),'index_source':meta}
        if min(dates) < start:
            boundary = True
            break
    decks = {}
    for path,event in sorted(events.items()):
        url = BASE+path
        try:
            soup,meta = archive.get(url)
            recovered=[]
            for node in soup.select('[id^="decklist-"]'):
                payload = node.select_one('[data-deck]')
                player = node.select_one('a[href^="/player/"]')
                if payload is None or player is None:
                    raise ValueError('Missing deck payload/player')
                badge = player.parent.find('span')
                rows = deck_rows(payload['data-deck'])
                deck_id = node['id']
                record={'source':url+'#'+deck_id,'source_sha256':meta['sha256'],
                        'event_date':event['date'],'event':event['name'],'platform':'MTGO',
                        'player':player.get_text(strip=True),
                        'source_archetype':badge.get_text(strip=True) if badge else None,
                        'selected_archetype':None, 'cards':rows,
                        'variant_sha256':digest(json.dumps(rows,sort_keys=True,separators=(',',':')).encode())}
                key=path+deck_id
                if key in decks and decks[key] != record: raise ValueError('Conflicting submission')
                recovered.append((key,record))
            if len(recovered) != event['expected_decks']:
                raise ValueError(f"Expected {event['expected_decks']} decks, parsed {len(recovered)}")
            decks.update(recovered)
            event['source']=meta
            event['recovered_decks']=len(recovered)
            print(f"{event['date']} {event['name']}: {len(recovered)}",flush=True)
        except Exception as exc:
            failures.append({'source':url,'error':str(exc)})
    result={'schema_version':1,'source':BASE,'start':start,'end':end,
            'enumeration_reached_start_boundary':boundary,'complete_all_variants':False,
            'scope':'All published Legacy MTGO lists on Deck Scout in window; paper and original-ranking taxonomy reconciliation outstanding',
            'events':events,'failures':failures,'decks':list(decks.values())}
    output.mkdir(parents=True,exist_ok=True)
    (output/'inventory.json').write_text(json.dumps(result,indent=2,ensure_ascii=False)+'\n')
    print(json.dumps({'events':len(events),'decks':len(decks),'variants':len({d['variant_sha256'] for d in decks.values()}),'failures':failures}))
    return result

if __name__ == '__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--start',default='2026-10-16')
    parser.add_argument('--end',default='2026-11-14')
    parser.add_argument('--output',type=Path,default=ROOT/'data/corpus/deckscout')
    args=parser.parse_args()
    datetime.strptime(args.start,'%Y-%m-%d'); datetime.strptime(args.end,'%Y-%m-%d')
    if args.start > args.end: parser.error('start must precede end')
    result=collect(args.output,args.start,args.end)
    raise SystemExit(1 if result['failures'] or not result['enumeration_reached_start_boundary'] else 0)
