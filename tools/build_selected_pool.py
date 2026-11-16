#!/usr/bin/env python3
"""Build a proposed scope envelope, never a production admission catalog.

All captured variants are retained; reviewed observed inclusion is reported separately.
Forward metadata and rule references are dependency evidence, not certification.
"""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import re

from bs4 import BeautifulSoup
from build_oracle_catalog import name_key, read_cards
from recover_selected_pool import printing_identity
from selected_pool_review import scope_review, ban_ledger, release_evidence, event_legality, semantic_review, verify_printing_pages, apply_mtgo_release

ROOT = Path(__file__).resolve().parents[1]
OUT = Path('data/selected-pool')
RULES = 'data/rules/MagicCompRules-20261106.txt'


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def encoded(value):
    return (json.dumps(value, indent=2, sort_keys=True, ensure_ascii=False) + '\n').encode()


def canonical(value):
    return digest(encoded(value))


def legality(card, banned):
    """Snapshot and dated bans can reject; absence of a ban cannot prove legality."""
    if name_key(card['name']) in {name_key(n) for n in banned}:
        return 'banned_in_captured_official_list'
    if card.get('legalities', {}).get('legacy') != 'legal':
        return 'snapshot_not_legal'
    return 'historical_unverified'


def dependency_graph(roots, objects, printing_aliases=None):
    printings = {c['id']: i for i, c in objects.items()}
    printings.update(printing_aliases or {})
    by_name = {}
    for i, c in objects.items():
        by_name.setdefault(name_key(c['name']), set()).add(i)
        for face in c.get('card_faces', []):
            by_name.setdefault(name_key(face['name']), set()).add(i)
    edges, ignored, missing, faces = [], [], [], []
    visited = set()
    queue = sorted(roots)
    while queue:
        i = queue.pop(0)
        if i in visited:
            continue
        visited.add(i)
        c = objects[i]
        for n, face in enumerate(c.get('card_faces', [])):
            faces.append({'source': i, 'face_index': n, 'name': face['name'],
                          'oracle_hash': canonical(face), 'identity': i})
        # Shared token all_parts backlinks describe other producers, not effects.
        generated = c.get('layout') in ('token', 'double_faced_token', 'emblem')
        text = '\n'.join(f.get('oracle_text', '') for f in c.get('card_faces') or [c])
        for part in c.get('all_parts', []):
            target = printings.get(part['id'])
            if target == i:
                continue
            mentions_name = part['name'].casefold() in text.casefold()
            target_card = objects.get(target, {})
            helper = (target_card.get('type_line') in ('Card', 'Dungeon')
                      or target_card.get('layout') in ('token', 'double_faced_token', 'emblem'))
            # A name/type predicate or library search does not create a playable
            # definition. Existing game/sideboard cards are already in the union.
            semantic = (part.get('component') in ('token', 'meld_part', 'meld_result')
                        or (mentions_name and (target is None or helper or re.search(r'\b(?:create[sd]?|creating)\b|\bconjure\b', text, re.I))))
            if generated:
                # Generated objects can themselves generate objects (dungeon
                # rooms, emblems, token triggers). Inspect their effects without
                # following producer backlinks or siblings from those producers.
                semantic = part.get('component') == 'token' and mentions_name
            row = {'source': i, 'printing_id': part['id'], 'name': part['name'],
                   'component': part.get('component'), 'target': target}
            if not semantic:
                row['disposition'] = 'name/type predicate, existing-card search, or unrelated metadata; no new object created'
                ignored.append(row)
                continue
            if target is None:
                # A same-name token is not an exact printing/semantic substitute.
                missing.append(row)
            else:
                edges.append(row)
                queue.append(target)
        # Keyword-generated game objects can be absent from all_parts entirely.
        for trigger, names, rule in [
            ('the initiative', ['Undercity'], '727'),
            ('venture into the dungeon', ['Dungeon of the Mad Mage', 'Lost Mine of Phandelver', 'Tomb of Annihilation'], '701.49'),
            ('the ring tempts you', ['The Ring'], '701.54'),
        ]:
            if trigger not in text.casefold():
                continue
            for name in names:
                matches = sorted(by_name.get(name_key(name), []))
                row = {'source': i, 'name': name, 'rule': rule,
                       'component': 'rule_generated_object', 'target': matches[0] if len(matches) == 1 else None}
                if len(matches) == 1:
                    edges.append(row)
                    queue.append(matches[0])
                else:
                    row['candidates'] = matches
                    missing.append(row)
    return {'objects': sorted(visited), 'edges': sorted(edges, key=canonical),
            'faces': sorted(faces, key=lambda r: (r['source'], r['face_index'])),
            'missing': sorted(missing, key=canonical), 'metadata_links_not_followed': sorted(ignored, key=canonical),
            'semantic_review': 'pending for every root; heuristic discovery cannot certify completeness',
            'closure_verified': False}


