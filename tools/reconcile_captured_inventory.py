#!/usr/bin/env python3
"""Reconcile captured Legacy candidates offline; never freeze the S02 pool.

Writes only a new --output directory, or compares --verify to saved bytes.
Missing or contradictory evidence is retained as an unresolved disposition.
"""
import argparse
from collections import Counter, defaultdict
from datetime import date, datetime
import gzip
import hashlib
import json
import re
from urllib.parse import unquote
from pathlib import Path

from bs4 import BeautifulSoup
from build_corpus import assemble, canonical_hash, normalize_deck
from build_goldfish_evidence import parse_ranking
from collect_deckscout import deck_rows
from collect_mtgtop8 import parse_deck
from reconcile_events import load_verified

ROOT = Path(__file__).resolve().parents[1]
SCOPE = 'docs/GRILL_2026_11_14_rust_mtg/legacy-scope/'


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def encode(value):
    return (json.dumps(value, sort_keys=True, ensure_ascii=False, indent=2) + '\n').encode()


class Evidence:
    def __init__(self, root):
        self.root, self.hashes, self.cache = root, {}, {}

    def read(self, path):
        raw = (self.root / path).read_bytes()
        self.hashes[str(path)] = digest(raw)
        return raw

    def json(self, path):
        return json.loads(self.read(path))

    def archive(self, dataset, url, expected):
        key = (dataset, url, expected)
        if key not in self.cache:
            stem = f'data/corpus/{dataset}/sources/{digest(url.encode())}'
            meta = self.json(stem + '.json')
            body = gzip.decompress(self.read(stem + '.html.gz'))
            if meta['url'] != url or meta['status'] != 200 or meta['sha256'] != expected or digest(body) != expected:
                raise ValueError('archive checksum/identity mismatch')
            datetime.fromisoformat(meta['captured_at'])
            self.cache[key] = (meta, BeautifulSoup(body, 'html.parser', from_encoding='iso-8859-1' if dataset == 'mtgtop8' else None))
        return self.cache[key]


def decision(deck, assignment, selected, capture, ranking_date, platform, event_verified, archive_errors):
    """Strict historical qualification, independent from provisional taxonomy."""
    reasons = list(archive_errors)
    reasons.append('Source rolling ranking boundary not independently verified')
    membership = (deck.get('membership_consistent') is True
                  and deck.get('archetype_path') in selected
                  and deck['archetype_path'] in deck.get('roster_memberships', []))
    if not membership:
        reasons.append('Exact selected source-ID membership unverified for this observation')
    if assignment.get('basis') == 'provisional_content_signature':
        reasons.append('Content taxonomy is provisional: ' + assignment['reason'])
    if deck.get('membership_consistent') is False:
        reasons.append('Widget and roster archetype identities disagree')
    if platform not in ('Paper', 'MTGO'):
        reasons.append('Paper/MTGO platform unverified')
    if not event_verified:
        reasons.append('Cross-source event identity unverified; source-local identity retained')
    if sum(deck['cards']['main'].values()) < 60 or sum(deck['cards']['sideboard'].values()) > 15:
        reasons.append('Published deck size anomaly; preserved without repair')
    if not capture:
        reasons.append('Capture timestamp unavailable')
    elif date.fromisoformat(capture[:10]) > date.fromisoformat(ranking_date):
        reasons.append('Captured after ranking date; historical availability unverified')
    else:
        # Same-day timestamps cannot order an undated-in-day ranking capture.
        reasons.append('Exact ranking capture time/publication availability unverified')
    return {'status': 'unresolved' if reasons else 'qualifying', 'reasons': sorted(set(reasons)),
            'exact_selected_membership': membership,
            'taxonomy_status': assignment.get('status', 'needs_review'),
            'taxonomy_basis': assignment.get('basis', 'missing')}


