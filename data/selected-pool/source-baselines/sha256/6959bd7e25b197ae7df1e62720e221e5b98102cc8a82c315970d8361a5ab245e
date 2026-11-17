#!/usr/bin/env python3
"""Reconcile frozen variants with explicit, inspectable archetype criteria.
Unmatched/conflicting cases stay in scope review; similarity never excludes a deck.
"""
from collections import Counter, defaultdict
import hashlib
import json
from pathlib import Path

from build_corpus import normalize_deck
from build_oracle_catalog import read_cards, name_key
from normalize_oracle import atomic_json

ROOT = Path(__file__).resolve().parents[1]
RANKING = 'docs/GRILL_2026_11_14_rust_mtg/legacy-scope/archetypes.json'
RULE_KEYS = {'id', 'status', 'archetype', 'archetype_path', 'reason', 'main_all', 'main_any', 'main_none',
             'side_all', 'side_none', 'anywhere_all', 'main_min', 'main_max',
             'colors_within', 'colors_include', 'label_contains'}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def rule_names(rule):
    result = set()
    for key in ('main_all', 'main_none', 'side_all', 'side_none', 'anywhere_all'):
        result.update(rule.get(key, []))
    for group in rule.get('main_any', []):
        result.update(group)
    return result


def validate_rules(rules, archetypes, names):
    seen = set()
    for rule in rules:
        if set(rule) - RULE_KEYS or rule['id'] in seen:
            raise ValueError('Unknown rule fields or duplicate ID: ' + rule['id'])
        seen.add(rule['id'])
        if not rule.get('reason') or rule['status'] not in ('selected', 'excluded'):
            raise ValueError('Missing reason or invalid rule status')
        if rule['status'] == 'selected' and archetypes.get(rule.get('archetype_path')) != rule.get('archetype'):
            raise ValueError('Invalid selected archetype: ' + rule['id'])
        if rule['status'] == 'excluded' and rule.get('archetype') is not None:
            raise ValueError('Exclusion cannot assign a selected archetype')
        if rule_names(rule) - names.keys():
            raise ValueError('Unresolved rule card names: ' + str(rule_names(rule) - names.keys()))
        if any(not group for group in rule.get('main_any', [])):
            raise ValueError('Empty any-of condition')
        for key in ('colors_within', 'colors_include'):
            if set(rule.get(key, [])) - set('WUBRG'):
                raise ValueError('Invalid color condition')
        if not (rule.get('main_all') or rule.get('main_any') or rule.get('anywhere_all')):
            raise ValueError('Every rule needs positive card-content evidence')


def spell_colors(cards, objects):
    result = set()
    for identity in cards['main']:
        card = objects[identity]
        faces = card.get('card_faces', [card])
        # Transform backs are not spells cast from the hand. Counting Tamiyo's
        # green back as a splash misclassifies ordinary UW/UB/UR cantrip decks.
        if card.get('layout') in ('transform', 'meld', 'double_faced_token'):
            faces = faces[:1]
        for face in faces:
            if 'Land' not in face['type_line']:
                result.update(face.get('colors', []))
    return result


def matches(rule, cards, labels, names, colors):
    main, side = set(cards['main']), set(cards['sideboard'])
    for key, zone in [('main_all', main), ('side_all', side), ('anywhere_all', main | side)]:
        if any(names[name] not in zone for name in rule.get(key, [])):
            return False
    for key, zone in [('main_none', main), ('side_none', side)]:
        if any(names[name] in zone for name in rule.get(key, [])):
            return False
    if any(not any(names[name] in main for name in group) for group in rule.get('main_any', [])):
        return False
    size = sum(cards['main'].values())
    if size < rule.get('main_min', 0) or size > rule.get('main_max', size):
        return False
    if 'colors_within' in rule and not colors <= set(rule['colors_within']):
        return False
    if not set(rule.get('colors_include', [])) <= colors:
        return False
    if 'label_contains' in rule and not any(fragment.casefold() in label.casefold()
            for fragment in rule['label_contains'] for label in labels):
        return False
    return True


def classify(cards, labels, rules, names, objects):
    colors = spell_colors(cards, objects)
    matching = [rule for rule in rules if matches(rule, cards, labels, names, colors)]
    selected = sorted({r['archetype'] for r in matching if r['status'] == 'selected'})
    excluded = any(r['status'] == 'excluded' for r in matching)
    if len(selected) == 1 and not excluded:
        status, reason = 'selected', 'One selected content signature matches without a conflicting exclusion'
    elif not selected and excluded:
        status, reason = 'excluded', 'Positive signature of a separate nonselected archetype'
    else:
        status, reason = 'needs_review', 'No matching content signature' if not matching else 'Conflicting content signatures'
    return {'status': status, 'archetypes': selected, 'reason': reason,
            'archetype_paths': sorted({r['archetype_path'] for r in matching if r['status'] == 'selected'}),
            'membership_verified': False, 'basis': 'provisional_content_signature',
            'matched_rules': [r['id'] for r in matching], 'main_spell_colors': sorted(colors)}


