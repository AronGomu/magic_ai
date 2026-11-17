#!/usr/bin/env python3
"""Reconcile archived event identities through explicit original-source links.

Dates, player names, deck equality and event titles never create event aliases.
Conflicting dates/platforms remain separate; source observations are preserved.
"""
import argparse
from collections import Counter, defaultdict
import gzip
import hashlib
import json
from pathlib import Path
import re
from urllib.parse import urlsplit

from bs4 import BeautifulSoup
from audit_goldfish import audit as audit_primary
from build_corpus import canonical_hash
from collect_mtgtop8 import index_events
from normalize_oracle import atomic_json

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = Path('data/corpus/event-reconciliation.json')
DEPENDENCIES = (
    'tools/reconcile_events.py', 'tools/audit_goldfish.py',
    'tools/collect_goldfish_decks.py', 'tools/collect_mtgtop8.py',
    'tools/collect_deckscout.py', 'tools/build_corpus.py',
)
INVENTORIES = ('goldfish', 'mtgtop8', 'deckscout')


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def original_event(url):
    """Only supported official event URL shapes; no fuzzy URL identity rules."""
    parsed = urlsplit(url)
    if parsed.scheme != 'https' or parsed.query or parsed.fragment or parsed.username or parsed.port:
        return None
    path = parsed.path.rstrip('/')
    if parsed.netloc == 'melee.gg' and re.fullmatch(r'/Tournament/View/[0-9]+', path):
        return 'https://melee.gg' + path
    if parsed.netloc == 'www.mtgo.com' and re.fullmatch(r'/decklist/[a-z0-9-]+', path):
        return 'https://www.mtgo.com' + path
    return None


def source_links(soup):
    """The labeled Source field, not unrelated links elsewhere on the page."""
    links = {a['href'] for a in soup.select('a[href]')
             if a.parent.get_text(' ', strip=True).startswith('Source:')}
    identities = {original_event(link) for link in links}
    # An unsupported second source link must not disappear and make a labeled
    # source field look uniquely identified.
    return [] if None in identities else sorted(identities)


def reconcile(rows):
    by_original = defaultdict(list)
    by_source = defaultdict(set)
    for row in rows:
        identity = original_event(row['original_source'])
        if identity is None:
            raise ValueError('Unsupported original event URL')
        by_original[identity].append(row)
        by_source[row['event_source']].add(identity)
    groups, aliases, platforms = [], {}, {}
    for original, members in sorted(by_original.items()):
        datasets = sorted({r['dataset'] for r in members})
        dates = sorted({r['date'] for r in members})
        known_platforms = sorted({r['platform'] for r in members if r['platform'] != 'Unverified'})
        reasons = []
        if len(dates) != 1:
            reasons.append('conflicting event dates')
        if len(known_platforms) > 1:
            reasons.append('conflicting event platforms')
        if any(len(by_source[r['event_source']]) != 1 for r in members):
            reasons.append('source event links to multiple original events')
        if len(datasets) < 2:
            reasons.append('no second source with the same original-event link')
        status = 'needs_review' if reasons else 'verified_link'
        group = {'original_event': original, 'status': status, 'reasons': reasons,
                 'dates': dates, 'platforms': known_platforms,
                 'members': sorted(members, key=lambda r: (r['dataset'], r['event_source']))}
        groups.append(group)
        if status == 'verified_link':
            for row in members:
                aliases[row['event_source']] = 'original:' + original
                if known_platforms:
                    platforms[row['event_source']] = known_platforms[0]
    return {'groups': groups, 'event_aliases': dict(sorted(aliases.items())),
            'event_platforms': dict(sorted(platforms.items()))}


class Archives:
    def __init__(self, root):
        self.root = root
        self.hashes = {}

    def read(self, dataset, url, expected_hash):
        stem = Path('data/corpus') / dataset / 'sources' / digest(url.encode())
        meta_path = Path(str(stem) + '.json')
        body_path = Path(str(stem) + '.html.gz')
        meta_raw, packed = (self.root / meta_path).read_bytes(), (self.root / body_path).read_bytes()
        meta = json.loads(meta_raw)
        body = gzip.decompress(packed)
        if meta['url'] != url or meta['status'] != 200 or digest(body) != expected_hash or meta['sha256'] != expected_hash:
            raise ValueError('Archive evidence mismatch: ' + url)
        self.hashes[str(meta_path)], self.hashes[str(body_path)] = digest(meta_raw), digest(packed)
        return BeautifulSoup(body, 'html.parser', from_encoding='iso-8859-1')