def reconcile(inventories, catalog, events, taxonomy, ranking, evidence):
    selected = {a['path'] for a in ranking['archetypes']}
    union = assemble(inventories, catalog, event_aliases=events['event_aliases'], event_platforms=events['event_platforms'])
    candidates = []
    for dataset, inventory in sorted(inventories.items()):
        decks = inventory['decks']
        decks = list(decks.values()) if isinstance(decks, dict) else decks
        for deck in sorted(decks, key=lambda d: (d['source'], canonical_hash(d))):
            source = deck['source']
            event_source = deck.get('event_source', source.split('#', 1)[0])
            event_id = events['event_aliases'].get(event_source, dataset + ':' + event_source)
            platform = events['event_platforms'].get(event_source, deck['platform'])
            errors, capture = [], deck.get('captured_at')
            try:
                if dataset != 'goldfish':
                    meta, soup = evidence.archive(dataset, source.split('#')[0], deck['source_sha256'])
                    capture = meta['captured_at']
                    if dataset == 'mtgtop8':
                        parsed = parse_deck(soup, deck['deck_id'])
                    else:
                        node = soup.find(id=source.split('#', 1)[1])
                        parsed = deck_rows(node.select_one('[data-deck]')['data-deck'])
                        if node.select_one('a[href^="/player/"]').get_text(strip=True) != deck['player']:
                            raise ValueError('Archived player differs')
                    if parsed != deck['cards']:
                        raise ValueError('Archived main/sideboard differs')
            except (OSError, ValueError, KeyError, TypeError, AttributeError) as exc:
                errors.append('Capture verification failed: ' + str(exc))
            variant_id = submission_id = None
            try:
                variant_id = canonical_hash(normalize_deck(deck['cards'], catalog['names']))
                submission_id = canonical_hash([event_id, deck['player'].casefold(), variant_id])
            except ValueError as exc:
                errors.append(str(exc))
            assignment = taxonomy['assignments'].get(variant_id, {})
            disposition = decision(deck, assignment, selected, capture, ranking['captured_date'], platform,
                                   event_source in events['event_aliases'], errors)
            if not inventory['start'] <= deck['event_date'] <= inventory['end']:
                disposition = {**disposition, 'status': 'excluded', 'reasons': ['Event date outside captured window'] + disposition['reasons']}
            candidates.append({'dataset': dataset, 'source': source, 'provenance': deck,
                               'captured_at': capture, 'event_id': event_id, 'platform': platform,
                               'variant_id': variant_id, 'submission_id': submission_id,
                               'disposition': disposition})
    # Stable source-order independent output, including duplicate observations.
    for submission in union['submissions'].values():
        submission['observations'].sort(key=canonical_hash)
    for variant in union['variants'].values():
        variant['submissions'].sort()
    counts = Counter(c['disposition']['status'] for c in candidates)
    return {'schema': 1, 'complete_all_variants': False, 'final_pool_frozen': False,
            'qualification_scope': 'Historical ranking membership, capture availability, platform and event identity only; no card/deck certification',
            'candidates': candidates, 'union': union,
            'summary': {'captured_observations': len(candidates), 'submissions': len(union['submissions']),
                        'variants': len(union['variants']), 'dispositions': dict(sorted(counts.items())),
                        'exact_selected_membership': sum(c['disposition']['exact_selected_membership'] for c in candidates),
                        'verified_cross_source_events': events['summary']['verified_cross_source_events'],
                        'archive_failures': sum(any(r.startswith('Capture verification failed') for r in c['disposition']['reasons']) for c in candidates),
                        'reason_counts': dict(sorted(Counter(r for c in candidates for r in c['disposition']['reasons']).items()))}}


