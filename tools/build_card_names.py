#!/usr/bin/env python3
"""Derive naming metadata from the pinned complete Oracle bulk snapshot.

This never grants playable support. Face names follow CR 201.4b-f; a combined
multi-face display name is not a choice. Tokens/emblems, art inserts and theme
front cards are not cards for this purpose. A token's name is still admitted if
an actual card independently supplies the same name (CR 201.4).
"""
import collections
import gzip
import hashlib
import json
from pathlib import Path

from normalize_oracle import atomic_json

ROOT = Path(__file__).resolve().parents[1]
SOURCE = 'data/oracle/oracle-cards-20261114220204.jsonl.gz'
EXCLUDED_LAYOUTS = {'token', 'double_faced_token', 'emblem', 'art_series', 'front_card'}
LAND_NAMES = 'data/oracle/land-only-card-names.json'


def build(cards):
    names = set()
    excluded = collections.Counter()
    count = 0
    for card in cards:
        count += 1
        layout = card['layout']
        if layout in EXCLUDED_LAYOUTS:
            excluded[layout] += 1
            continue
        faces = card.get('card_faces') or [card]
        for face in faces:
            name = face.get('name')
            if not isinstance(name, str) or not name.strip() or name != name.strip():
                raise ValueError('Missing or malformed Oracle face name')
            names.add(name)
    return {'schema': 1, 'card_records': count, 'names': sorted(names),
            'excluded_records_by_layout': dict(sorted(excluded.items())),
            'playable_support_granted': False,
            'limits': ['Interchangeable-name equivalence and complete Oracle membership review remain open.',
                       'Names are independent of format legality and supported card implementations.']}


def read_pinned(source, manifest):
    raw = source.read_bytes()
    if hashlib.sha256(raw).hexdigest() != manifest['sha256']:
        raise ValueError('Oracle bulk checksum mismatch')
    for line in gzip.decompress(raw).decode('utf-8').splitlines():
        if line.strip():
            yield json.loads(line)


def land_only_names(cards):
    lands, nonlands = set(), set()
    for card in cards:
        if card['layout'] in EXCLUDED_LAYOUTS:
            continue
        for face in card.get('card_faces') or [card]:
            types = face['type_line'].split(' — ', 1)[0].split()
            (lands if 'Land' in types else nonlands).add(face['name'])
    return sorted(lands - nonlands)


def main():
    source = ROOT / SOURCE
    manifest_path = source.with_suffix(source.suffix + '.manifest.json')
    manifest = json.loads(manifest_path.read_text())
    cards = list(read_pinned(source, manifest))
    result = build(cards)
    if result['card_records'] != manifest['card_records']:
        raise ValueError('Oracle record count mismatch')
    result['source'] = {'path': SOURCE, 'sha256': manifest['sha256'],
                        'manifest_sha256': hashlib.sha256(manifest_path.read_bytes()).hexdigest()}
    atomic_json(ROOT / 'data/oracle/nameable-card-names.json', result)
    atomic_json(ROOT / LAND_NAMES, {'schema': 1, 'source': result['source'],
                                   'land_only_names': land_only_names(cards)})
    print(json.dumps({'records': result['card_records'], 'names': len(result['names']),
                      'playable_support_granted': False}))


if __name__ == '__main__':
    main()
