"""Offline Q01 obligation/evidence audit. No native execution or qualification."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
EXTERNAL = Path('/home/aron/Projects/Magic_AI')
BULK = 'data/oracle/oracle-cards-20261114220204.jsonl.gz'
RULES = 'data/rules/MagicCompRules-20261106.txt'
FAMILIES = {
    'fetch': ['data/references/dual-land-fixtures.json', 'artifacts/differential/fetch-comparison.json'],
    'basic': [], 'dual': ['data/references/dual-land-fixtures.json'],
    'damage': ['artifacts/differential/damage-comparison.json'],
    'force': ['artifacts/differential/force-comparison.json'],
    'daze': ['artifacts/differential/daze-comparison.json'],
    'lands': ['artifacts/differential/lands-comparison.json'],
}
REFS = {'modals': 'modals-fixtures', 'lessons': 'lesson-fixtures',
        'cantrips': 'cantrip-fixtures', 'replicate': 'replicate-fixtures',
        'cutter': 'cutter-fixture', 'channeler': 'channeler-fixture',
        'negation': 'negation-fixtures', 'control': 'control-fixtures',
        'karakas': 'karakas-fixtures', 'bauble': 'bauble-fixture',
        'price': 'price-fixtures', 'divided': 'divided-fixtures',
        'talent': 'talent-fixture', 'surveil': 'surveil-land-fixtures', 'heat': 'unholy-heat-fixture'}


def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def read(p):
    return json.loads((ROOT / p).read_text())


def external_path(p, external):
    return external / p if p.startswith(('artifacts/', '.tmp/')) else ROOT / p


def norm(s):
    return re.sub('[^a-z0-9]', '', s.lower())


def validate(report):
    rows = report['cards']
    assert len(rows) == 32 and len({r['name'] for r in rows}) == 32
    assert {r['name'] for r in rows} == set(report['registered_names'])
    assert report['whole_card_or_deck_certified'] is False
    for row in rows:
        assert row['qualified'] is False
        assert row['oracle_id'] and row['interaction_obligations'] and row['blockers']
        assert row['abilities'] == row['oracle_text'].splitlines()  # no dropped clauses
        assert row['references']['xmage'] and row['references']['forge']
        assert row['rules_text'] and row['remaining_interactions']
        assert row['evidence'] or row['family'] == 'dual'
        assert row['blockers'] == next(r['blockers'] for r in read('docs/coverage/q01/checklist.json')['cards'] if r['ticket'] == row['ticket'])
        for ref in row['references'].values():
            assert ref['sha256'] and ref['text']
        assert not any(e['status'] == 'missing' for e in row['evidence'])
    return True


def build(external=EXTERNAL):
    checklist = read('docs/coverage/q01/checklist.json')
    decks = read('fixtures/matches/featured-izzet-mirror.json')['setup']['decks']
    assert decks[0] == decks[1]
    names = set(decks[0]['main']) | set(decks[0]['sideboard'])
    oracle = {}
    with gzip.open(ROOT / BULK, 'rt') as f:
        for line in f:
            card = json.loads(line)
            if card['name'] in names and card.get('layout') not in ('token', 'art_series'):
                assert card['name'] not in oracle, 'ambiguous bulk identity'
                oracle[card['name']] = card
    assert names == set(oracle)
    assert sha(ROOT / BULK) == read(BULK + '.manifest.json').get('sha256', sha(ROOT / BULK))
    assert sha(ROOT / RULES) == read('data/rules/manifest.json')['sha256']
    reviews = read('data/card-mechanic-reviews.json')
    inputs = {p: sha(ROOT / p) for p in [BULK, RULES, 'docs/coverage/q01/checklist.json',
        'data/card-mechanic-reviews.json', 'fixtures/matches/featured-izzet-mirror.json',
        'docs/coverage/P01.md', 'data/corpus/s01-reconciliation/REPORT.md',
        'crates/mtg-cards/src/lib.rs', 'crates/mtg-core/src/game.rs',
        'crates/mtg-core/src/game/resolution.rs']}
    rules_text = (ROOT / RULES).read_text()
    inventories = {engine: read(f'data/references/{engine}/test-inventory.json') for engine in ('xmage', 'forge')}
    source_paths = {}
    for engine, pattern in [('xmage', 'Mage.Sets/src/mage/cards/*/*.java'), ('forge', 'forge-gui/res/cardsfolder/*/*.txt')]:
        source_paths[engine] = {norm(p.stem): p for p in (external / '.tmp/references' / engine).glob(pattern)}
    for p in (external / '.tmp/references/xmage/Mage/src/main/java/mage/cards/basiclands').glob('*.java'):
        source_paths['xmage'][norm(p.stem)] = p
    original_candidates = {name: [] for name in names}
    for engine, inv in inventories.items():
        ref_root = external / '.tmp/references' / engine
        assert subprocess.check_output(['git', '-C', str(ref_root), 'rev-parse', 'HEAD'], text=True).strip() == inv['revision']
        for case in inv['files']:
            actual = ref_root / case['path']
            text = actual.read_text()
            mentioned = [name for name in names if '"' + name + '"' in text]
            if not mentioned:
                continue
            assert sha(actual) == case['sha256']
            methods = list(re.finditer(r'public void (\w+)\s*\(', text))
            for name in mentioned:
                hits = [m[1] for j, m in enumerate(methods)
                        if '"' + name + '"' in text[m.start():methods[j+1].start() if j+1 < len(methods) else len(text)]]
                original_candidates[name].append(dict(engine=engine, path=case['path'], sha256=sha(actual),
                    methods=hits, disposition='Literal-name original candidate; applicability/translation pending; Q01 did not execute',
                    ignore_markers=[line.strip() for line in text.splitlines() if '@Ignore' in line or '@Disabled' in line]))
    cards = []
    for obligation in checklist['cards']:
        row = dict(obligation)
        card = oracle[row['name']]
        row.update({k: card.get(k, '') for k in ('oracle_id', 'oracle_text', 'type_line', 'mana_cost')})
        row['abilities'] = row['oracle_text'].splitlines()
        row['registered_copies_per_deck'] = {zone: decks[0][zone].get(row['name'], 0) for zone in ('main', 'sideboard')}
        row['qualified'] = False
        review = reviews.get(row['oracle_id'])
        row['bounded_review'] = review
        row['remaining_interactions'] = review['remaining_interactions'] if review else ['No bounded matrix review; all whole-card obligations open.']
        row['rules_text'] = {}
        for rule in row['rules']:
            lines = [s for s in rules_text.splitlines() if re.match(r'^' + re.escape(rule) + r'(?:[a-z.]|\s)', s)]
            assert lines, rule
            row['rules_text'][rule] = lines
        row['references'] = {}
        row['upstream_candidates'] = original_candidates[row['name']]
        for engine, inv in inventories.items():
            p = source_paths[engine].get(norm(row['name']))
            assert p, (engine, row['name'])
            assert hashlib.sha256(subprocess.check_output(['git', '-C', str(external / '.tmp/references' / engine), 'show', 'HEAD:' + p.relative_to(external / '.tmp/references' / engine).as_posix()])).hexdigest() == sha(p)
            logical = p.relative_to(external).as_posix()
            row['references'][engine] = {'path': logical, 'revision': inv['revision'], 'sha256': sha(p), 'text': p.read_text()}
        refs = list(FAMILIES.get(row['family'], []))
        if row['family'] in REFS:
            refs.append('data/references/' + REFS[row['family']] + '.json')
        refs += review.get('tests', []) if review else []
        # Attach comparison/manifest/diagnosis cited by each reference record without promoting its scope.
        for path in list(refs):
            if path.startswith('data/references/'):
                def collect(value):
                    if isinstance(value, dict):
                        for v in value.values(): collect(v)
                    elif isinstance(value, list):
                        for v in value: collect(v)
                    elif isinstance(value, str) and value.startswith('artifacts/') and value.endswith('.json'):
                        refs.append(value)
                collect(read(path))
        row['existing_original_dispositions'] = []
        candidate_paths = {c['path'] for c in row['upstream_candidates']}
        for engine in inventories:
            disposition_path = f'data/references/{engine}/dispositions.json'
            for original in read(disposition_path).get('cases', []):
                if original.get('file') in candidate_paths:
                    row['existing_original_dispositions'].append(dict(engine=engine, record=original))
                    for key in ('evidence', 'differential_evidence'):
                        if original.get(key): refs.append(original[key])
        row['evidence'] = []
        for path in sorted(set(refs)):
            p = external_path(path, external)
            item = {'path': path, 'status': 'existing' if p.exists() else 'missing', 'kind': 'historical bounded evidence' if path.startswith('artifacts/') else 'source/test/reference only'}
            if p.is_file(): item['sha256'] = sha(p)
            elif p.is_dir(): item['files'] = {q.relative_to(p).as_posix(): sha(q) for q in sorted(p.rglob('*')) if q.is_file()}
            row['evidence'].append(item)
        cards.append(row)
    alternatives = []
    catalog = read('data/oracle/bulk-catalog.json')['names']
    for p in sorted((ROOT / 'docs/GRILL_2026_11_14_rust_mtg/legacy-scope/featured-decks').glob('*.txt')):
        deck_names = {m[1] for line in p.read_text().splitlines() if (m := re.match(r'\d+ (.+)', line))}
        alternatives.append({'path': p.relative_to(ROOT).as_posix(), 'sha256': sha(p), 'names': len(deck_names), 'without_bounded_review': sum(catalog.get(n) not in reviews for n in deck_names)})
    result = {'matchup_comparison': alternatives, 'scope': __doc__, 'registered_names': sorted(names), 'inputs': inputs, 'cards': cards,
              'whole_card_or_deck_certified': False, 'external_read_only_root': str(external),
              'reference_search_limit': 'Literal-name upstream test methods are discovery candidates only; helper/comment matches are not applicability. Cross-mechanic originals and disabled methods require CARD review. Adapter cases are authored, not originals.'}
    validate(result)
    return result


def render(report):
    out = ['# Q01 — Featured Izzet qualification audit', '',
           'All 32 names and every Oracle line are retained below. **No card is qualified.**',
           'Existing code, tests and bounded native comparisons are evidence candidates, not whole-card acceptance.',
           'Pinned complete reference implementations, hashes and rule paragraphs are in `audit.json`.', '',
           'Every CARD also requires P03 legal bot/human decisions, both perspectives, exact replay, stale/illegal-choice atomicity,',
           'pinned build identity and original-case dispositions. These obligations apply even if no new Rust primitive is needed.', '',
           'Replacement, layers and off-mirror targeting gaps remain required by whole-card acceptance. They are not waived',
           'because no registered opponent produces them. Historical S01 availability/legality remains unresolved.', '']
    for r in report['cards']:
        out += [f"## {r['ticket']} — {r['name']}", '', f"Oracle `{r['oracle_id']}`; {r['mana_cost']} {r['type_line']}.", '']
        out += ['> ' + line for line in r['abilities']] or ['> No printed rules text; intrinsic land abilities follow rule 305.6.']
        out += ['', '**Required checks:** ' + r['interaction_obligations'], '',
                '**Missing/partial primitive blockers:** ' + ', '.join(r['blockers']) + '; P03 validates shared decisions.', '',
                '**Bounded review:** ' + (r['bounded_review']['validation'] if r['bounded_review'] else 'Absent. No inference from another dual land.'), '',
                '**Remaining review gaps (retained verbatim):**', '']
        out += ['- ' + s for s in r['remaining_interactions']]
        out += ['', '**Rules:** ' + ', '.join(r['rules']) + '.', '', '**Pinned reference implementations:**', '']
        out += [f"- `{ref['path']}` @ `{ref['revision']}`; SHA-256 `{ref['sha256']}`." for ref in r['references'].values()]
        out += ['', '**Existing evidence/source anchors:**', '']
        out += [f"- `{e['path']}` ({e['kind']}; {e['status']})." for e in r['evidence']]
        out += ['', '**Original-case discovery (not new execution):**', '']
        out += [f"- `{c['path']}`: {', '.join(c['methods'])}; {c['disposition']}. Disabled markers: {c['ignore_markers']}." for c in r['upstream_candidates'][:10]] or ['- No literal-name original test found; mechanic-level applicability search remains required.']
        if len(r['upstream_candidates']) > 10:
            out += ['', f"First 10 of {len(r['upstream_candidates'])} literal-name candidate files shown; complete paths/methods/disabled markers and hashes in audit.json. Common land/Bolt mentions are not necessarily direct tests."]
        if r['existing_original_dispositions']:
            out += ['', '**Existing original dispositions (unchanged, not rerun):**', '']
            out += [f"- {x['engine']}: `{x['record'].get('file')}` / `{x['record'].get('method', x['record'].get('case'))}`: {x['record'].get('upstream_execution', 'see original record')}; evidence `{x['record'].get('evidence')}`; differential `{x['record'].get('differential_evidence')}`. Full original scope in audit.json." for x in r['existing_original_dispositions']]
        is_land = r['type_line'].startswith(('Land', 'Basic Land', 'Legendary Land'))
        out += ['', '**Applicability:** ' + ('Land play is a special action, not casting; spell modes/alternate spell costs N/A. Mana abilities do not use stack. Printed nonmana abilities still use stack.' if is_land else 'Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.'),
                'All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.', '']
    return '\n'.join(out) + '\n'


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True, help='fresh directory only')
    parser.add_argument('--external-root', type=Path, default=EXTERNAL)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=False)
    result = build(args.external_root)
    (args.output / 'audit.json').write_text(json.dumps(result, indent=2, sort_keys=True) + '\n')
    (args.output / 'REPORT.md').write_text(render(result))
    print(json.dumps({'cards': len(result['cards']), 'qualified': 0, 'output': str(args.output)}))