def review_featured(ev, catalog, primary):
    """Retain early captures independently; exact publisher ID links are not new event aliases."""
    featured = ev.json(SCOPE + 'featured-inventory.json')
    coverage = ev.json(SCOPE + 'coverage-status.json')
    reviews, variants = [], {}
    for deck in featured['decks']:
        cards = {'main': Counter(), 'sideboard': Counter()}
        reasons = ['Exact ranking capture time and rolling boundary unverified',
                   'Featured capture is not a complete event roster']
        for row in deck.get('cards', []):
            cards[row['zone']][row['name']] += row['quantity']
        raw = gzip.decompress(ev.read(SCOPE + 'sources/' + deck['path'].split('/')[-1] + '.html.gz'))
        if digest(raw) != deck['source_sha256']:
            raise ValueError('Featured archive checksum mismatch')
        match = re.search(r"initializeDeckComponents\('[^']+', '([0-9]+)', \"([^\"]+)\"", raw.decode())
        if not match or match[1] != deck['deck_id']:
            raise ValueError('Featured deck identity mismatch')
        text = unquote(match[2])
        if text != ev.read(SCOPE + 'featured-decks/' + deck['path'].split('/')[-1] + '.txt').decode():
            raise ValueError('Featured export differs from archive')
        parsed = {'main': Counter(), 'sideboard': Counter()}
        zone = 'main'
        for line in text.splitlines():
            if line.lower() == 'sideboard':
                zone = 'sideboard'
            elif line.strip():
                quantity, name = line.split(' ', 1)
                parsed[zone][name] += int(quantity)
        if parsed != cards:
            raise ValueError('Featured inventory differs from archive')
        normalized = normalize_deck(cards, catalog['names'])
        vid = canonical_hash(normalized)
        variants[vid] = normalized
        later = primary['decks'].get(deck['deck_id'])
        same = later is not None and normalize_deck(later['cards'], catalog['names']) == normalized
        if not same:
            reasons.append('Later widget absent or different; preserve early variant separately')
        reviews.append({'provenance': deck, 'captured_at': featured['captured_at'],
                        'variant_id': vid, 'same_publisher_deck_id': later['source'] if later else None,
                        'later_variant_matches': same, 'status': 'unresolved', 'reasons': reasons})
    return {'observations': reviews, 'variants': variants, 'coverage': coverage,
            'capture_timestamp_scope': 'Inventory completion timestamp; not an exact ranking or individual page fetch time'}


def build(root=ROOT):
    ev = Evidence(root)
    inventories = {name: ev.json(f'data/corpus/{name}/inventory.json') for name in ('deckscout', 'goldfish', 'mtgtop8')}
    catalog = ev.json('data/oracle/bulk-catalog.json')
    taxonomy = ev.json('data/corpus/taxonomy.json')
    ranking = ev.json(SCOPE + 'archetypes.json')
    registry = ev.json('data/corpus/goldfish/source-ranking.json')
    html = ev.read(SCOPE + 'ranking-source.html')
    if digest(html) != registry['source_sha256'] or parse_ranking(BeautifulSoup(html, 'html.parser')) != registry['ranking']:
        raise ValueError('Ranking archive/registry mismatch')
    if [{k: a[k] for k in ranking['archetypes'][0]} for a in registry['ranking'][:20]] != ranking['archetypes']:
        raise ValueError('Selected paths disagree with captured ranking DOM order')
    windows = {(i['start'], i['end']) for i in inventories.values()}
    if windows != {(ranking['intended_start'], ranking['intended_end'])}:
        raise ValueError('Ranking/inventory window mismatch')
    # Revalidate original-link evidence and primary widget/roster fidelity offline.
    events = load_verified(root)
    ev.read('data/corpus/event-reconciliation.json')
    ev.hashes.update(events['archive_hashes'])
    for p, expected in events['implementation_hashes'].items():
        if digest(ev.read(p)) != expected:
            raise ValueError('Stale event implementation: ' + p)
    for p, expected in taxonomy['input_hashes'].items():
        if digest(ev.read(p)) != expected:
            raise ValueError('Stale taxonomy dependency: ' + p)
    if digest(ev.read('tools/reconcile_taxonomy.py')) != taxonomy['classifier_sha256']:
        raise ValueError('Stale taxonomy implementation')
    result = reconcile(inventories, catalog, events, taxonomy, ranking, ev)
    roster = ev.json('data/corpus/goldfish/roster.json')
    roster_review = []
    for path, archetype in sorted(roster['archetypes'].items()):
        captures = []
        for page in archetype['pages']:
            meta, _ = ev.archive('goldfish', page['url'], page['sha256'])
            captures.append(meta['captured_at'])
        roster_review.append({'path': path, 'rank': archetype['rank'], 'ranking_displayed_count': archetype['ranking_displayed_count'],
                              'recovered_roster_rows': len(archetype['decks']), 'captures': sorted(captures),
                              'start_boundary_reached': archetype['enumeration_reached_start_boundary'],
                              'reason': 'Later roster counts do not rerank captured DOM order or prove availability at ranking capture'})
    # Bind widget bytes as well as the revalidated primary inventory to this report.
    for deck in inventories['goldfish']['decks'].values():
        stem = 'data/corpus/goldfish/widgets/' + digest(deck['widget_source'].encode())
        ev.read(stem + '.json')
        ev.read(stem + '.html.gz')
    result['featured_review'] = review_featured(ev, catalog, inventories['goldfish'])
    result['summary']['early_featured_observations'] = len(result['featured_review']['observations'])
    result['summary']['featured_variants_absent_from_later_union'] = len(set(result['featured_review']['variants']) - set(result['union']['variants']))
    result['ranking_review'] = {'capture_date': ranking['captured_date'], 'exact_capture_time': None,
                              'window': sorted(windows)[0], 'selection_policy': registry['selection_policy'],
                              'duplicate_display_names': registry['duplicate_names'], 'rosters': roster_review}
    result['event_review'] = events
    result['input_hashes'] = dict(sorted(ev.hashes.items()))
    result['implementation_sha256'] = digest(Path(__file__).read_bytes())
    return result