def build(union, rules, names, objects, archetypes, duplicate_names=()):
    assignments = {}
    label_rows = defaultdict(lambda: {'variants': set(), 'submissions': set(), 'statuses': Counter(), 'archetypes': Counter()})
    for identity, variant in sorted(union['variants'].items()):
        labels = sorted({o['source_archetype'] for sid in variant['submissions']
                         for o in union['submissions'][sid]['observations']})
        assigned = classify(variant['cards'], labels, rules, names, objects)
        observations = [o for sid in variant['submissions'] for o in union['submissions'][sid]['observations']]
        primary = [o for o in observations if o['source'].startswith('https://www.mtggoldfish.com/deck/')
                   and o.get('membership_consistent') is True and o.get('archetype_path') in archetypes
                   and o['archetype_path'] in o.get('roster_memberships', [])]
        if primary:
            assigned['content_classification'] = {key: assigned[key] for key in ('status','archetypes','archetype_paths','reason')}
            paths = sorted({o['archetype_path'] for o in primary})
            assigned.update(status='selected', archetype_paths=paths,
                            archetypes=sorted({archetypes[p] for p in paths}), membership_verified=True,
                            basis='primary_roster_and_deck_membership',
                            reason='Archived primary roster and recovered deck agree on exact selected source IDs',
                            membership_sources=[{'source': o['source'], 'sha256': o['source_sha256'], 'archetype_path': o['archetype_path']} for o in primary])
        elif any(name in duplicate_names for name in assigned['archetypes']):
            assigned.update(status='needs_review', reason='Captured source has multiple archetype IDs with this name; content alone cannot disambiguate')
        assigned['source_labels'] = labels
        assigned['submissions'] = variant['submissions']
        assignments[identity] = assigned
        for sid in variant['submissions']:
            submission = union['submissions'][sid]
            for observation in submission['observations']:
                # Linked events can contain multiple publishers. Keep each
                # observation's publisher instead of calling it "original".
                dataset = observation.get('dataset', submission['event_id'].split(':', 1)[0])
                if dataset == 'original':
                    raise ValueError('Linked event observation is missing its source dataset')
                row = label_rows[(dataset, observation['source_archetype'])]
                if sid in row['submissions']:
                    continue
                row['variants'].add(identity)
                row['submissions'].add(sid)
                row['statuses'][assigned['status']] += 1
                row['archetypes'].update(assigned['archetypes'])
    return {
        'schema': 1, 'complete_all_variants': False, 'content_classifications_are_provisional': True,
        'membership_policy': 'Unique positive content signature selects; explicit nonselected signatures exclude; unmatched or conflicting variants remain needs_review',
        'assignments': assignments,
        'summary': {'variants': dict(Counter(a['status'] for a in assignments.values())),
                    'submissions': dict(Counter(a['status'] for s in union['submissions'].values() for a in [assignments[s['variant_id']]]))},
        'labels': [{'dataset': dataset, 'label': label, 'variants': len(row['variants']),
                    'submissions': len(row['submissions']), 'statuses': dict(row['statuses']),
                    'archetypes': dict(row['archetypes'])}
                   for (dataset, label), row in sorted(label_rows.items())],
        'remaining_gates': ['Review every needs_review variant and source-label discrepancy',
                            'Reconcile ranking dates and source inclusion', 'Historical legality',
                            'Semantic reference closure and full validation matrix'],
    }


def main():
    paths = ['data/corpus/normalized-union.json', 'data/oracle/bulk-catalog.json',
             'data/corpus/taxonomy-rules.json', RANKING]
    union, catalog, policy, ranking = [json.loads((ROOT / p).read_text()) for p in paths]
    names = dict(catalog['names'])
    missing = set().union(*(rule_names(rule) for rule in policy['rules'])) - names.keys()
    # Validate even absent condition names against the pinned bulk metadata, so a
    # misspelling cannot silently become an always-absent exclusion condition.
    bulk_path = next((ROOT / 'data/oracle').glob('oracle-cards-*.jsonl.gz'))
    manifest_path = bulk_path.with_suffix(bulk_path.suffix + '.manifest.json')
    if sha(bulk_path) != json.loads(manifest_path.read_text())['sha256']:
        raise ValueError('Pinned bulk checksum mismatch')
    if missing:
        candidates = defaultdict(set)
        for card in read_cards(bulk_path):
            if card.get('layout') == 'art_series':
                continue
            for name in missing:
                if name_key(name) == name_key(card['name']):
                    candidates[name].add(card.get('oracle_id', card['id']))
        for name, identities in candidates.items():
            if len(identities) == 1:
                names[name] = next(iter(identities))
    archetypes = {a['path']: a['archetype'] for a in ranking['archetypes']}
    validate_rules(policy['rules'], archetypes, names)
    registry_path = ROOT / 'data/corpus/goldfish/source-ranking.json'
    registry = json.loads(registry_path.read_text())
    if registry['source_sha256'] != sha(ROOT / 'docs/GRILL_2026_11_14_rust_mtg/legacy-scope/ranking-source.html'):
        raise ValueError('Stale source archetype registry')
    result = build(union, policy['rules'], names, catalog['objects'], archetypes, registry['duplicate_names'])
    result['input_hashes'] = {p: sha(ROOT / p) for p in paths}
    result['input_hashes'][str(bulk_path.relative_to(ROOT))] = sha(bulk_path)
    result['input_hashes'][str(registry_path.relative_to(ROOT))] = sha(registry_path)
    result['classifier_sha256'] = sha(Path(__file__))
    result['resolved_rule_names'] = {n: names[n] for n in sorted(set().union(*(rule_names(r) for r in policy['rules'])))}
    atomic_json(ROOT / 'data/corpus/taxonomy.json', result)
    print(json.dumps(result['summary']))
    # Human review includes every unresolved variant's full main/sideboard,
    # source links and exact identity; no discarded or truncated tail.
    review = []
    for identity, assignment in result['assignments'].items():
        if assignment['status'] != 'needs_review':
            continue
        cards = union['variants'][identity]['cards']
        review.append({'variant': identity, **assignment,
                       'cards': {zone: {catalog['objects'][key]['name']: count for key, count in counts.items()} for zone, counts in cards.items()},
                       'sources': sorted({o['source'] for sid in assignment['submissions'] for o in union['submissions'][sid]['observations']})})
    atomic_json(ROOT / 'data/corpus/taxonomy-review.json', review)


if __name__ == '__main__':
    main()
