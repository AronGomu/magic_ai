#!/usr/bin/env python3
"""Build an offline, identity-normalized corpus from a pinned Scryfall bulk file.
All bulk metadata is retained for future name-a-card rules, without playable flags.
"""
import argparse
import collections
from datetime import datetime, timezone
import gzip
import hashlib
import json
from pathlib import Path
import requests
import re
from normalize_oracle import atomic_json
ROOT = Path(__file__).resolve().parents[1]

def read_cards(path):
    with gzip.open(path, 'rt', encoding='utf-8') as stream:
        for line in stream:
            if line.strip():
                yield json.loads(line)

def name_key(name):
    # MTGTop8 writes split/room names with one slash; Scryfall uses two.
    return re.sub(r'\s+/{1,2}\s+', ' // ', name).casefold()

def resolve(cards, names, reference_cards=(), overrides=None):
    objects = {}
    aliases = collections.defaultdict(set)
    exact_names = collections.defaultdict(set)
    printing_ids = {}
    for card in cards:
        identity = card.get('oracle_id', card['id'])
        if identity in objects:
            raise ValueError('Duplicate Oracle identity in bulk source: ' + identity)
        objects[identity] = card
        printing_ids[card['id']] = identity
        if card.get('layout') != 'art_series':
            exact_names[name_key(card['name'])].add(identity)
            for face in card.get('card_faces', []):
                aliases[name_key(face['name'])].add(identity)
    bulk_count = len(objects)
    for card in reference_cards:
        identity = card.get('oracle_id', card['id'])
        objects.setdefault(identity, card)
        printing_ids[card['id']] = identity
    overrides = overrides or {}
    resolved = {}
    failures = []
    selected = set()
    for name in sorted(names):
        matches = exact_names.get(name_key(name)) or aliases.get(name_key(name), set())
        matches = {key for key in matches if objects[key].get('layout') not in ('token','double_faced_token','emblem')}
        if name in overrides:
            override = overrides[name]
            if override['oracle_id'] not in objects or not override.get('reason'):
                raise ValueError('Invalid reviewed name override: ' + name)
            matches = {override['oracle_id']}
        if len(matches) != 1:
            failures.append({'name': name, 'reason': 'missing' if not matches else 'ambiguous', 'candidates': sorted(matches)})
        else:
            identity = next(iter(matches))
            resolved[name] = identity
            selected.add(identity)
    references = set()
    edges = []
    # A shared token's all_parts includes backlinks to unrelated producers.
    # Only forward links from the requested card pool are followed here.
    for identity in sorted(selected):
        card = objects[identity]
        for part in card.get('all_parts', []):
            if part['id'] == card['id']:
                continue
            target = printing_ids.get(part['id'])
            if target is None:
                matches = exact_names.get(name_key(part['name'])) or aliases.get(name_key(part['name']), set())
                if len(matches) == 1:
                    target = next(iter(matches))
            if target is None:
                failures.append({'reference': part, 'source': identity, 'reason': 'unresolved reference'})
            else:
                references.add(target)
                edges.append({'source': identity, 'target': target, 'component': part.get('component')})
    return {
        'schema_version': 2, 'names': resolved,
        'name_matching': 'Case-insensitive; whitespace-delimited single and double slash are equivalent; exact whole name precedes face alias',
        'objects': {key: objects[key] for key in sorted(selected | references)},
        'reference_edges': edges, 'failures': failures,
        'requested_name_count': len(names), 'selected_identity_count': len(selected),
        'referenced_identity_count': len(references - selected),
        'bulk_object_count': bulk_count,
        'historical_legality_verified': False,
        'acquisition_complete': not failures,
        'semantic_reference_closure_verified': False,
        'reference_closure': 'Forward all_parts only; semantic Oracle dependencies still require review',
        'playable_cards': [],
    }

