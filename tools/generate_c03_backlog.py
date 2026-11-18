#!/usr/bin/env python3
"""Publish the frozen S02 dependency backlog, offline and without promotion.

Outputs are a repo-relative patch tree in a NEW directory. Existing authored
files receive only a delimited additive section. Never overwrite a run directory.
"""
import argparse
from collections import defaultdict
import hashlib
import json
import os
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
BASE = 'tickets/parallel-implementation/'
GEN = BASE + 'selected/'
DOC = 'docs/coverage/c03/'
START = '<!-- C03 generated dependencies: begin -->'
END = '<!-- C03 generated dependencies: end -->'
UUID = r'[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}'
REPRESENTATIVE_DECKS = ('Izzet Delver', 'Hogaak Tempo', 'Eldrazi', 'Doomsday')
# These are reused sub-primitives, NOT complete implementations of a family.
OWNERS = {
 'combat-life-damage-and-counters': ['M03', 'M05'],
 'continuous-replacement-and-prohibition': ['M01', 'M02', 'M04', 'M05', 'M06'],
 'costs-permissions-and-mana': ['M07'],
 'definitions-and-characteristics': ['M06'],
 'generated-copy-faces-and-outside': ['M08', 'M09'],
 'triggers-activation-and-linkage': ['M08'],
 'turn-control-random-and-game-end': [],
 'zones-library-and-decisions': ['M04', 'M05'],
}


def dump(obj):
    return json.dumps(obj, indent=2, sort_keys=True, ensure_ascii=False) + '\n'


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def strip_block(text):
    return re.sub(r'\n*' + re.escape(START) + r'.*?' + re.escape(END) + r'\n*', '', text, flags=re.S).rstrip() + '\n'


def ticket_paths(root):
    return {p.name.split('-')[0].upper(): p.relative_to(root).as_posix()
            for p in (root / BASE).glob('*.md')}


