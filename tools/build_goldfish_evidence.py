#!/usr/bin/env python3
"""Recover source archetype identities and correlate roster evidence conservatively.
A date/player match is a review candidate, not proof of event or deck identity.
"""
from collections import defaultdict, Counter
import gzip
import hashlib
import json
import re
import unicodedata
from pathlib import Path

from bs4 import BeautifulSoup
from normalize_oracle import atomic_json

ROOT = Path(__file__).resolve().parents[1]
SCOPE = ROOT / 'docs/GRILL_2026_11_14_rust_mtg/legacy-scope'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def player_key(name):
    return ' '.join(unicodedata.normalize('NFKC', name).casefold().split())


def event_key(name):
    # Keep sequence markers such as (1): two events on one date must not be
    # merged simply because they share the same tournament type.
    return ' '.join(re.sub(r'\b\d{4}-\d{2}-\d{2}\b', '', name).casefold().split())


def parse_ranking(soup):
    result = []
    paths = set()
    for tile in soup.select('.archetype-tile'):
        title = tile.select_one('.archetype-tile-title .deck-price-online a')
        if title is None:
            raise ValueError('Missing source archetype title')
        path = title['href'].split('#', 1)[0]
        if not path.startswith('/archetype/') or path in paths:
            raise ValueError('Duplicate or invalid archetype path')
        paths.add(path)
        count = re.search(r'META%\s+[\d.]+%\s+\(([\d,]+)\)', tile.get_text(' ', strip=True))
        if count is None:
            raise ValueError('Missing source display count')
        result.append({'rank': len(result) + 1, 'archetype': title.get_text(' ', strip=True),
                       'path': path, 'displayed_deck_count': int(count[1].replace(',', '')),
                       'displayed_cards': [node.get_text(' ', strip=True) for node in tile.select('.archetype-tile-description li')]})
    if not result:
        raise ValueError('No source archetypes')
    return result


def correlate(roster, union):
    by_player = defaultdict(list)
    for sid, submission in union['submissions'].items():
        by_player[(submission['event_date'], player_key(submission['player']))].append(sid)
    rows = []
    for path, archetype in roster['archetypes'].items():
        for deck in archetype['decks'].values():
            candidates = by_player[(deck['event_date'], player_key(deck['player']))]
            same_event = [sid for sid in candidates if event_key(union['submissions'][sid]['event']) == event_key(deck['event'])]
            row = {'archetype_path': path, 'archetype': archetype['name'], 'deck': deck,
                   'date_player_candidates': candidates, 'same_event_name_candidates': same_event,
                   'status': 'unmatched', 'event_identity_verified': False, 'deck_content_verified': False}
            if same_event:
                variants = sorted({union['submissions'][sid]['variant_id'] for sid in same_event})
                row['variant_candidates'] = variants
                row['status'] = 'unique_variant_candidate' if len(variants) == 1 else 'ambiguous_variants'
            elif candidates:
                row['status'] = 'event_name_review'
                row['variant_candidates'] = sorted({union['submissions'][sid]['variant_id'] for sid in candidates})
            rows.append(row)
    return rows


def main():
    ranking_path = SCOPE / 'ranking-source.html'
    ranking = parse_ranking(BeautifulSoup(ranking_path.read_bytes(), 'html.parser'))
    selected = json.loads((SCOPE / 'archetypes.json').read_text())
    for captured, parsed in zip(selected['archetypes'], ranking[:20], strict=True):
        if any(captured[key] != parsed[key] for key in ('rank', 'archetype', 'path', 'displayed_deck_count')):
            raise ValueError('Captured selected ranking disagrees with original HTML')
    by_name = defaultdict(list)
    for entry in ranking:
        by_name[entry['archetype']].append(entry['path'])
    source = {'schema': 1, 'source_sha256': sha(ranking_path),
              'selection_policy': 'First 20 exact archetype paths in captured DOM order; displayed-count ties retain that order. Acquisition-dataset counts do not rerank this selection.',
              'ranking': ranking, 'duplicate_names': {k: v for k, v in by_name.items() if len(v) > 1}}
    output = ROOT / 'data/corpus/goldfish'
    atomic_json(output / 'source-ranking.json', source)
    roster_path = output / 'roster.json'
    union_path = ROOT / 'data/corpus/normalized-union.json'
    roster, union = json.loads(roster_path.read_text()), json.loads(union_path.read_text())
    if len(roster['archetypes']) != 20 or roster['failures'] or any(
            not (a['enumeration_reached_start_boundary'] or a['index_exhausted']) for a in roster['archetypes'].values()):
        raise ValueError('Primary roster enumeration incomplete')
    rows = correlate(roster, union)
    result = {'schema': 1, 'input_hashes': {str(p.relative_to(ROOT)): sha(p) for p in (roster_path, union_path)},
              'correlator_sha256': sha(Path(__file__)), 'complete_all_variants': False,
              'matching_policy': 'Date plus normalized player produces candidates; exact normalized event names narrow candidates. Neither rule proves identity or missing deck contents.',
              'summary': dict(Counter(row['status'] for row in rows)), 'rows': rows}
    atomic_json(output / 'correlation.json', result)
    print(json.dumps({'source_archetypes': len(ranking), 'duplicate_names': source['duplicate_names'], 'correlations': result['summary']}))


if __name__ == '__main__':
    main()
