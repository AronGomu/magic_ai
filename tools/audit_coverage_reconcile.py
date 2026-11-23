"""Read-only, deterministic definition/identity/review inventory; never qualifies cards."""
import gzip
import json
import re
from collections import Counter
from compare_damage_scenarios import ROOT, sha
from verify_coverage_reconcile import read

BULK = 'data/oracle/oracle-cards-20261114220204.jsonl.gz'
PROVISIONAL = 'docs/GRILL_2026_11_14_rust_mtg/legacy-scope/provisional-card-names.txt'


def registrations(text):
    # Bounded to the pinned registry's literal insertions and name-tuple loops.
    result = set(re.findall(r'defs\.insert\(\s*"([^"]+)"\.into\(\)', text))
    for match in re.finditer(
            r'let (\w+) = "([^"]+)";\s*defs\.insert\(\s*\1\.into\(\)', text):
        result.add(match[2])
    for match in re.finditer(r'for \(name,[^\n]* in \[', text):
        tail = text[match.end():]
        table, body = tail.split('] {', 1)
        body = body.split('\n    }', 1)[0]
        if re.search(r'defs\.insert\(\s*name\.into\(\)', body):
            result.update(re.findall(r'\(\s*"([^"]+)"\s*,', table))
    # Inline immutable families may begin with a direct definition tuple or
    # map a table of name/parameter tuples into definitions.
    result.update(re.findall(
        r'DefinitionFamily::new\(\s*"[^" ]+",\s*\[\s*\(\s*"([^"]+)"\.into\(\)\s*,\s*Definition::\w+',
        text,
    ))
    for match in re.finditer(r'DefinitionFamily::new\(\s*"[^" ]+",\s*\[', text):
        table, _, mapping = text[match.end():].partition(']\n')
        if re.match(r'\s*\.into_iter\(\)\s*\.map\(\|\(name,[^|]+\|', mapping):
            result.update(re.findall(r'\(\s*"([^"]+)"\s*,', table))
    return result


def build():
    catalog = read('data/oracle/bulk-catalog.json')
    matrix = read('data/card-matrix.json')
    reviews = read('data/card-mechanic-reviews.json')
    lib = (ROOT/'crates/mtg-cards/src/lib.rs').read_text().split('#[cfg(test)]')[0]
    turns = lib.split('pub fn turn_scenario_definitions()', 1)[1]
    damage_path = 'crates/mtg-cards/src/damage_family.rs'
    damage = (ROOT/damage_path).read_text()
    initial = {name for name, kind in re.findall(
        r'\(\s*"([^"]+)"\.into\(\),\s*Definition::(\w+)', damage)
        if kind != 'CreatureFixture'}
    names = initial | registrations(turns)
    # The turn registry removes CreatureFixture definitions, then reinserts Craw Wurm.
    paths = ['crates/mtg-cards/src/lib.rs', damage_path]
    for module in ('gust', 'dauthi', 'mill_watchers', 'devour', 'cantrip_family', 'graveyard_lands_family', 'spells_tokens_family', 'interaction_family', 'combat_family', 'tamiyo_family', 'delver_family', 'brazen_borrower_family', 'chandra_family', 'bilbo_family',
                   'engineered_explosives_family', 'ethereal_forager_family', 'soul_guide_lantern_family',
                   'kaito_family', 'veil_family'):
        path = f'crates/mtg-cards/src/{module}.rs'
        paths.append(path)
        names.update(registrations((ROOT/path).read_text()))
    provisional = set((ROOT/PROVISIONAL).read_text().splitlines())
    candidates = {r['oracle_id']: r for r in matrix['cards']}
    wanted = names | provisional | set(catalog['names'])
    identities = dict(catalog['names'])
    bulk_matches = {}
    with gzip.open(ROOT/BULK, 'rt') as stream:
        for line in stream:
            obj = json.loads(line)
            if obj['name'] in wanted and obj.get('layout') not in ('token', 'double_faced_token', 'emblem', 'art_series'):
                identity = obj.get('oracle_id')
                if identity is not None:
                    bulk_matches.setdefault(obj['name'], set()).add(identity)
    for name, matches in bulk_matches.items():
        if name not in identities and len(matches) == 1:
            identities[name] = next(iter(matches))
    rows = []
    for name in sorted(wanted):
        identity = identities.get(name)
        row = candidates.get(identity)
        review = reviews.get(identity)
        rows.append({'name': name, 'oracle_id': identity,
                     'definition_registered': name in names,
                     'bulk_oracle_matches': sorted(bulk_matches.get(name, [])),
                     'provisional_membership': name in provisional,
                     'candidate_membership': row is not None,
                     'review': review,
                     'implementation': review.get('implementation', 'unsupported') if review else 'unreviewed',
                     'qualification': review.get('validation', 'unverified') if review else 'unverified',
                     'remaining_interactions': review.get('remaining_interactions', []) if review else [],
                     'whole_card_or_deck_certified': False})
    return {'scope': __doc__, 'definition_basis': 'Pinned source registration audit, not executable enumeration or whole-card support',
            'inputs': {p: sha(ROOT/p) for p in paths + [BULK, PROVISIONAL, 'data/oracle/bulk-catalog.json', 'data/card-matrix.json', 'data/card-mechanic-reviews.json']},
            'counts': {'turn_definitions': len(names), 'provisional_names': len(provisional),
                       'candidate_identities': len(candidates), 'reviews': len(reviews),
                       'definitions_without_oracle': sum(r['definition_registered'] and r['oracle_id'] is None for r in rows),
                       'definitions_without_review': sum(r['definition_registered'] and r['review'] is None for r in rows)},
            'candidate_implementation_counts': dict(sorted(Counter(r['implementation'] for r in matrix['cards']).items())),
            'candidate_qualification_counts': dict(sorted(Counter(r['validation'] for r in matrix['cards']).items())),
            'cards': rows, 'whole_card_or_deck_certified': False, 'full_goal_complete': False}


if __name__ == '__main__':
    print(json.dumps(build(), indent=2, sort_keys=True))
