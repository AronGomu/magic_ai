"""Evidence-backed scope, dated legality and semantic review for S02.

These reviews describe evidence and unresolved cases, not engine qualification.
"""
from collections import Counter
import re

from bs4 import BeautifulSoup
from build_oracle_catalog import name_key
from recover_selected_pool import printing_identity

START, END = '2026-10-16', '2026-11-14'


def scope_review(inventory):
    rows = []
    for c in inventory['candidates']:
        reasons = []
        date = c['provenance']['event_date']
        if not START <= date <= END:
            reasons.append('event_outside_declared_window')
        if not c['disposition']['exact_selected_membership']:
            reasons.append('exact_top20_source_membership_unresolved')
        if c['platform'] not in ('Paper', 'MTGO'):
            reasons.append('platform_unresolved')
        cards = inventory['union']['variants'][c['variant_id']]['cards']
        if sum(cards['main'].values()) < 60 or sum(cards['sideboard'].values()) > 15:
            reasons.append('published_size_anomaly')
        rows.append({'source': c['source'], 'variant_id': c['variant_id'],
                     'event_date': date, 'platform': c['platform'],
                     'status': 'eligible_observed' if not reasons else 'unresolved', 'reasons': reasons,
                     'original_s01_disposition': c['disposition'],
                     'original_capture': c['captured_at'],
                     'event_alias_needed_for_inclusion': False})
    eligible = sorted({r['variant_id'] for r in rows if r['status'] == 'eligible_observed'})
    return {'policy': 'Declared captured dataset: source-ranked top20 exact IDs, event dates October 16–November 14 inclusive, paper/MTGO, every observed main/sideboard variant',
            'authority': 'docs/GRILL_2026_11_14_rust_mtg/ANSWERS.md — accepted answers and Shared understanding',
            'capture_time_limit': 'Exact historical ranking instant/rolling cutoff unverified. Not an additional per-list publication-time gate; acquisition extends through captured November 15 rosters.',
            'source_ranking': 'Captured DOM order retained; no reranking by later roster counts',
            'event_alias_policy': 'Event aliases affect deduplication/provenance, not inclusion of an exact observed variant',
            'eligible_variants': eligible, 'observations': rows,
            'counts': dict(Counter(r['status'] for r in rows)), 'all_variants_complete': False}


def announcement_section(data):
    soup = BeautifulSoup(data, 'html.parser')
    text = (soup.find('main') or soup).get_text(' ', strip=True)
    return text.split(' Legacy ', 1)[1].split(' Vintage ', 1)[0].strip()


def ban_ledger(announcements, mtr, current_banned):
    expected = [
        ('2026-03-23', 'No changes', []),
        ('2026-05-18', 'Undercity Informer is banned.', ['Undercity Informer']),
        ('2026-06-29', 'Candelabra of Tawnos is banned.', ['Candelabra of Tawnos']),
        ('2026-08-10', 'The Fantasticar is banned.', ['The Fantasticar']),
        ('2026-10-12', 'No changes', []),
    ]
    additions = set()
    rows = []
    for date, summary, banned in expected:
        data = announcements[date]
        from datetime import date as calendar_date
        effective = calendar_date.fromisoformat(date)
        text = BeautifulSoup(data, 'html.parser').get_text(' ', strip=True)
        official_date = f'{effective:%B} {effective.day}, {effective.year}'
        explicit_effective = 'Changes effective as of ' + official_date in text
        title = BeautifulSoup(data, 'html.parser').find('h1')
        if not explicit_effective and (title is None or official_date not in title.get_text(' ', strip=True)):
            raise ValueError('Official announcement/effective date not found: ' + date)
        if announcement_section(data) != summary:
            raise ValueError('Official Legacy summary changed: ' + date)
        additions.update(banned)
        rows.append({'announcement_date': date, 'effective_date': date if explicit_effective else None,
                     'date_basis': 'explicit effective date' if explicit_effective else 'dated announcement; exact initial enforcement time not stated, no scoped candidate matches this ban',
                     'legacy_change': summary, 'banned': banned})
    # Verify the explicit named list against the pinned February MTR plus dated
    # changes. Category bans remain enforced by the pinned Oracle legality flag.
    normalize = lambda s: re.sub(r'\s+', ' ', s.replace('’', "'")).casefold()
    section = normalize(mtr.split('6.6     Legacy Format Deck Construction')[1].split('6.7')[0])
    if (len(current_banned) < 5 or 'Conspiracy' not in current_banned[0]
            or 'ante' not in current_banned[1] or 'offensive' not in current_banned[2]
            or 'sticker' not in current_banned[3]):
        raise ValueError('Official category-ban structure changed')
    names = current_banned[4:]  # four explicit category entries precede named bans
    base = [n for n in names if normalize(n) in section]
    if set(names) - set(base) != additions:
        raise ValueError('Dated changes do not reconcile current and baseline named bans')
    return {'window': [START, END], 'baseline': 'data/rules/MTG_MTR_2026_Feb27_EN.txt §6.6',
            'changes': rows, 'named_bans': sorted(set(base) | additions),
            'named_ban_reconciliation': 'exact February baseline plus March–October announced changes',
            'confidence': 'reviewed published announcement chain and November 14 pinned legality snapshot; not a proof against unarchived emergency/platform changes',
            'format_status': 'reviewed_for_declared_window'}