def report(result):
    s = result['summary']
    return ('# S01 captured-list inventory reconciliation\n\n'
            'This is an offline reconciliation of captured evidence, not a final S02 pool or legality/engine qualification.\n\n'
            + '\n'.join(f'- {k}: {v}' for k, v in s.items() if k != 'reason_counts') + '\n\n'
            'Ranking uses the November 14, 2026 captured DOM order, exact archetype paths and inclusive October 16–November 14 event window. '
            'The exact rolling source boundary and ranking capture time are unverified; the intended calendar window is not proof of the source rolling window. November 15 roster/widget acquisitions cannot establish availability at the ranking capture. Duplicate Azorius Tempo names remain distinct source IDs. '
            'Displayed ranking counts and later roster counts describe different captures; neither silently replaces the other.\n\n'
            'Exact primary roster/widget agreement establishes captured taxonomy membership for that observation only. '
            'Content signatures, including provisional exclusions, do not establish historical source membership. '
            'All provisional decisions and original labels are retained. No candidate is silently discarded.\n\n'
            'Only archived original-event links with consistent dates/platforms alias events. '
            'Casefold-equal player plus identical normalized main AND sideboard deduplicates submissions within such an event. '
            'Equal decks or matching date/title/player alone never merge events. Source-local unlinked identities remain unresolved. '
            'Every raw observation, normalized variant, provenance, differing list and conflicting submission remains in inventory.json.\n\n'
            'No qualifying historical lists can be asserted from these captures: availability and other unresolved gates are explicit per observation. '
            'This completes disposition accounting, not resolution of missing evidence. Historical legality, final inclusion, semantic closure and card qualification belong to later owners.\n\n'
            'Early featured observations are retained separately with their original completion timestamp and archived payload/export checks. Exact publisher deck IDs link to later widgets only when contents agree; differences remain separate variants.\n\n'
            '## Disposition reasons\n\n' + '\n'.join(f'- {n}: {r}' for r, n in s['reason_counts'].items()) + '\n\n'
            '## Reproduce\n\n```sh\npython3 tools/reconcile_captured_inventory.py --output /absolute/new-directory\n'
            'python3 tools/reconcile_captured_inventory.py --verify data/corpus/s01-reconciliation\n'
            "python3 -m unittest discover -s tools -p 'test_captured_inventory.py'\n```\n\n"
            'Outputs contain no run timestamp or machine-specific root. Verification compares exact bytes. '
            'Input hashes cover ranking, inventories, taxonomy dependencies, widget/roster and event archive evidence. '
            'A missing or changed required ranking/event/taxonomy input fails verification; per-list secondary archive failures remain reasoned unresolved cases.\n')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument('--output', type=Path)
    group.add_argument('--verify', type=Path)
    args = parser.parse_args()
    result = build()
    outputs = {'inventory.json': encode(result), 'REPORT.md': report(result).encode()}
    if args.verify:
        for name, raw in outputs.items():
            if (args.verify / name).read_bytes() != raw:
                raise ValueError('Saved reconciliation differs: ' + name)
    else:
        args.output.mkdir(parents=True, exist_ok=False)
        for name, raw in outputs.items():
            (args.output / name).write_bytes(raw)
    print(json.dumps(result['summary'], sort_keys=True))


if __name__ == '__main__':
    main()