def assess_list(cards, pool):
    """Offline diagnostic: resolve exact identities, report all blockers, fail closed.

    No parameter can promote this proposed pool to a qualified release catalog.
    The runtime's existing admission remains independently authoritative.
    """
    reasons = {'pool_not_accepted'}
    resolved = {}
    aliases = pool['name_resolution']
    rows = pool['cards']
    for zone, entries in cards.items():
        if zone not in ('main', 'sideboard'):
            reasons.add('unknown_zone')
        resolved[zone] = {}
        for name, count in entries.items():
            if type(count) is not int or count <= 0:
                reasons.add('invalid_quantity')
                continue
            i = aliases.get(name_key(name))
            if i is None:
                reasons.add('unknown_or_ambiguous_identity')
                continue
            resolved[zone][i] = resolved[zone].get(i, 0) + count
            row = rows.get(i)
            if row is None:
                reasons.add('outside_proposed_pool')
                continue
            if row['legality'] not in ('legal', 'legal_in_reviewed_window'):
                reasons.add(row['legality'])
            if not row['whole_card_support_certified']:
                reasons.add('unsupported_or_unqualified')
    if sum(resolved.get('main', {}).values()) < 60:
        reasons.add('main_under_60')
    if sum(resolved.get('sideboard', {}).values()) > 15:
        reasons.add('sideboard_over_15')
    # Construction exceptions/companions require rule review; never autoaccept.
    return {'accepted': False, 'resolved': resolved, 'reasons': sorted(reasons)}