def release_evidence(printings):
    result = {}
    for card, source in printings:
        i = printing_identity(card)
        if i is None:
            continue
        for game in ('paper', 'mtgo'):
            if game not in card.get('games', []) or not card.get('released_at'):
                continue
            row = {'released_at': card['released_at'], 'printing_id': card['id'], 'source': source,
                   'set': card.get('set'), 'mtgo_id': card.get('mtgo_id'),
                   'basis': 'earliest captured printing for this Oracle identity and platform; upper bound, not assumed first-ever release'}
            prior = result.setdefault(i, {}).get(game)
            if prior is None or (row['released_at'], row['printing_id']) < (prior['released_at'], prior['printing_id']):
                result[i][game] = row
    return result


def event_legality(identity, card, date, platform, releases, ledger):
    if not START <= date <= END:
        return 'outside_reviewed_interval'
    if name_key(card['name']) in {name_key(n) for n in ledger['named_bans']}:
        return 'banned_at_event'
    # Includes category bans, not just names. Snapshot flags are never used alone.
    if card.get('legalities', {}).get('legacy') != 'legal':
        return 'snapshot_requires_review'
    game = {'Paper': 'paper', 'MTGO': 'mtgo'}.get(platform)
    if game is None:
        return 'platform_unresolved'
    release = releases.get(identity, {}).get(game)
    if release is None:
        return 'platform_release_unresolved'
    if release['released_at'] > date:
        return 'event_precedes_captured_platform_release'
    return 'legal_in_reviewed_window'


# Dependency review is deliberately distinct from engine mechanic qualification.
# Negative lexical scans are not certified semantic closure.
SEMANTIC_CATEGORIES = [
    ('token_generation', r'\b(?:create[sd]?|creating)\b[^\n]*\btoken', ['111', '701.7']),
    ('copy_or_variable_object', r'\bcopy\b|\bcopies\b|\bmyriad\b|\bpopulate\b', ['707']),
    ('emblem', r'\bemblem\b|the ring tempts you', ['114', '701.54']),
    ('dungeon_or_initiative', r'\bventure\b|\binitiative\b', ['309', '701.49', '727']),
    ('face_down_object', r'\bmanifest\b|\bcloak\b|\bmorph\b|\bdisguise\b', ['708']),
    ('outside_game', r'outside the game|\blearn\b|\bcompanion\b', ['400.11']),
    ('named_reference', r'\bnamed\b|\bmeld\b', ['201', '713']),
    ('designation_or_tracker', r'\bmonarch\b|city.s blessing|\bdaybound\b|\bnightbound\b|becomes day|becomes night', ['726', '732']),
    ('keyword_generated_tokens', r'\bamass\b|\bincubate\b|\binvestigate\b|\bfabricate\b|\bembalm\b|\beternalize\b|\bliving weapon\b|\bfor mirrodin\b|\boffspring\b', ['111', '701', '702']),
]