def download(root):
    index = json.loads((root/'bulk-index.json').read_text())
    entry = next(e for e in index['data'] if e['type'] == 'oracle_cards')
    uri = entry['jsonl_download_uri']
    destination = root / uri.rsplit('/', 1)[1]
    manifest = destination.with_suffix(destination.suffix+'.manifest.json')
    if destination.exists():
        if not manifest.exists():
            raise ValueError('Existing bulk file has no manifest')
        record = json.loads(manifest.read_text())
        if hashlib.sha256(destination.read_bytes()).hexdigest() != record['sha256']:
            raise ValueError('Bulk checksum mismatch')
        return destination, record
    with requests.get(uri, headers={'User-Agent': 'Magic_AI/0.1 (local corpus research)'}, stream=True, timeout=60) as response:
        response.raise_for_status()
        temporary = destination.with_suffix('.partial')
        digest = hashlib.sha256()
        size = 0
        with temporary.open('wb') as output:
            for chunk in response.iter_content(1024*1024):
                output.write(chunk)
                digest.update(chunk)
                size += len(chunk)
        if size != entry['compressed_size']:
            raise ValueError(f'Bulk size mismatch: expected {entry["compressed_size"]}, received {size}')
        # Parse every row before accepting the compressed artifact.
        count = sum(1 for _ in read_cards(temporary))
        record = {'url': uri, 'source_updated_at': entry['updated_at'],
                  'captured_at': datetime.now(timezone.utc).isoformat(),
                  'sha256': digest.hexdigest(), 'bytes': size, 'card_records': count,
                  'index_sha256': hashlib.sha256((root/'bulk-index.json').read_bytes()).hexdigest()}
        temporary.replace(destination)
        atomic_json(manifest, record)
        return destination, record

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--bulk', type=Path, help='Use an existing gzip JSONL bulk file without network access')
    args = parser.parse_args()
    root = ROOT/'data/oracle'
    if args.bulk:
        path = args.bulk
        source = {'path': str(path), 'sha256': hashlib.sha256(path.read_bytes()).hexdigest()}
    else:
        path, source = download(root)
    names = set((ROOT/'docs/GRILL_2026_11_14_rust_mtg/legacy-scope/provisional-card-names.txt').read_text().splitlines())
    corpus_inputs = []
    for inventory_path in sorted((ROOT/'data/corpus').glob('*/inventory.json')):
        raw = inventory_path.read_bytes()
        inventory = json.loads(raw)
        decks = inventory['decks']
        if isinstance(decks, dict):
            decks = decks.values()
        for deck in decks:
            for zone in deck['cards'].values():
                names.update(zone)
        corpus_inputs.append({'path': str(inventory_path.relative_to(ROOT)),
                              'sha256': hashlib.sha256(raw).hexdigest()})
    reference_cards = []
    reference_evidence = []
    for meta in sorted((root/'responses').glob('*.meta.json')):
        record = json.loads(meta.read_text())
        if record['status'] != 200:
            continue
        response_path = meta.with_name(meta.name.replace('.meta.json', '.json'))
        data = response_path.read_bytes()
        if hashlib.sha256(data).hexdigest() != record['sha256']:
            raise ValueError('Cached reference checksum mismatch')
        card = json.loads(data)
        if card.get('object') == 'card':
            reference_cards.append(card)
            reference_evidence.append(record)
    overrides_path = root/'name-overrides.json'
    overrides = json.loads(overrides_path.read_text()) if overrides_path.exists() else {}
    result = resolve(read_cards(path), names, reference_cards, overrides)
    result['reviewed_name_overrides'] = overrides
    result['supplemental_reference_sources'] = reference_evidence
    result['source'] = source
    result['corpus_inputs'] = corpus_inputs
    atomic_json(root/'bulk-catalog.json', result)
    print(json.dumps({k: result[k] for k in ['requested_name_count','selected_identity_count','referenced_identity_count','bulk_object_count','acquisition_complete']}))
    print('Unresolved:', len(result['failures']))
    return not result['acquisition_complete']

if __name__ == '__main__':
    raise SystemExit(main())