def build(root=ROOT):
    inputs = {}

    def raw(path):
        data = (root / path).read_bytes()
        inputs[str(path)] = digest(data)
        return data

    def load(path):
        return json.loads(raw(path))

    inventory = load('data/corpus/s01-reconciliation/inventory.json')
    # Recheck S01's sealed capture inputs instead of trusting a stale summary.
    for p, expected in inventory['input_hashes'].items():
        if digest(raw(p)) != expected:
            raise ValueError('Changed S01 source: ' + p)
    catalog = load('data/oracle/bulk-catalog.json')
    matrix = load('data/card-matrix.json')
    load('data/card-mechanic-reviews.json')
    refs = load('data/reference-engines.json')
    raw(RULES)
    raw('data/rules/MTG_MTR_2026_Feb27_EN.txt')
    load('data/rules/manifest.json')
    load('data/rules/tournament-manifest.json')
    raw('tools/build_selected_pool.py')
    raw('tools/test_selected_pool.py')
    raw('tools/recover_selected_pool.py')
    raw('tools/selected_pool_review.py')
    raw('tools/test_selected_pool_recovery.py')
    raw('docs/GRILL_2026_11_14_rust_mtg/ANSWERS.md')
    bulk = 'data/oracle/oracle-cards-20261114220204.jsonl.gz'
    manifest = load(bulk + '.manifest.json')
    if digest(raw(bulk)) != manifest['sha256']:
        raise ValueError('Bulk source hash mismatch')
    objects = {c.get('oracle_id', c['id']): c for c in read_cards(root / bulk)}
    printing_evidence = [(c, bulk) for c in objects.values()]
    printing_aliases = {c['id']: i for i, c in objects.items()}
    objects.update(catalog['objects'])  # retains pinned supplemental token records
    printing_evidence.extend((c, 'data/oracle/bulk-catalog.json') for c in catalog['objects'].values())
    for source in catalog['supplemental_reference_sources']:
        path = 'data/oracle/responses/' + digest(source['url'].encode()) + '.json'
        data = raw(path)
        if digest(data) != source['sha256'] or source['status'] != 200:
            raise ValueError('Supplemental reference hash/status mismatch: ' + path)
        c = json.loads(data)
        i = c.get('oracle_id', c['id'])
        printing_aliases[c['id']] = i
        objects.setdefault(i, c)
    # Earlier individual captures include additional printings/objects absent
    # from the bulk catalog's one-hop envelope. Only reachable objects enter scope.
    for path in sorted((root / 'data/oracle/responses').glob('*.json')):
        data = raw(str(path.relative_to(root)))
        c = json.loads(data)
        if c.get('object') != 'card':
            continue
        i = c.get('oracle_id', c['id'])
        printing_aliases[c['id']] = i
        objects.setdefault(i, c)
        printing_evidence.append((c, str(path.relative_to(root))))
    # Catalog records themselves are pinned above; bind acquisition provenance too.
    raw('data/oracle/catalog.json')
    sources = load('data/selected-pool/sources/manifest.json')
    banned = []
    source_review = []
    for s in sources:
        data = raw('data/selected-pool/sources/' + s['path'])
        if digest(data) != s['sha256'] or s['status'] != 200:
            raise ValueError('Unavailable/tampered primary source: ' + s['path'])
        soup = BeautifulSoup(data, 'html.parser')
        if s['path'] == 'banned-current.html':
            heading = soup.find('h3', string='Legacy Banned Cards')
            if heading is None:
                raise ValueError('Missing official Legacy section')
            banned = [li.get_text(' ', strip=True) for li in heading.parent.find_all('li')]
        else:
            text = (soup.find('main') or soup).get_text(' ', strip=True)
            if 'Legacy' not in text or 'Changes effective as of' not in text:
                raise ValueError('Missing announcement scope')
            source_review.append({'path': s['path'], 'historical_claim': s['reviewed_legacy_change'],
                                  'effective_date': s['effective_date']})
    acquisition = load('data/selected-pool/sources/oracle/manifest.json')
    for source in acquisition:
        if 'path' not in source:
            continue  # transport failure is preserved in the hashed manifest
        data = raw('data/selected-pool/sources/oracle/' + source['path'])
        if digest(data) != source['sha256']:
            raise ValueError('Changed S02 reference response')
        if source['status'] == 200:
            c = json.loads(data)
            if c.get('object') != 'card':
                raise ValueError('Reference response is not a card')
            i = c.get('oracle_id', c['id'])
            objects.setdefault(i, c)
            printing_aliases[c['id']] = i
    recovered = {}
    for directory in ('references-complete', 'printings-final', 'announcements', 'release-notes', 'mtgo-release'):
        base = 'data/selected-pool/recovery/' + directory
        receipts = load(base + '/manifest.json')
        recovered[directory] = receipts
        for receipt in receipts:
            data = raw(base + '/' + receipt['path'])
            if receipt['status'] != 200 or digest(data) != receipt['sha256']:
                raise ValueError('Recovered primary evidence failed integrity: ' + receipt['url'])
            if directory in ('announcements', 'release-notes', 'mtgo-release'):
                continue
            value = json.loads(data)
            captured_cards = value['data'] if value.get('object') == 'list' else [value]
            for c in captured_cards:
                if c.get('object') != 'card':
                    raise ValueError('Recovered response is not card data')
                i = printing_identity(c)
                if i is None:
                    if c.get('layout') == 'art_series':
                        continue
                    raise ValueError('Ambiguous recovered printing identity')
                printing_evidence.append((c, base + '/' + receipt['path']))
                printing_aliases[c['id']] = i
                objects.setdefault(i, c)
    for path in ('release-query-identities.json', 'printings-final/first-releases.json'):
        raw('data/selected-pool/recovery/' + path)
    pagination_review = verify_printing_pages(recovered['printings-final'],
        lambda p: (root / 'data/selected-pool/recovery/printings-final' / p).read_bytes(),
        json.loads((root / 'data/selected-pool/recovery/release-query-identities.json').read_bytes()),
        json.loads((root / 'data/selected-pool/recovery/printings-final/first-releases.json').read_bytes()))
    announcements = {s['effective_date']: (root / 'data/selected-pool/sources' / s['path']).read_bytes()
                     for s in sources if 'effective_date' in s}
    dates = ['2026-03-23', '2026-05-18', '2026-06-29']
    for date, receipt in zip(dates, recovered['announcements']):
        announcements[date] = (root / 'data/selected-pool/recovery/announcements' / receipt['path']).read_bytes()
    ledger = ban_ledger(announcements, (root / 'data/rules/MTG_MTR_2026_Feb27_EN.txt').read_text(), banned)
    releases = release_evidence(printing_evidence)
    mtgo_receipt = recovered['mtgo-release'][0]
    mtgo_source = 'data/selected-pool/recovery/mtgo-release/' + mtgo_receipt['path']
    platform_corrections = apply_mtgo_release(releases, printing_evidence, (root / mtgo_source).read_bytes(), mtgo_source)
    scope = scope_review(inventory)
    union = inventory['union']
    variants = union['variants']
    if not variants:
        raise ValueError('Refuse empty proposed pool')
    roots = {i for v in variants.values() for cards in v['cards'].values() for i in cards}
    if roots - objects.keys():
        raise ValueError('Missing exact Oracle identities')
    graph = dependency_graph(roots, objects, printing_aliases)
    # These are rules-defined emblems/designations, not playable Oracle cards.
    # A missing physical helper printing does not erase their semantic definition.
    rules_text = (root / RULES).read_text()
    graph['rule_defined_dependencies'] = []
    for name, number in [('The Ring', '701.54c'), ('The Monarch', '726.1')]:
        match = re.search(r'^' + re.escape(number) + r'\.? .+$', rules_text, re.MULTILINE)
        if match is None:
            raise ValueError('Pinned rule definition missing: ' + number)
        affected = [r for r in graph['edges'] + graph['missing'] if r['name'] == name]
        if affected:
            graph['rule_defined_dependencies'].append({
                'name': name, 'rule': number, 'definition': match.group(),
                'definition_hash': digest(match.group().encode()), 'rules_source': RULES,
                'rules_hash': inputs[RULES], 'sources': sorted({r['source'] for r in affected}),
                'oracle_identity': None, 'playable_definition': False})
            for row in affected:
                row['semantic_definition'] = 'rules:' + number
                row['printing_still_unavailable'] = row.get('target') is None

    graph['semantic_review_matrix'] = semantic_review(roots, objects, graph, rules_text, digest)
    graph['inline_object_descriptors'] = [
        {'source': i, 'category': h['category'], 'effect_text': effect,
         'effect_hash': digest(effect.encode()), 'definition_kind': 'symbolic_Oracle_effect',
         'rules': h['rules'], 'deck_admissible': False}
        for i, row in graph['semantic_review_matrix']['rows'].items()
        for h in row['categories'] if h['category'] in ('token_generation', 'emblem', 'copy_or_variable_object', 'keyword_generated_tokens')
        for effect in h['evidence']]
    graph['exact_reference_discovery_complete'] = not graph['missing']

    event_statuses = {}
    for observation in scope['observations']:
        statuses = {}
        for entries in variants[observation['variant_id']]['cards'].values():
            for i in entries:
                status = event_legality(i, objects[i], observation['event_date'], observation['platform'], releases, ledger)
                statuses[i] = status
                event_statuses.setdefault(i, set()).add(status)
        observation['legality_counts'] = dict(Counter(statuses.values()))
        observation['legality_issues'] = [{'oracle_id': i, 'status': status} for i, status in sorted(statuses.items())
                                          if status != 'legal_in_reviewed_window']
        observation['legality'] = 'legal_in_reviewed_window' if not observation['legality_issues'] else 'requires_review'
    by_id = {r['oracle_id']: r for r in matrix['cards']}
    cards = {}
    for i in sorted(roots):
        c, review = objects[i], by_id[i]
        cards[i] = {k: review[k] for k in ('oracle_evidence', 'oracle_evidence_hash', 'mechanics',
                    'mechanic_review', 'tests', 'implementation', 'validation', 'remaining_interactions')}
        cards[i].update({'oracle_object_hash': canonical(c), 'name': c['name'],
                        'snapshot_legacy_legality': c.get('legalities', {}).get('legacy'),
                        'legality': 'legal_in_reviewed_window' if event_statuses[i] == {'legal_in_reviewed_window'} else 'historical_requires_review',
                        'event_legality_statuses': sorted(event_statuses[i]),
                        'release_evidence': releases.get(i, {}),
                        'whole_card_support_certified': False,
                        'semantic_review': 'pending', 'dependency_source': i})
    aliases = {}
    for name, i in catalog['names'].items():
        key = name_key(name)
        if key in aliases and aliases[key] != i:
            raise ValueError('Ambiguous catalog alias: ' + name)
        aliases[key] = i
    # Exact whole Oracle names take precedence over face aliases. Preserve
    # reviewed publisher overrides; never let a face alias redirect a whole name.
    whole = {}
    face_aliases = {}
    for i in sorted(roots):
        c = objects[i]
        whole.setdefault(name_key(c['name']), set()).add(i)
        for f in c.get('card_faces', []):
            face_aliases.setdefault(name_key(f['name']), set()).add(i)
    for key, matches in whole.items():
        if len(matches) == 1:
            aliases.setdefault(key, next(iter(matches)))
    for key, matches in face_aliases.items():
        if key not in whole and len(matches) == 1:
            aliases.setdefault(key, next(iter(matches)))
    pool = {'schema': 1, 'status': 'proposed_blocked', 'accepted': False,
            'complete_all_variants': False, 'final_pool_frozen': False,
            'policy': 'Conservative envelope of ALL captured S01 variants; no unresolved observation excluded',
            'cards': cards, 'name_resolution': aliases,
            'variants': {i: v['cards'] for i, v in sorted(variants.items())},
            'dependencies': graph,
            'dependency_objects': {i: {'name': objects[i]['name'], 'layout': objects[i]['layout'],
                                     'oracle_object_hash': canonical(objects[i]),
                                     'definition_kind': 'rules_helper' if objects[i].get('type_line') == 'Card' else 'generated_or_referenced_object',
                                     'deck_admissible': False,
                                     'oracle': {k: objects[i].get(k) for k in ('oracle_text', 'card_faces', 'type_line', 'keywords')}}
                                   for i in graph['objects'] if i not in roots},
            'reference_revisions': refs, 'input_hashes': inputs,
            'additional_reference_acquisition': acquisition,
            'recovered_primary_acquisition': recovered,
            'printing_pagination_review': pagination_review,
            'official_platform_release_corrections': [i for i in platform_corrections if i in roots],
            'observed_scope_review': scope,
            'dated_legality_ledger': ledger,
            'legality_review': {'dated_findings': source_review, 'captured_official_banned_entries': banned,
                               'candidate_ban_matches': [i for i, c in cards.items() if name_key(c['name']) in {name_key(n) for n in ledger['named_bans']}],
                               'historical_verified': False,
                               'reviewed_interval': ledger['window'],
                               'missing': 'Only event/platform/release exceptions remain unresolved; see observed_scope_review.observations legality_issues'},
            'ranking_review': inventory['ranking_review'],
            'inclusion': [{'source': c['source'], 'variant_id': c['variant_id'],
                           'exact_selected_membership': c['disposition']['exact_selected_membership'],
                           'event_date': c['provenance']['event_date'], 'platform': c['platform'],
                           'historical_legality': 'unverified',
                           'status': c['disposition']['status'], 'reasons': c['disposition']['reasons']}
                          for c in inventory['candidates']],
            'blockers': [
                'Declared observed dataset uses captured top20 IDs and calendar event window; precise historical rolling ranking boundary remains unverified provenance',
                'Exact top20 membership, platform and published-size exceptions remain unresolved where observed_scope_review flags them; all candidates retained',
                'Event-specific legality exceptions remain in observed_scope_review; dated ban ledger and identity/platform release evidence resolve the other records',
                'Semantic review of every root and dependency pending, including copies, choices, generic tokens and outside-game objects',
                'Bounded mechanic/test evidence is not whole-card support; no production play catalog or qualification promotion',
            ]}
    # Bind source tests, fixture directories, and saved evidence separately. Missing
    # historical artifacts remain visible, never converted into passing tests.
    evidence = {}
    for row in cards.values():
        for test in row['tests']:
            if not isinstance(test, str):
                raise ValueError('Unknown test reference schema')
            path = Path(test.split('::')[0])
            if path.is_absolute() or '..' in path.parts:
                raise ValueError('Unsafe test reference')
            local = root / path
            historical = Path('/home/aron/Projects/Magic_AI') / path
            target = local if local.exists() else historical
            if target.is_dir():
                evidence[test] = {'status': 'directory', 'files': {
                    str(f.relative_to(target)): digest(f.read_bytes())
                    for f in sorted(target.rglob('*')) if f.is_file()}}
            elif target.is_file():
                evidence[test] = {'status': 'available', 'sha256': digest(target.read_bytes())}
            else:
                evidence[test] = {'status': 'missing', 'qualification': 'unverified'}
    pool['test_evidence_bindings'] = evidence
    for p in sorted((root / 'crates').rglob('*.rs')):
        raw(str(p.relative_to(root)))
    for p in sorted((root / 'data/references').rglob('*.json')):
        raw(str(p.relative_to(root)))
    admission = {i: assess_list({z: {objects[k]['name']: n for k, n in entries.items()}
                                for z, entries in v['cards'].items()}, pool)
                 for i, v in sorted(variants.items())}
    summary = {'proposed_variants': len(variants), 'proposed_cards': len(cards),
               'dependency_objects': len(pool['dependency_objects']), 'faces': len(graph['faces']),
               'dependency_edges': len(graph['edges']), 'missing_dependencies': len(graph['missing']),
               'legality': dict(sorted(Counter(c['legality'] for c in cards.values()).items())),
               'accepted_lists': sum(r['accepted'] for r in admission.values()),
               'accepted_pool': False,
               'scope_observation_counts': scope['counts'],
               'eligible_observed_variants': len(scope['eligible_variants']),
               'event_legality_counts': dict(Counter(o['legality'] for o in scope['observations']))}
    report = '# S02 proposed selected-pool report\n\n' + '\n'.join(f'- {k}: {v}' for k, v in summary.items())
    report += '\n\nAcceptance remains OPEN. This nonempty envelope preserves every captured variant, including unresolved taxonomy.\n\n'
    report += '\n'.join('- ' + b for b in pool['blockers']) + '\n'
    blockers = {
        'accepted': False,
        'scope_exceptions': [o for o in scope['observations'] if o['status'] != 'eligible_observed'],
        'legality_exceptions': [o for o in scope['observations'] if o['legality'] != 'legal_in_reviewed_window'],
        'missing_exact_discovered_references': graph['missing'],
        'semantic_policy_review': graph['semantic_review_matrix']['reviewed_category_policies'],
        'semantic_per_card_review_pending': sorted(roots),
        'mechanic_review_pending': sorted(i for i, row in cards.items() if row['mechanic_review'] != 'reviewed'),
        'scope_boundary': scope['capture_time_limit'],
        'qualification': 'No whole-card support or production admission promotion; existing bounded reviews remain bounded',
    }
    return {'pool.json': encoded(pool), 'admission.json': encoded(admission), 'blockers.json': encoded(blockers),
            'summary.json': encoded(summary), 'REPORT.md': report.encode()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--output', type=Path)
    mode.add_argument('--verify', type=Path)
    args = parser.parse_args()
    result = build()
    if args.verify:
        for name, data in result.items():
            if (args.verify / name).read_bytes() != data:
                raise SystemExit('Rebuild differs: ' + name)
        print('Verified deterministic proposed pool; acceptance remains open')
    else:
        args.output.mkdir(parents=True, exist_ok=False)
        for name, data in result.items():
            (args.output / name).write_bytes(data)
        print(result['summary.json'].decode(), end='')


if __name__ == '__main__':
    main()