def semantic_review(roots, objects, graph, rules, hash_text):
    rows = {}
    predefined = re.findall(r'^111\.10[a-z]+ .+$', rules, re.MULTILINE)
    for i in sorted(roots):
        card = objects[i]
        text = '\n'.join(f.get('oracle_text', '') for f in card.get('card_faces') or [card])
        hits = [{'category': category, 'rules': refs,
                 'evidence': [line for line in text.splitlines() if re.search(pattern, line, re.I)]}
                for category, pattern, refs in SEMANTIC_CATEGORIES if re.search(pattern, text, re.I)]
        rows[i] = {'name': card['name'], 'oracle_text_hash': hash_text(text.encode()),
                   'categories': hits, 'faces_inline': len(card.get('card_faces', [])),
                   'exact_reference_edges': [r for r in graph['edges'] if r['source'] == i],
                   'status': 'external_semantic_review_required' if hits else 'no_external_object_detected_manual_review_pending'}
    policies = {
        'token_generation': {'disposition': 'Oracle-inline token characteristics or pinned predefined-token rule; symbolic quantities remain expressions', 'rules': ['111', '701.7']},
        'copy_or_variable_object': {'disposition': 'Derived from an existing admitted card, spell, ability or in-game object under CR707; no global naming-catalog expansion', 'rules': ['707']},
        'emblem': {'disposition': 'Oracle-inline emblem text; Ring additionally rules-defined under 701.54c; never a deck card', 'rules': ['114', '701.54c']},
        'dungeon_or_initiative': {'disposition': 'All three ordinary dungeons plus Undercity faces captured; dungeon-room generated tokens followed without producer backlinks', 'rules': ['309', '701.49', '727']},
        'face_down_object': {'disposition': 'Existing admitted card with face-down characteristics; no new deck identity. Cloak and Dagger, Entwined is a lexical false positive, not the cloak action', 'rules': ['708']},
        'outside_game': {'disposition': 'Tournament choices are the registered sideboard, already included in every variant; no open collection/name-catalog expansion', 'rules': ['400.11'], 'tournament_source': 'data/rules/MTG_MTR_2026_Feb27_EN.txt §3.16'},
        'named_reference': {'disposition': 'Self-name/name predicates and searches are metadata; a created token named after a card uses its token definition, never that playable card definition', 'rules': ['201', '111']},
        'designation_or_tracker': {'disposition': 'Rules-defined state/counters, not helper-card playable definitions', 'rules': ['726', '732']},
        'keyword_generated_tokens': {'disposition': 'Pinned keyword rule plus source Oracle parameters; generated objects must be audited even if absent from all_parts', 'rules': ['111', '701', '702']},
    }
    return {'reviewed_category_policies': policies, 'rows': rows, 'predefined_token_rules': [{'definition': t, 'sha256': hash_text(t.encode())} for t in predefined],
            'rules_source': 'data/rules/MagicCompRules-20261106.txt',
            'category_counts': dict(Counter(h['category'] for r in rows.values() for h in r['categories'])),
            'review_boundary': 'Exact discovered references resolved; text-generated generic/variable objects and outside-game choices require explicit per-card review, not name-metadata promotion',
            'complete': False}


def verify_printing_pages(receipts, read_bytes, requested, expected_first):
    """Revalidate capture completeness/identity offline, not merely the body hashes."""
    from urllib.parse import urlencode
    pages = {r['url']: read_bytes(r['path']) for r in receipts}
    first = {}
    visited = set()
    for uuid in requested:
        url = 'https://api.scryfall.com/cards/search?' + urlencode({
            'q': 'oracleid:' + uuid, 'order': 'released', 'dir': 'asc', 'unique': 'prints', 'include_extras': 'true'})
        cards = []
        chain = set()
        while url:
            if url not in pages or url in chain:
                raise ValueError('Missing/cyclic printing page for ' + uuid)
            chain.add(url)
            visited.add(url)
            import json
            data = json.loads(pages[url])
            if data.get('object') != 'list':
                raise ValueError('Not a printing list')
            for c in data['data']:
                identity = printing_identity(c)
                if identity is None and c.get('layout') == 'art_series':
                    continue
                if identity != uuid:
                    raise ValueError('Different identity in printing page')
                cards.append(c)
            if data.get('has_more') and not data.get('next_page'):
                raise ValueError('Printing pagination lacks next_page')
            url = data.get('next_page') if data.get('has_more') else None
        if not cards:
            raise ValueError('Empty Oracle printing result')
        first[uuid] = {game: min((c['released_at'] for c in cards if game in c.get('games', [])), default=None)
                       for game in ('paper', 'mtgo')}
    if first != expected_first or visited != set(pages):
        raise ValueError('Incomplete printing summary or unaccounted page')
    return {'identities': len(first), 'pages': len(visited), 'complete_returned_pagination': True}


def apply_mtgo_release(releases, printings, official_html, source):
    """Use the platform's own dated launch notice over a tabletop printing date."""
    soup = BeautifulSoup(official_html, 'html.parser')
    text = (soup.find('main') or soup).get_text(' ', strip=True)
    required = ['set code TRK', 'November 10 at 10 a.m.', 'set code TRC',
                'The decks will sell for $39.99 USD each in the Store starting next Tuesday.']
    if not all(phrase in text for phrase in required):
        raise ValueError('MTGO release notice no longer supports reviewed dates/products')
    changes = []
    for card, printing_source in printings:
        identity = printing_identity(card)
        if identity is None or card.get('set') not in ('trk', 'trc') or 'mtgo' not in card.get('games', []):
            continue
        prior = releases.get(identity, {}).get('mtgo')
        if prior is not None and prior['released_at'] <= '2026-11-10':
            continue
        releases.setdefault(identity, {})['mtgo'] = {
            'released_at': '2026-11-10', 'release_time_utc': '18:00', 'printing_id': card['id'],
            'set': card['set'], 'mtgo_id': card.get('mtgo_id'), 'source': source,
            'printing_source': printing_source, 'tabletop_printing_date': card['released_at'],
            'basis': 'Official Magic Online main-set and Commander product launch notice; distinct from tabletop printing release'}
        changes.append(identity)
    return sorted(set(changes))