def build(root=ROOT):
    inputs = {}
    inventories = {}
    for name in INVENTORIES:
        path = Path('data/corpus') / name / 'inventory.json'
        raw = (root / path).read_bytes()
        inputs[str(path)], inventories[name] = digest(raw), json.loads(raw)
    primary, top = inventories['goldfish'], inventories['mtgtop8']
    if len({(i['start'], i['end']) for i in inventories.values()}) != 1:
        raise ValueError('Different corpus event windows')
    audit = audit_primary(root / 'data/corpus/goldfish', primary)
    if not audit['acquisition_complete']:
        raise ValueError('Primary archive audit is incomplete')
    rows = []
    primary_events = defaultdict(list)
    for deck in primary['decks'].values():
        primary_events[deck['event_source']].append(deck)
    for event_url, decks in sorted(primary_events.items()):
        # A single publisher's conflicting fields must not be hidden by grouping.
        keys = {(d['original_source'], d['event_date'], d['platform']) for d in decks}
        for original, date, platform in sorted(keys):
            selected = [d for d in decks if (d['original_source'], d['event_date'], d['platform']) == (original, date, platform)]
            rows.append({'dataset': 'goldfish', 'event_source': event_url,
                         'original_source': original, 'date': date, 'platform': platform,
                         'deck_sources': sorted(d['source'] for d in selected),
                         'widget_hashes': {d['deck_id']: d['source_sha256'] for d in sorted(selected, key=lambda d: d['deck_id'])}})
    archives = Archives(root)
    indexes = {}
    for page in top['pages']:
        indexes[page['sha256']] = index_events(archives.read('mtgtop8', page['url'], page['sha256']))
    unlinked = []
    for url, event in sorted(top['events'].items()):
        indexed = indexes.get(event['index_source_sha256'], {}).get(url)
        if indexed is None or any(indexed[k] != event[k] for k in ('date', 'name', 'platform')):
            raise ValueError('Event date/platform differs from archived index: ' + url)
        links = source_links(archives.read('mtgtop8', url, event['source_sha256']))
        if not links:
            unlinked.append({'dataset': 'mtgtop8', 'event_source': url, 'reason': 'no supported labeled original-event link'})
        for original in links:
            rows.append({'dataset': 'mtgtop8', 'event_source': url, 'original_source': original,
                         'date': event['date'], 'platform': event['platform'],
                         'event_page_sha256': event['source_sha256'],
                         'index_page_sha256': event['index_source_sha256']})
    # Deck Scout's archived event pages expose no original-event link. A matching
    # date or player list is insufficient, so none is aliased by this workflow.
    unlinked.extend({'dataset': 'deckscout', 'event_source': e['source']['url'],
                     'reason': 'no reviewed original-event link'}
                    for e in inventories['deckscout']['events'].values())
    result = reconcile(rows)
    verified = [g for g in result['groups'] if g['status'] == 'verified_link']
    result.update({
        'schema': 1, 'complete_all_variants': False,
        'policy': 'Merge only exact original-event links across publishers with consistent dates/platforms. '
                  'Submission merging additionally requires casefold-equal player and identical Oracle-normalized main/sideboard.',
        'input_hashes': inputs,
        'implementation_hashes': {p: digest((root / p).read_bytes()) for p in DEPENDENCIES},
        'archive_hashes': dict(sorted(archives.hashes.items())),
        'primary_archive_audit': {'checked': audit['checked'], 'result_sha256': canonical_hash(audit)},
        'unlinked_events': sorted(unlinked, key=lambda r: (r['dataset'], r['event_source'])),
        'summary': {'groups': len(result['groups']), 'statuses': dict(Counter(g['status'] for g in result['groups'])),
                    'verified_cross_source_events': len(verified),
                    'primary_lists_with_verified_cross_source_event': sum(len(r['deck_sources']) for g in verified
                                                                         for r in g['members'] if r['dataset'] == 'goldfish')},
        'remaining_gates': ['unlinked/conflicting events and submission differences', 'original-capture availability',
                            'historical legality', 'published anomalies', 'semantic dependencies', 'mechanic and test review'],
    })
    return result


def load_verified(root=ROOT):
    saved = json.loads((root / OUTPUT).read_bytes())
    if saved != build(root):
        raise ValueError('Stale or modified event reconciliation; regenerate from archived evidence')
    return saved


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--verify', action='store_true')
    args = parser.parse_args()
    if args.verify:
        result = load_verified()
    else:
        result = build()
        atomic_json(ROOT / OUTPUT, result)
    print(json.dumps(result['summary']))