def build(root=ROOT):
    pool = json.loads((root / 'data/selected-pool/frozen/pool.json').read_text())
    disp = json.loads((root / 'data/selected-pool/frozen/dispositions.json').read_text())
    selected, objects = set(pool['selected_card_ids']), set(pool['dependency_ids'])
    if len(selected) != 745 or len(objects) != 67 or selected & objects:
        raise ValueError('Expected disjoint frozen 745/67 membership')
    if not pool['matrix_review_complete'] or pool['whole_card_support_certified']:
        raise ValueError('Expected reviewed inventory without qualification')
    if set(pool['matrix']) != selected | objects:
        raise ValueError('Matrix membership mismatch')
    paths = ticket_paths(root)
    existing = {}
    for p in sorted((root / BASE).glob('*.md')):
        if not (p.name.startswith('card') or p.name.startswith('veil-')):
            continue
        ids = set(re.findall(UUID, strip_block(p.read_text())))
        ids &= selected
        if len(ids) != 1:
            raise ValueError(f'Owner needs exactly one selected Oracle ID: {p}')
        oid = ids.pop()
        if oid in existing:
            raise ValueError(f'Duplicate Oracle owner: {oid}')
        existing[oid] = p.relative_to(root).as_posix()
    if len(existing) != 33:
        raise ValueError('Expected 32 CARD owners plus Veil')
    identity_paths = {i: existing.get(i, GEN + ('card-' if i in selected else 'object-') + i + '.md')
                      for i in sorted(selected | objects)}
    family_paths = {f: GEN + 'mechanic-' + f + '.md' for f in pool['primitive_catalog']}
    files, edges, nodes = {}, {}, {}

    def link(source, target, label=None):
        return '[' + (label or Path(target).stem) + '](' + os.path.relpath(target, Path(source).parent) + ')'

    def blockers(path, deps):
        deps = list(deps)
        if (root / path).is_file():
            authored = strip_block((root / path).read_text())
            if '## Blocked by' in authored:
                section = authored.split('## Blocked by', 1)[1].split('\n## ', 1)[0]
                deps += [os.path.normpath(str(Path(path).parent / t))
                         for t in re.findall(r'\]\(([^)]+\.md)\)', section)]
        edges[path] = sorted(set(deps))
        return '\n## Blocked by\n\n' + ''.join('- ' + link(path, d) + '\n' for d in edges[path])

    def append(path, section):
        files[path] = strip_block((root / path).read_text()).rstrip() + '\n\n' + START + '\n' + section.rstrip() + '\n' + END + '\n'

    def fence(obj):
        return '\n```json\n' + dump(obj) + '```\n'

    common = [paths[k] for k in ['P01', 'P02A', 'P03']]
    native = paths['R01']
    # Each residual family owns its exact frozen uses, including exceptions and
    # keyword bindings. It reuses runtime owners rather than competing with them.
    for family, catalog in pool['primitive_catalog'].items():
        path = family_paths[family]
        uses = [{'oracle_id': i, 'face': a['face'], 'paragraph_id': a['paragraph_id'],
                 'oracle_text': a['oracle_text'], 'exception_review': a.get('exception_review')}
                for i, r in pool['matrix'].items() for a in r['ability_review']
                if family in a['reviewed_families']]
        dependents = [identity_paths[i] for i, r in pool['matrix'].items() if family in r['reviewed_families']]
        files[path] = (f'# C03 mechanic — {family}\n\nStatus: proposed residual implementation/test work; no runtime ownership transfer.\n\n'
            + catalog['review_notes'] + '\n\nReuse the linked M owners for their bounded sub-primitives. This ticket closes the remaining exact uses; family labels do not establish applicability or passing coverage.\n'
            + '\n## Acceptance criteria\n\n'
            + ''.join('- [ ] ' + t + '.\n' for t in catalog['future_test_obligations'])
            + '- [ ] For each indexed exact clause, disposition applicability, keyword rule bindings and exception notes; preserve parameters, predicates, duration and characteristic dependencies. Textless definitions also require tests.\n'
            + '- [ ] Reuse current machinery and owner work; implement only demonstrated gaps. Publish original-test applicability/dispositions and authored native intermediate state/decision comparisons, legal/illegal choices, both observations and seeded replay.\n'
            + '- [ ] Pin source/build/Oracle/rules/reference revisions and preserve failures/discrepancies in a fresh ticket-local evidence directory. Primitive passes never certify whole cards.\n'
            + blockers(path, [paths['P03'], native] + [paths[x] for x in OWNERS[family]])
            + '\n## Pinned rules and test obligations\n' + fence(catalog)
            + '\nExact clause uses (including individual exception reviews): [backlog.json](../../../docs/coverage/c03/backlog.json), `mechanics.' + family + '.uses`.\n'
            + '\n## Blocks\n\n' + ''.join('- ' + link(path, p) + '\n' for p in sorted(dependents)))
        nodes[path] = {'kind': 'mechanic', **catalog, 'uses': uses, 'identity_dependents': sorted(dependents)}

    adjacency = defaultdict(set)
    for e in pool['closure']['edges']:
        if e['source'] not in identity_paths or e['target'] not in identity_paths:
            raise ValueError('Unresolved semantic edge')
        adjacency[e['source']].add(e['target'])

    def reachable(i):
        seen, todo = set(), list(adjacency[i])
        while todo:
            j = todo.pop()
            if j not in seen:
                seen.add(j)
                todo.extend(adjacency[j] - seen)
        return seen - {i}

    identities = {}
    for i, r in pool['matrix'].items():
        path = identity_paths[i]
        families = [family_paths[x] for x in r['reviewed_families']]
        refs = sorted(reachable(i))
        # Definition tickets implement isolated definitions. The consuming card
        # qualifies the transitive semantic interaction, avoiding meld/self cycles.
        deps = common + families + [native]
        if i in selected:
            deps += [identity_paths[j] for j in refs if j in objects]
        if i in existing:
            # Preserve original blocker graph and authored handoffs byte-for-byte.
            old = strip_block((root / path).read_text())
            section = old.split('## Blocked by', 1)[1].split('\n## ', 1)[0]
            deps += [str((Path(path).parent / x)).replace('\\', '/') for x in re.findall(r'\]\(([^)]+\.md)\)', section)]
        prereqs = []
        for pr in r['ticket_prerequisites']:
            kind, target = pr.split(':', 1)
            if kind == 'primitive':
                prereqs.append(family_paths[target])
            elif kind == 'object':
                prereqs.append(identity_paths[target])
            else:
                raise ValueError(f'Unknown prerequisite {pr}')
        if i in selected:
            deps += prereqs
        deptext = blockers(path, deps)
        identities[i] = {'ticket': path, 'kind': 'card' if i in selected else 'object',
                         'reused_owner': i in existing, 'frozen_matrix': r,
                         'semantic_references': refs, 'mapped_prerequisites': sorted(set(prereqs)),
                         'qualification': 'not_granted'}
        nodes[path] = {'kind': identities[i]['kind'], 'oracle_id': i}
        details = (f'Oracle identity: `{i}`. Definition hash: `{r["oracle_object_hash"]}`.\n\n'
                   + 'Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): '
                   + link(path, DOC + 'backlog.json', 'C03 identity record') + f', key `identities.{i}`.\n\n'
                   + 'Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.\n')
        if i in existing:
            append(path, '## C03 frozen identity and dependency backlinks\n\n' + details + deptext)
        else:
            text = f'# C03 {identities[i]["kind"]} — {r["name"]}\n\nStatus: proposed; implementation and whole-card qualification remain unproven.\n\n'
            text += ('Selected playable identity.\n\n' if i in selected else 'Nonplayable semantic dependency definition; never admit as a deck entry on this ticket.\n\n') + details
            text += '\n## Pinned faces and abilities\n' + fence(r['faces'])
            text += '\n## Existing evidence and missing work\n' + fence({k: r[k] for k in ['implementation', 'bounded_evidence', 'existing_test_bindings', 'missing_implementation_and_tests']})
            text += '\n## Acceptance criteria\n\n'
            text += '- [ ] Audit every exact face/paragraph, keyword rule and exception in the linked row against the active checkpoint; reuse bounded evidence without broadening its scope. Disposition all upstream original cases and remaining interactions.\n'
            text += '- [ ] Implement only demonstrated gaps after shared owners land; cover exact costs/targets/permissions/timing, zone identity, replacements, continuous effects, simultaneous events and generated objects. Explicitly justify nonapplicable cases.\n'
            text += '- [ ] Compare authored and applicable original native intermediate states and decisions; verify ordinary bot/human choices, illegal-choice atomicity, both permitted observations, hidden data and deterministic replay.\n'
            text += '- [ ] Publish fresh ticket-local source/build/rules/Oracle/reference pins, test dispositions, preserved failures and reviewed integration evidence before any promotion. No definition/family test alone grants whole-card qualification.\n'
            if i in objects:
                text += '- [ ] Verify characteristics/lifecycle using admitted test fixtures; producer/back references do not create new playable cards. Consumer tickets own complete linked gameplay qualification.\n'
            files[path] = text + deptext

    # Canonical grouping uses ONLY source-verified ranked observations. Joint
    # witnesses borrow exact variant membership, never secondary label aliases.
    groups = defaultdict(set)
    for o in disp['observations']:
        if o['disposition'] == 'included_source_verified' or (o['variant_id'] in pool['variants'] and o['original_disposition']['exact_selected_membership']):
            groups[o['source_archetype']].add(o['variant_id'])
    if len(groups) != 20 or set().union(*groups.values()) != set(pool['variants']):
        raise ValueError('Ranked-source grouping must cover every selected variant in 20 groups')
    decks = {}
    for n, (name, variants) in enumerate(sorted(groups.items()), 1):
        path = GEN + f'deck-{n:02d}.md'
        ids = sorted({i for v in variants for zone in pool['variants'][v].values() for i in zone})
        decks[name] = {'ticket': path, 'variants': sorted(variants), 'oracle_ids': ids,
                       'qualification': 'not_granted'}
        nodes[path] = {'kind': 'deck'}
        files[path] = (f'# C03 deck qualification — {name}\n\nStatus: proposed. All {len(variants)} frozen exact main/sideboard variants; {len(ids)} playable identities.\n\n'
            + 'Exact variant IDs, quantities and provenance witnesses are bound in ' + link(path, DOC + 'backlog.json', 'backlog.json') + f', `decks.{name}` and `variants`. Publisher aliases do not establish membership.\n'
            + '\n## Acceptance criteria\n\n'
            + '- [ ] Qualify every listed variant with its exact registered sideboard; verify copy/size/legality, companion construction and designation, outside-game restrictions and fail-closed admission. Scope eligibility alone cannot enable play.\n'
            + '- [ ] Publish a simple archetype plan using legal shared decisions, mulligans, priority/combat/stack/trigger choices, sideboard swaps and win/loss handling; prove no unsupported interaction is hidden by policy.\n'
            + '- [ ] Exercise paired starting seats, complete matches and sideboarding against qualified opponents; fixed seeds/worker counts and interruption/resume reproduce complete traces and both permitted observations. Retain all disabled/failing cases and technical incidents.\n'
            + '- [ ] Attach ticket-local pinned builds/sources/Oracle/rules and card/interaction evidence, reviewed native comparisons and explicit whole-deck acceptance; successful seeds alone do not certify a deck.\n'
            + blockers(path, [identity_paths[i] for i in ids] + [paths['P03'], paths['B02'], paths['R01'], paths['Q02']]))

    # Keep Q01's deliberate first-match choice; do not treat coverage counts as qualification.
    representative = list(REPRESENTATIVE_DECKS)
    release_deps = sorted(set(identity_paths.values()) | set(family_paths.values()) | {d['ticket'] for d in decks.values()})
    append(paths['A01'], '## C03 discovered release prerequisites\n\nAll 745 card owners, 67 nonplayable object definitions, eight residual mechanic gates and 20 full-variant deck/plan qualifications block release execution. These are pending prerequisites, never certification.\n' + blockers(paths['A01'], release_deps))
    append(paths['F02'], '## C03 representative qualification prerequisites\n\nRetain Q02 as first-match gate. Interactive Izzet Delver, graveyard Hogaak Tempo, permanent-heavy Eldrazi and combo Doomsday are candidate measurement classes. Each entire frozen archetype qualification blocks final measurement; exact workload/seeds/hardware and numerical gate still require F02 evidence. No performance claim is made.\n' + blockers(paths['F02'], [decks[x]['ticket'] for x in representative] + [paths['A01']]))
    report = ('# C03 frozen selected-card dependency backlog\n\n'
        + '745 playable Oracle identities: 33 existing owners reused by exact ID and 712 new card tickets. 67 nonplayable object tickets, eight residual mechanic tickets, and 20 full-variant deck qualification tickets cover all 1,595 frozen variants. No implementation or qualification promotion.\n\n'
        + '## Readiness and priority\n\n'
        + 'Next matchup remains ' + link(DOC + 'REPORT.md', paths['Q02'], 'Q02 featured Izzet mirror') + '. Q01 preserves its 32-card audit, off-mirror obligations and native gaps. New card counts cannot override that review. Finish its M01–M09/P03 blockers first; prepare high-fan-out residual families in the order below, then qualify the representative graveyard/permanent/combo decks before A01/F02. Family tickets contain exact clause uses and reuse M owners; they are not promises that broad primitives already pass.\n\n'
        + 'Definition-only object tickets avoid semantic self/meld cycles. All 96 original semantic edges, symbolic domains, inline token constructors and exclusions remain separately bound. Consuming card tickets wait for transitive object definitions; complete consumer acceptance still covers their interactions.\n\n'
        + 'Existing CARD/Veil authored content and acceptance remain byte-for-byte outside additive identity/dependency blocks. Q01/M01–M09/P03 and runtime ownership are unchanged. Publication removes no blockers and marks no runtime work ready.\n\n'
        + '## Expansion boundary\n\n'
        + 'The 1,111 unresolved observations remain outside the frozen release subset. The undersized published list remains excluded. Read the pinned dispositions for source-specific membership/platform/corrected-payload prerequisites; no provisional name is silently promoted into this backlog. Resolving evidence requires a new S02 freeze and regenerated closure before release membership changes.\n\n'
        + '## Mechanic fan-out (identity prerequisites, not implementation coverage)\n\n')
    for family in sorted(family_paths, key=lambda f: (-len(nodes[family_paths[f]]['identity_dependents']), f)):
        report += '- ' + link(DOC + 'REPORT.md', family_paths[family], family) + f': {len(nodes[family_paths[family]]["identity_dependents"])} identities.\n'
    report += '\n## Deck qualification gates\n\n'
    for name, deck in decks.items():
        report += '- ' + link(DOC + 'REPORT.md', deck['ticket'], name) + f': {len(deck["variants"])} variants, {len(deck["oracle_ids"])} identities.\n'
    report += '\n## Reproduce\n\n```sh\npython3 tools/generate_c03_backlog.py --output /absolute/fresh-c03-run\npython3 tools/generate_c03_backlog.py --verify\nPYTHONPATH=tools python3 -m unittest test_c03_backlog\n```\n\nThe output is a repo-relative patch tree; review and copy its files into this checkout. Existing run directories are refused, including failed partial runs. Verification compares all generated bytes and additive sections. Native BUILD remains M01-owned. Parent independent review/integration is required.\n'
    files[DOC + 'REPORT.md'] = report
    index = '# Selected release backlog\n\nGenerated from the frozen subset only. All work remains subject to active checkpoint and native/decision/whole-card gates.\n\n'
    for i in sorted(identity_paths, key=lambda i: (i not in selected, pool['matrix'][i]['name'], i)):
        index += '- ' + link(GEN + 'README.md', identity_paths[i], pool['matrix'][i]['name']) + f' — `{i}` ({"playable" if i in selected else "nonplayable object"}).\n'
    index += '\nMechanics and deck gates: ' + link(GEN + 'README.md', DOC + 'REPORT.md', 'C03 report') + '.\n'
    files[GEN + 'README.md'] = index
    append(BASE + 'README.md', '## Frozen selected backlog (C03)\n\n' + link(BASE + 'README.md', GEN + 'README.md', 'Complete 745-card / 67-object index') + ' and ' + link(BASE + 'README.md', DOC + 'REPORT.md', 'dependency and deck priority report') + '. The initial unfrozen-backlog note above is historical; the frozen selected subset now has concrete prerequisites. Expansion candidates remain outside release membership. A01/F02 additive sections are the discovered blocking graph; original table cells describe initial drafting dependencies.\n')
    data = {'schema': 1, 'qualification_granted': False,
            'input_hashes': {p: digest(root / p) for p in ['data/selected-pool/frozen/pool.json', 'data/selected-pool/frozen/dispositions.json', 'docs/coverage/q01/checklist.json']},
            'identities': identities, 'mechanics': {f: nodes[p] for f,p in family_paths.items()},
            'decks': decks, 'variants': pool['variants'], 'semantic_closure': pool['closure'],
            'expansion': {'release_members': False, 'dispositions': 'data/selected-pool/frozen/dispositions.json', 'counts': disp['counts'], 'prerequisite': pool['candidate_expansion_prerequisites']},
            'next_matchup': paths['Q02'], 'representative_decks': representative,
            'blockers': edges}
    files[DOC + 'backlog.json'] = dump(data)
    validate(files, data, root)
    return files, data


