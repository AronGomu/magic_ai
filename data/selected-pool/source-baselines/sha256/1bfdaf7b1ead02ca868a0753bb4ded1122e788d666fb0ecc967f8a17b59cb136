#!/usr/bin/env python3
"""Acquire published paper Legacy lists from MTGTop8's two-month event index.
The declared dataset is published lists, not a census of event participants.
"""
from collections import Counter
from datetime import datetime
from pathlib import Path
from urllib.parse import urljoin, urlparse, parse_qs
import argparse, json, re
from collect_deckscout import Archive, digest
from normalize_oracle import atomic_json
ROOT=Path(__file__).resolve().parents[1]
BASE='https://www.mtgtop8.com/'

def index_events(soup):
    result={}
    for row in soup.select('tr.hover_tr'):
        link=row.select_one('a[href^="event?e="]')
        if link is None: continue
        date=row.find('td',class_='S12')
        if date is None: raise ValueError('Event row has no date')
        date=datetime.strptime(date.get_text(strip=True),'%d/%m/%y').date().isoformat()
        platform=row.select_one('img[title="Paper"],img[title="MTG Online"],img[title="Online Other"]')
        if platform is None: raise ValueError('Unknown event platform')
        url=urljoin(BASE,link['href'])
        result[url]={'date':date,'name':link.parent.get_text(' ',strip=True),'platform':platform['title']}
    if not result: raise ValueError('No dated event rows found')
    return result

def event_decks(soup):
    decks={}
    for player in soup.select('a.player'):
        container=player.parent.parent
        anchor=container.select_one('a[href*="&d="]')
        if anchor is None: raise ValueError('No deck link for player')
        query=parse_qs(urlparse(anchor['href']).query)
        key=query['d'][0]
        record={'deck_id':key,'source':urljoin(BASE+'event',anchor['href']),
                'player':player.get_text(' ',strip=True),'source_archetype':anchor.get_text(' ',strip=True)}
        if key in decks and decks[key]!=record: raise ValueError('Conflicting submission')
        decks[key]=record
    if not decks: raise ValueError('No published decks found in event')
    return decks

def parse_deck(soup, expected_deck_id=None):
    if expected_deck_id is not None:
        export=soup.select_one('a[href^="mtgo?d="]')
        if export is None or parse_qs(urlparse(export['href']).query).get('d') != [expected_deck_id]:
            raise ValueError('Returned page is not the requested deck')
    sections={'main':Counter(),'sideboard':Counter()}
    for row in soup.select('.deck_line'):
        prefix=row.get('id','')[:2]
        if prefix not in ('md','sb'): raise ValueError('Unexpected card zone: '+prefix)
        name=row.select_one('span.L14')
        if name is None: raise ValueError('Missing card name')
        count=re.match(r'^(\d+)\s',row.get_text(' ',strip=True))
        if count is None or int(count[1])<1: raise ValueError('Invalid card quantity')
        sections['main' if prefix=='md' else 'sideboard'][name.get_text(' ',strip=True)]+=int(count[1])
    counts=re.search(r'\bMD\s+(\d+)\s+SB\s+(\d+)\b',soup.get_text(' ',strip=True))
    if counts is None: raise ValueError('Missing displayed deck counts')
    if [sum(section.values()) for section in sections.values()]!=[int(counts[1]),int(counts[2])]:
        raise ValueError('Parsed card counts disagree with page totals')
    if int(counts[1])<60 or int(counts[2])>15: raise ValueError('Unexpected constructed deck size')
    return {zone:dict(sorted(cards.items())) for zone,cards in sections.items()}

def collect(output,start,end):
    # MTGTop8 declares ISO-8859-1 in its HTTP Content-Type.
    archive=Archive(output/'sources',encoding='iso-8859-1')
    result={'schema_version':1,'start':start,'end':end,'source':BASE,
            'scope':'Paper Legacy lists published in MTGTop8 two-month event index, filtered to fixed dates',
            'complete_all_variants':False,'index_exhausted':False,'pages':[],
            'events':{},'decks':{},'failures':[]}
    def save(): atomic_json(output/'inventory.json',result)
    url=BASE+'format?f=LE&meta=39'
    seen=set()
    # Follow actual Next links; do not infer coverage from an old event in a
    # page because late additions can make event publication order nonmonotonic.
    while url and len(seen)<100:
        if url in seen: raise ValueError('Pagination cycle')
        seen.add(url)
        soup,meta=archive.get(url)
        events=index_events(soup)
        result['pages'].append(meta)
        for event_url,event in events.items():
            if start<=event['date']<=end and event['platform']=='Paper':
                event['index_source_sha256']=meta['sha256']
                result['events'][event_url]=event
        next_link=next((a for a in soup.select('a[href]') if a.get_text(strip=True)=='Next'),None)
        url=urljoin(url,next_link['href']) if next_link else None
        save()
    result['index_exhausted']=url is None
    save()
    print('Selected paper events:',len(result['events']),flush=True)
    for url,event in sorted(result['events'].items()):
        try:
            soup,meta=archive.get(url)
            entries=event_decks(soup)
            event['source_sha256']=meta['sha256']
            event['expected_published_lists']=len(entries)
            for key,entry in sorted(entries.items()):
                try:
                    page,deck_meta=archive.get(entry['source'])
                    cards=parse_deck(page,key)
                    record={**entry,'source_sha256':deck_meta['sha256'],'event_source':url,
                            'event_date':event['date'],'event':event['name'],'platform':'Paper',
                            'selected_archetype':None,'cards':cards,
                            'variant_sha256':digest(json.dumps(cards,sort_keys=True,separators=(',',':')).encode())}
                    if key in result['decks'] and result['decks'][key]!=record:
                        raise ValueError('Conflicting global deck id')
                    result['decks'][key]=record
                except Exception as exc:
                    result['failures'].append({'source':entry['source'],'error':str(exc)})
                    if 'HTTP 429' in str(exc): save(); raise
                save()
            event['recovered_lists']=sum(d['event_source']==url for d in result['decks'].values())
            print(event['date'],event['name'],event['recovered_lists'],'/',len(entries),flush=True)
        except Exception as exc:
            result['failures'].append({'source':url,'error':str(exc)})
            if 'HTTP 429' in str(exc): save(); raise
        save()
    print(json.dumps({'events':len(result['events']),'decks':len(result['decks']),
                      'failures':len(result['failures']),'index_exhausted':result['index_exhausted']}))
    return result

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output',type=Path,default=ROOT/'data/corpus/mtgtop8')
    parser.add_argument('--start',default='2026-10-16')
    parser.add_argument('--end',default='2026-11-14')
    args=parser.parse_args()
    datetime.strptime(args.start,'%Y-%m-%d');datetime.strptime(args.end,'%Y-%m-%d')
    if args.start>args.end:parser.error('start must precede end')
    result=collect(args.output,args.start,args.end)
    raise SystemExit(bool(result['failures']) or not result['index_exhausted'])
