#!/usr/bin/env python3
"""Produce an auditable normalized union without inventing taxonomy or completeness."""
from collections import Counter
import hashlib,json
from pathlib import Path
from normalize_oracle import atomic_json
ROOT=Path(__file__).resolve().parents[1]
def canonical_hash(value):
    return hashlib.sha256(json.dumps(value,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()).hexdigest()
def normalize_deck(cards,names):
    result={}
    for zone in ('main','sideboard'):
        counts=Counter()
        for name,quantity in cards[zone].items():
            if name not in names:raise ValueError('Unresolved Oracle name: '+name)
            if not isinstance(quantity,int) or isinstance(quantity,bool) or quantity<1:raise ValueError('Invalid quantity')
            counts[names[name]]+=quantity
        result[zone]=dict(sorted(counts.items()))
    return result

def assemble(inventories,catalog,taxonomy=None,event_aliases=None,event_platforms=None):
    taxonomy=taxonomy or {}
    event_aliases=event_aliases or {}
    event_platforms=event_platforms or {}
    submissions={};variants={};errors=[];labels=Counter();input_gaps=[];source_review=[]
    for dataset,inventory in inventories.items():
        if inventory.get('failures'):input_gaps.append({'dataset':dataset,'reason':'acquisition failures'})
        events=inventory.get('events',{})
        if dataset=='mtgtop8':
            if not inventory.get('index_exhausted'):input_gaps.append({'dataset':dataset,'reason':'index not exhausted'})
            if any(e.get('recovered_lists')!=e.get('expected_published_lists') or 'recovered_lists' not in e for e in events.values()):
                input_gaps.append({'dataset':dataset,'reason':'event roster incomplete'})
        elif dataset=='deckscout' and not inventory.get('enumeration_reached_start_boundary'):
            input_gaps.append({'dataset':dataset,'reason':'start boundary not reached'})
        elif dataset=='goldfish':
            if not inventory.get('roster_enumeration_complete'):
                input_gaps.append({'dataset':dataset,'reason':'primary archetype roster incomplete'})
            if (not inventory.get('deck_contents_complete') or
                    inventory.get('expected_decks') != len(inventory['decks'])):
                input_gaps.append({'dataset':dataset,'reason':'primary deck contents incomplete'})
            if not inventory.get('as_of_original_capture_verified'):
                source_review.append({'dataset':dataset,'reason':'availability at original ranking capture unverified'})
        decks=inventory['decks']
        if isinstance(decks,dict):decks=decks.values()
        for deck in decks:
            label=deck.get('source_archetype') or 'UNKNOWN'
            labels[(dataset,label)]+=1
            source=deck['source']
            event_url=deck.get('event_source',source.split('#',1)[0])
            platform=event_platforms.get(event_url,deck['platform'])
            if platform != deck['platform'] and (event_url not in event_aliases or deck['platform'] != 'Unverified'):
                raise ValueError('Event reconciliation contradicts source platform: '+source)
            try: normalized=normalize_deck(deck['cards'],catalog['names'])
            except ValueError as exc:
                errors.append({'source':source,'error':str(exc)});continue
            main_count=sum(normalized['main'].values())
            side_count=sum(normalized['sideboard'].values())
            if main_count<60 or side_count>15:
                source_review.append({'dataset':dataset,'source':source,'reason':'published deck size requires reconciliation',
                                      'main_count':main_count,'sideboard_count':side_count})
            if deck.get('membership_consistent') is False:
                source_review.append({'dataset':dataset,'source':source,'reason':'widget archetype differs from roster membership'})
            if platform=='Unverified':
                source_review.append({'dataset':dataset,'source':source,'reason':'paper or MTGO platform unverified'})
            if not inventory['start']<=deck['event_date']<=inventory['end']:
                errors.append({'source':source,'error':'date outside frozen source window'});continue
            # No cross-source event identity is inferred from dates or deck equality.
            event_id=event_aliases.get(event_url,dataset+':'+event_url)
            variant_id=canonical_hash(normalized)
            submission_id=canonical_hash([event_id,deck['player'].casefold(),variant_id])
            assignment=taxonomy.get(dataset,{}).get(label,{'status':'needs_review'})
            observation={'dataset':dataset,'source':source,'source_sha256':deck['source_sha256'],
                         'source_archetype':label,'taxonomy':assignment,
                         'source_event':event_url,'event_date':deck['event_date'],
                         'event':deck['event'],'player':deck['player'],'platform':deck['platform']}
            # Preserve primary-source membership and original event links for
            # reconciliation; do not infer either from a deck's display label.
            for field in ('archetype_path','roster_memberships','membership_consistent','original_source',
                          'source_deck_size','widget_source','captured_at'):
                if field in deck: observation[field]=deck[field]
            if submission_id in submissions and (submissions[submission_id]['event_date'] != deck['event_date'] or
                                                 submissions[submission_id]['platform'] != platform):
                raise ValueError('Event alias would merge contradictory source metadata: '+source)
            record=submissions.setdefault(submission_id,{'event_id':event_id,'event_date':deck['event_date'],
                'event':deck['event'],'player':deck['player'],'platform':platform,
                'variant_id':variant_id,'observations':[]})
            if observation not in record['observations']:record['observations'].append(observation)
            variants.setdefault(variant_id,{'cards':normalized,'submissions':[]})
            if submission_id not in variants[variant_id]['submissions']:variants[variant_id]['submissions'].append(submission_id)
    # Matching event/name with different lists remains multiple variants and a
    # review item, never a guessed correction to one publisher's deck.
    same_player={}
    linked_events=set(event_aliases.values())
    for sid,record in submissions.items():
        if record['event_id'] not in linked_events:continue
        key=(record['event_id'],record['player'].casefold())
        same_player.setdefault(key,[]).append(sid)
    submission_review=[]
    for (event_id,player),ids in sorted(same_player.items()):
        if len(ids)>1 and len({o['dataset'] for sid in ids for o in submissions[sid]['observations']})>1:
            submission_review.append({'event_id':event_id,'player_key':player,
                                      'reason':'different normalized lists for the same displayed player in a linked event',
                                      'submissions':sorted(ids)})
    pending=[{'dataset':dataset,'source_archetype':label,'published_lists':count}
             for (dataset,label),count in sorted(labels.items())
             if taxonomy.get(dataset,{}).get(label,{}).get('status') not in ('selected','excluded')]
    return {'schema_version':1,'complete_all_variants':False,
            'scope':'Candidate union of archived paper and MTGO published lists; selected taxonomy is not frozen',
            'submissions':submissions,'variants':variants,'normalization_failures':errors,
            'acquisition_gaps':input_gaps,'taxonomy_pending':pending,
            'source_review':source_review,
            'submission_review':submission_review,
            'event_identity_policy':'Only evidence-verified event aliases merge sources; identical lists alone never identify an event. Original event/player/platform metadata remains on each observation.',
            'remaining_gates':['selected top-20 taxonomy and ranking-window reconciliation',
                'cross-source event/submission reconciliation','semantic reference closure',
                'historical legality and full validation matrix','published source anomalies and capture availability']}

def main():
    inventories={};source_hashes={}
    for path in sorted((ROOT/'data/corpus').glob('*/inventory.json')):
        raw=path.read_bytes();inventories[path.parent.name]=json.loads(raw)
        source_hashes[str(path.relative_to(ROOT))]=hashlib.sha256(raw).hexdigest()
    catalog_path=ROOT/'data/oracle/bulk-catalog.json'
    catalog=json.loads(catalog_path.read_text())
    source_hashes[str(catalog_path.relative_to(ROOT))]=hashlib.sha256(catalog_path.read_bytes()).hexdigest()
    from reconcile_events import OUTPUT as event_review_path, load_verified
    review=load_verified(ROOT)
    result=assemble(inventories,catalog,event_aliases=review['event_aliases'],event_platforms=review['event_platforms'])
    source_hashes[str(event_review_path)]=hashlib.sha256((ROOT/event_review_path).read_bytes()).hexdigest()
    result['input_hashes']=source_hashes
    atomic_json(ROOT/'data/corpus/normalized-union.json',result)
    print(json.dumps({'submissions':len(result['submissions']),'variants':len(result['variants']),
                      'normalization_failures':len(result['normalization_failures']),
                      'unreviewed_source_labels':len(result['taxonomy_pending']),
                      'acquisition_gaps':result['acquisition_gaps']}))
if __name__=='__main__':main()