def validate(files, data, root=ROOT):
    ids = data['identities']
    if sum(r['kind'] == 'card' for r in ids.values()) != 745 or sum(r['kind'] == 'object' for r in ids.values()) != 67:
        raise ValueError('Incomplete identity coverage')
    if len({r['ticket'] for r in ids.values()}) != 812:
        raise ValueError('Duplicate ticket identity')
    if data['qualification_granted'] or any(r['qualification'] != 'not_granted' for r in ids.values()):
        raise ValueError('False qualification')
    for path, content in files.items():
        for target in re.findall(r'\]\(([^)#]+)(?:#[^)]*)?\)', content):
            if '://' in target:
                continue
            resolved = os.path.normpath(str(Path(path).parent / target))
            if resolved not in files and not (root / resolved).is_file():
                raise ValueError(f'Broken link {path}: {target}')
    pool = json.loads((root / 'data/selected-pool/frozen/pool.json').read_text())
    if set(ids) != set(pool['matrix']):
        raise ValueError('Frozen identity set changed')
    if data['variants'] != pool['variants'] or data['semantic_closure'] != pool['closure']:
        raise ValueError('Frozen variants or semantic closure changed')
    if data['expansion']['release_members']:
        raise ValueError('Expansion falsely promoted')
    if set().union(*(set(d['variants']) for d in data['decks'].values())) != set(pool['variants']):
        raise ValueError('Incomplete deck variant coverage')
    for i, entry in ids.items():
        if entry['frozen_matrix'] != pool['matrix'][i]:
            raise ValueError('Lost exact Oracle/evidence/test obligations: ' + i)
        deps = set(data['blockers'][entry['ticket']])
        expected = {GEN + 'mechanic-' + f + '.md' for f in entry['frozen_matrix']['reviewed_families']}
        if entry['kind'] == 'card':
            expected |= {ids[j]['ticket'] for j in entry['semantic_references'] if ids[j]['kind'] == 'object'}
            expected |= set(entry['mapped_prerequisites'])
        if not expected <= deps:
            raise ValueError('Missing identity mechanic/object blocker: ' + i)
        for owner in ('p01-', 'p02a-', 'p03-', 'r01-'):
            if not any(Path(d).name.startswith(owner) for d in deps):
                raise ValueError('Missing registration/decision/native prerequisite')
    paths = ticket_paths(root)
    if data['next_matchup'] != paths['Q02']:
        raise ValueError('Featured matchup gate changed')
    deck_gates = {paths[key] for key in ('P03', 'B02', 'R01', 'Q02')}
    for deck in data['decks'].values():
        expected_ids = {i for v in deck['variants'] for z in pool['variants'][v].values() for i in z}
        if expected_ids != set(deck['oracle_ids']):
            raise ValueError('Deck identity coverage changed')
        deps = set(data['blockers'][deck['ticket']])
        if not {ids[i]['ticket'] for i in expected_ids} <= deps:
            raise ValueError('Missing deck card blockers')
        if not deck_gates <= deps:
            raise ValueError('Missing deck decision, native, campaign or featured matchup blocker')
    a01 = paths['A01']
    if not ({r['ticket'] for r in ids.values()} | {d['ticket'] for d in data['decks'].values()} |
            {GEN + 'mechanic-' + f + '.md' for f in data['mechanics']}) <= set(data['blockers'][a01]):
        raise ValueError('Missing release blocker')
    if data['representative_decks'] != list(REPRESENTATIVE_DECKS):
        raise ValueError('Representative performance roster changed')
    performance_deps = {data['decks'][name]['ticket'] for name in REPRESENTATIVE_DECKS}
    performance_deps |= {paths[key] for key in ('A01', 'F01', 'Q02')}
    if not performance_deps <= set(data['blockers'][paths['F02']]):
        raise ValueError('Missing release performance blocker')
    graph = dict(data['blockers'])
    # Include existing owners' blocker edges for cycle detection too.
    for p in (root / BASE).glob('*.md'):
        path = p.relative_to(root).as_posix()
        text = strip_block(p.read_text())
        if '## Blocked by' in text:
            section = text.split('## Blocked by', 1)[1].split('\n## ', 1)[0]
            graph[path] = sorted(set(graph.get(path, [])) | {os.path.normpath(str(p.relative_to(root).parent / t)) for t in re.findall(r'\]\(([^)]+\.md)\)', section)})
    active, done = set(), set()
    def visit(p):
        if p in active:
            raise ValueError('Circular blocker: ' + p)
        if p in done:
            return
        active.add(p)
        for q in graph.get(p, []):
            if q not in files and not (root / q).is_file():
                raise ValueError('Missing blocker: ' + q)
            visit(q)
        active.remove(p)
        done.add(p)
    for p in graph:
        visit(p)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--output', type=Path)
    mode.add_argument('--verify', action='store_true')
    args = parser.parse_args()
    if args.output:
        args.output.mkdir(parents=True, exist_ok=False)
    files, data = build()
    if args.verify:
        bad = [p for p,c in files.items() if not (ROOT / p).is_file() or (ROOT / p).read_text() != c]
        extras = set(p.relative_to(ROOT).as_posix() for p in (ROOT / GEN).glob('*.md')) - files.keys()
        if bad or extras:
            raise SystemExit('Generated byte mismatch: ' + ', '.join(bad + sorted(extras)))
    else:
        for path, text in sorted(files.items()):
            target = args.output / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text)
    print(dump({'generated_files': len(files), 'cards': 745, 'objects': 67, 'reused_card_owners': 33,
                'new_cards': 712, 'mechanics': 8, 'deck_gates': len(data['decks']),
                'variants': len(data['variants']), 'qualification_granted': False}).strip())


if __name__ == '__main__':
    main()
