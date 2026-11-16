#!/usr/bin/env python3
"""Resolve corpus names with cached Scryfall records and bounded dependencies.
Stops immediately on rate limits. Cached errors are never treated as card data.
"""
from pathlib import Path
from datetime import datetime, timezone
import argparse
import hashlib
import json
import time
import requests
ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'data/oracle'

class RateLimited(RuntimeError):
    pass

def atomic_json(path, value):
    temporary = path.with_suffix(path.suffix + '.tmp')
    temporary.write_text(json.dumps(value, indent=2, ensure_ascii=False) + '\n')
    temporary.replace(path)

def run(offline=False):
    OUT.mkdir(parents=True, exist_ok=True)
    cache = OUT / 'responses'
    cache.mkdir(exist_ok=True)
    session = requests.Session()
    session.headers.update({'User-Agent': 'Magic_AI/0.1 (local card corpus research)', 'Accept': 'application/json'})
    # Existing successful exact-name responses remain authoritative for that name.
    # Exact full names from other archived responses can fill missing lookups.
    by_name = {}
    by_uri = {}
    cooldown_until = 0.0
    for meta in sorted(cache.glob('*.meta.json')):
        record = json.loads(meta.read_text())
        if record['status'] == 429:
            retry = record.get('retry_after')
            delay = float(retry) if retry and str(retry).isdigit() else 60.0
            captured = datetime.fromisoformat(record['captured_at']).timestamp()
            cooldown_until = max(cooldown_until, captured + delay)
        if record['status'] != 200:
            continue
        path = meta.with_name(meta.name.replace('.meta.json', '.json'))
        data = path.read_bytes()
        if hashlib.sha256(data).hexdigest() != record['sha256']:
            raise ValueError(f'Corrupt API archive: {path}')
        card = json.loads(data)
        if card.get('object') != 'card':
            continue
        by_name.setdefault(card['name'], card)
        if card.get('uri'):
            by_uri[card['uri']] = card

    def get(url, params=None):
        prepared = requests.Request('GET', url, params=params).prepare().url
        key = hashlib.sha256(prepared.encode()).hexdigest()
        path, meta = cache / (key + '.json'), cache / (key + '.meta.json')
        if path.exists() and meta.exists():
            record = json.loads(meta.read_text())
            if record['status'] == 200:
                data = path.read_bytes()
                if hashlib.sha256(data).hexdigest() != record['sha256']:
                    raise ValueError('Corrupt API archive')
                return json.loads(data)
        if offline:
            raise ValueError('No successful cached response: ' + prepared)
        if time.time() < cooldown_until:
            raise RateLimited('Cached rate-limit cooldown is still active; no request made')
        # Rate-limited cached responses require deliberate retry on a later run.
        # Preserve failed evidence before replacing the active cache entry.
        if meta.exists() and path.exists():
            old = json.loads(meta.read_text())
            history = cache / 'history'
            history.mkdir(exist_ok=True)
            (history / (key + '-' + old['sha256'] + '.json')).write_bytes(path.read_bytes())
            atomic_json(history / (key + '-' + old['sha256'] + '.meta.json'), old)
        time.sleep(.25)
        response = session.get(prepared, timeout=30)
        data = response.content
        temporary = path.with_suffix('.tmp')
        temporary.write_bytes(data)
        temporary.replace(path)
        atomic_json(meta, {'url': prepared, 'status': response.status_code,
                          'captured_at': datetime.now(timezone.utc).isoformat(),
                          'sha256': hashlib.sha256(data).hexdigest(),
                          'retry_after': response.headers.get('Retry-After')})
        if response.status_code == 429:
            raise RateLimited('HTTP 429: acquisition stopped; respect Retry-After before retrying')
        response.raise_for_status()
        return response.json()

    names = set((ROOT / 'docs/GRILL_2026_11_14_rust_mtg/legacy-scope/provisional-card-names.txt').read_text().splitlines())
    extra = ROOT / 'data/corpus/deckscout/inventory.json'
    if extra.exists():
        for deck in json.loads(extra.read_text())['decks']:
            for section in deck['cards'].values():
                names.update(section)
    resolved, objects, failures = {}, {}, []
    pending = set()
    visited = set()
    stopped = False

    def snapshot(complete=False):
        result = {'schema_version': 1, 'assembled_at': datetime.now(timezone.utc).isoformat(),
                  'metadata_dates': 'See archived response metadata; assembly does not refresh source records',
                  'historical_legality_verified': False, 'acquisition_complete': complete,
                  'requested_name_count': len(names), 'names': resolved, 'objects': objects,
                  'failures': failures, 'pending_references': sorted(pending - visited),
                  'reference_closure': 'Forward all_parts from requested cards only; semantic dependencies need audit'}
        atomic_json(OUT / 'catalog.json', result)
        return result

    try:
        for i, name in enumerate(sorted(names)):
            try:
                card = by_name.get(name) or get('https://api.scryfall.com/cards/named', {'exact': name})
                if not card.get('oracle_id'):
                    raise ValueError('Missing Oracle identity')
                resolved[name] = card['oracle_id']
                objects[card['oracle_id']] = card
                # Include forward references, not backlinks from shared tokens.
                pending.update(p['uri'] for p in card.get('all_parts', []) if p['id'] != card['id'])
            except RateLimited:
                raise
            except Exception as exc:
                failures.append({'name': name, 'error': str(exc)})
            if i % 50 == 0:
                snapshot()
                print(f'{i}/{len(names)} names', flush=True)
        snapshot()
        for url in sorted(pending):
            try:
                card = by_uri.get(url) or get(url)
                objects.setdefault(card.get('oracle_id', card['id']), card)
                visited.add(url)
            except RateLimited:
                raise
            except Exception as exc:
                failures.append({'reference': url, 'error': str(exc)})
            if len(visited) % 50 == 0:
                snapshot()
    except RateLimited as exc:
        stopped = True
        failures.append({'rate_limit': str(exc)})
        print(str(exc), flush=True)
    finally:
        result = snapshot(not stopped and not failures and len(resolved) == len(names) and pending == visited)
    print(json.dumps({'names': len(resolved), 'objects': len(objects), 'failures': len(failures),
                      'acquisition_complete': result['acquisition_complete']}))
    return result

if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--offline', action='store_true', help='assemble cached records without network requests')
    args = parser.parse_args()
    result = run(offline=args.offline)
    raise SystemExit(not result['acquisition_complete'])
