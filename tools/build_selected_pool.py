#!/usr/bin/env python3
"""Build a proposed scope envelope, never a production admission catalog.

All captured variants are retained because historical inclusion is unresolved.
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
        if c.get('layout') in ('token', 'double_faced_token', 'emblem'):
            continue
        text = '\n'.join(f.get('oracle_text', '') for f in c.get('card_faces') or [c])
        for part in c.get('all_parts', []):
            target = printings.get(part['id'])
            if target == i:
                continue
            semantic = (part.get('component') in ('token', 'meld_part', 'meld_result')
                        or part['name'].casefold() in text.casefold())
            row = {'source': i, 'printing_id': part['id'], 'name': part['name'],
                   'component': part.get('component'), 'target': target}
            if not semantic:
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
            if row['legality'] != 'legal':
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
    bulk = 'data/oracle/oracle-cards-20261114220204.jsonl.gz'
    manifest = load(bulk + '.manifest.json')
    if digest(raw(bulk)) != manifest['sha256']:
        raise ValueError('Bulk source hash mismatch')
    objects = {c.get('oracle_id', c['id']): c for c in read_cards(root / bulk)}
    printing_aliases = {c['id']: i for i, c in objects.items()}
    objects.update(catalog['objects'])  # retains pinned supplemental token records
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
        affected = [r for r in graph['missing'] if r['name'] == name]
        if affected:
            graph['rule_defined_dependencies'].append({
                'name': name, 'rule': number, 'definition': match.group(),
                'definition_hash': digest(match.group().encode()), 'rules_source': RULES,
                'rules_hash': inputs[RULES], 'sources': sorted({r['source'] for r in affected}),
                'oracle_identity': None, 'playable_definition': False})
            for row in affected:
                row['semantic_definition'] = 'rules:' + number
                row['printing_still_unavailable'] = True

    by_id = {r['oracle_id']: r for r in matrix['cards']}
    cards = {}
    for i in sorted(roots):
        c, review = objects[i], by_id[i]
        cards[i] = {k: review[k] for k in ('oracle_evidence', 'oracle_evidence_hash', 'mechanics',
                    'mechanic_review', 'tests', 'implementation', 'validation', 'remaining_interactions')}
        cards[i].update({'oracle_object_hash': canonical(c), 'name': c['name'],
                        'snapshot_legacy_legality': c.get('legalities', {}).get('legacy'),
                        'legality': legality(c, banned), 'whole_card_support_certified': False,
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
                                     'oracle': {k: objects[i].get(k) for k in ('oracle_text', 'card_faces', 'type_line', 'keywords')}}
                                   for i in graph['objects'] if i not in roots},
            'reference_revisions': refs, 'input_hashes': inputs,
            'additional_reference_acquisition': acquisition,
            'legality_review': {'dated_findings': source_review, 'captured_official_banned_entries': banned,
                               'candidate_ban_matches': [i for i, c in cards.items() if c['legality'] != 'historical_unverified'],
                               'historical_verified': False,
                               'missing': 'Complete effective-dated ban/release and paper/MTGO availability evidence for each event; present-day absence is insufficient'},
            'ranking_review': inventory['ranking_review'],
            'inclusion': [{'source': c['source'], 'variant_id': c['variant_id'],
                           'exact_selected_membership': c['disposition']['exact_selected_membership'],
                           'event_date': c['provenance']['event_date'], 'platform': c['platform'],
                           'historical_legality': 'unverified',
                           'status': c['disposition']['status'], 'reasons': c['disposition']['reasons']}
                          for c in inventory['candidates']],
            'blockers': [
                'Ranking exact capture time and source rolling cutoff not recovered; later rosters cannot establish earlier publication',
                'All 4778 S01 historical observations unresolved; exact taxonomy/event/platform evidence still missing where flagged',
                'Historical legality/release/platform evidence incomplete; snapshot legal is not historical legal',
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
               'accepted_pool': False}
    report = '# S02 proposed selected-pool report\n\n' + '\n'.join(f'- {k}: {v}' for k, v in summary.items())
    report += '\n\nAcceptance remains OPEN. This nonempty envelope preserves every captured variant, including unresolved taxonomy.\n\n'
    report += '\n'.join('- ' + b for b in pool['blockers']) + '\n'
    return {'pool.json': encoded(pool), 'admission.json': encoded(admission),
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
