#!/usr/bin/env python3
"""Freeze reviewed selected scope independently of downstream card qualification.

The explicit review manifest acknowledges exact inspected Oracle paragraphs;
classification suggestions alone cannot produce a reviewed freeze.
"""
import argparse
from collections import Counter, defaultdict
import hashlib
import json
from pathlib import Path
import re

from build_selected_pool import encoded, assess_list, ROOT
from build_oracle_catalog import name_key, read_cards
from selected_pool_sources import HistoricalSources, current_audit, is_source

BASE = 'data/selected-pool/recovered-proposal/pool.json'
INVENTORY = 'data/corpus/s01-reconciliation/inventory.json'
REVIEW = 'data/selected-pool/review/review-manifest.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def membership(base, inventory):
    direct = set(base['observed_scope_review']['eligible_variants'])
    membership_witnesses = defaultdict(list)
    platform_witnesses = defaultdict(list)
    for c, r in zip(inventory['candidates'], base['observed_scope_review']['observations']):
        if c['disposition']['exact_selected_membership']:
            membership_witnesses[c['variant_id']].append(c['source'])
        if (c['platform'] in ('Paper', 'MTGO') and r['legality'] == 'legal_in_reviewed_window'
                and not set(r['reasons']) & {'published_size_anomaly', 'event_outside_declared_window'}):
            platform_witnesses[c['variant_id']].append(c['source'])
    eligible = set(membership_witnesses) & set(platform_witnesses)
    witnesses = platform_witnesses
    rows = []
    for c, r in zip(inventory['candidates'], base['observed_scope_review']['observations']):
        if c['source'] != r['source'] or c['variant_id'] != r['variant_id']:
            raise ValueError('Inventory/review observation mismatch')
        variant = c['variant_id']
        if 'published_size_anomaly' in r['reasons']:
            status, reason = 'excluded_invalid_published_size', '57-card published main deck violates Legacy minimum 60; retain exact payload, never invent missing cards'
            prerequisite = 'Publisher/original-event corrected full deck with provenance, then revalidate size, membership, platform and legality'
        elif r['status'] == 'eligible_observed':
            status, reason = 'included_source_verified', 'Exact captured top20 source-ID membership, in-window event, paper/MTGO and reviewed event legality'
            prerequisite = None
        elif variant in eligible and c['source'] in platform_witnesses[variant] and variant not in direct:
            status, reason = 'included_joint_evidence', 'Exact full variant has a ranked-source membership witness plus this in-window platform/legal/size witness; no same-event or secondary source-taxonomy assertion'
            prerequisite = None
        elif variant in eligible:
            status, reason = 'included_variant_corroboration', 'Exact normalized main AND sideboard equals an included source-verified variant; does not prove this observation taxonomy/event/platform'
            prerequisite = 'No pool expansion; resolve this observation provenance before using its event/platform as independent evidence'
        else:
            status, reason = 'unresolved_outside_selected_subset', 'No eligible source-verified witness for this exact variant; publisher labels/content signatures do not establish ranked source-ID membership or missing platform'
            prerequisite = ('Exact ranked-source membership/crosswalk and paper/MTGO evidence, or an eligible exact-variant witness; revalidate legality/size and regenerate pool/matrix/dependency closure')
        rows.append({'source': c['source'], 'dataset': c['dataset'], 'variant_id': variant,
                     'disposition': status, 'reviewed_reason': reason, 'expansion_prerequisite': prerequisite,
                     'observed_event': c['provenance']['event'], 'event_date': c['provenance']['event_date'],
                     'event_source': c['provenance'].get('event_source'), 'original_source': c['provenance'].get('original_source'),
                     'platform': c['platform'], 'source_archetype': c['provenance']['source_archetype'],
                     'source_sha256': c['provenance']['source_sha256'],
                     'original_disposition': c['disposition'], 's02_review_reasons': r['reasons'],
                     'included_variant_witnesses': sorted(witnesses.get(variant, [])),
                     'top20_membership_witnesses': sorted(membership_witnesses.get(variant, [])),
                     'event_legality': r['legality'], 'legality_issues': r['legality_issues']})
    groups = defaultdict(list)
    for row in rows:
        if row['platform'] == 'Unverified':
            groups[row['event_source']].append(row)
    platform_review = [{'event_source': event, 'original_sources': sorted({r['original_source'] for r in rs if r['original_source']}),
                       'event_title': rs[0]['observed_event'], 'observations': [r['source'] for r in rs],
                       'disposition': 'platform_not_established_by_captured_provenance',
                       'reason': 'Publisher event title and multi-platform original-event URL alone do not prove paper/MTGO; no format conversion from venue-like names or unknown into Paper',
                       'needed': 'Captured original organizer platform/venue/entry instructions explicitly identifying physical cards or MTGO'}
                      for event, rs in sorted(groups.items())]
    return {'contract': {
                'source': 'docs/GRILL_2026_11_14_rust_mtg/ANSWERS.md',
                'exact_quotes': ['Card scope: top 20 archetypes, all observed variants; union of main decks and sideboards.',
                                 'all observed variants in a declared dataset',
                                 'An observed card corpus is bounded by its named source and access coverage, not every event worldwide.'],
                'interpretation': 'Every eligible observed selected variant enters. Unproven secondary candidates are retained as expansion candidates, not asserted selected and not silently deleted. Parent accepted declared observed-corpus interpretation; no per-list ranking-fetch-time proof required.'},
            'selected_variants': sorted(eligible), 'observations': rows,
            'platform_event_reviews': platform_review,
            'counts': dict(sorted(Counter(r['disposition'] for r in rows).items())),
            'complete_for_declared_inclusion_policy': True,
            'all_candidates_included': False, 'all_worldwide_variants_claimed': False}


def selected_objects(base, variants, root=ROOT):
    roots = {i for v in variants for zone in base['variants'][v].values() for i in zone}
    reachable = set(roots)
    while True:
        new = reachable | {r['target'] for r in base['dependencies']['edges'] if r['source'] in reachable}
        if new == reachable:
            break
        reachable = new
    expected = {i: (base['cards'].get(i) or base['dependency_objects'][i])['oracle_object_hash'] for i in reachable}
    full, origins = {}, {}
    def consider(c, source):
        i = c.get('oracle_id', c.get('id'))
        if i in expected and sha(encoded(c)) == expected[i]:
            full[i] = c
            origins[i] = source
    catalog = json.loads((root / 'data/oracle/bulk-catalog.json').read_bytes())
    for c in catalog['objects'].values():
        consider(c, 'data/oracle/bulk-catalog.json')
    for c in read_cards(root / 'data/oracle/oracle-cards-20261114220204.jsonl.gz'):
        consider(c, 'data/oracle/oracle-cards-20261114220204.jsonl.gz')
    # Additional raw captured definitions, not the reduced v2 reference display,
    # supply token P/T/colors and all face characteristics.
    for directory in ('data/selected-pool/recovery/references-complete', 'data/oracle/responses'):
        if len(full) == len(reachable):
            break
        for path in sorted((root / directory).glob('*.json')):
            c = json.loads(path.read_bytes())
            if isinstance(c, dict) and c.get('object') == 'card':
                consider(c, str(path.relative_to(root)))
    if set(full) != reachable:
        raise ValueError('Exact full Oracle definitions not recovered: ' + str(sorted(reachable - set(full))))
    objects = {}
    for i in sorted(reachable):
        r = base['cards'].get(i) or base['dependency_objects'][i]
        oracle = r.get('oracle_evidence') or r['oracle']
        c = full[i]
        fields = ('name', 'layout', 'type_line', 'mana_cost', 'mana_value', 'cmc', 'colors', 'color_indicator', 'color_identity',
                  'oracle_text', 'keywords', 'power', 'toughness', 'loyalty', 'defense', 'hand_modifier', 'life_modifier')
        definition = {key: c[key] for key in fields if key in c}
        faces = [{key: face[key] for key in fields if key in face} for face in c.get('card_faces') or [c]]
        objects[i] = {'name': r['name'], 'type_line': oracle.get('type_line') or ' // '.join(f.get('type_line', '') for f in faces),
                      'faces': faces, 'keywords': oracle.get('keywords') or [], 'deck_selected': i in roots,
                      'oracle_object_hash': r['oracle_object_hash'], 'oracle_definition': definition,
                      'oracle_source_binding': {'path': origins[i], 'file_sha256': base['input_hashes'][origins[i]],
                                                'object_sha256': r['oracle_object_hash'], 'uri': c.get('uri')}}
    return roots, objects


def paragraphs(objects):
    lines = defaultdict(list)
    for i, o in sorted(objects.items()):
        for n, face in enumerate(o['faces']):
            for line in (face.get('oracle_text') or '').splitlines():
                if not line.strip():
                    continue
                text = line.replace(o['name'], 'SELF').replace(face.get('name', o['name']), 'SELF')
                lines[text].append({'oracle_id': i, 'name': o['name'], 'face': n, 'exact': line})
    return [{'paragraph_id': sha(text.encode()), 'inspection_text': text, 'uses': uses}
            for text, uses in sorted(lines.items())]


def verify_review(packet, review, roots, objects):
    if review['packet_sha256'] != sha(encoded(packet)):
        raise ValueError('Oracle review packet changed; explicit rereview required')
    if review['selected_ids'] != sorted(roots) or review['dependency_ids'] != sorted(set(objects) - roots):
        raise ValueError('Reviewed scope identity mismatch')
    if review['definition_hashes'] != {i: sha(encoded([o['oracle_definition'], o['faces']])) for i, o in objects.items()}:
        raise ValueError('Oracle characteristics changed; explicit rereview required')
    expected = {p['paragraph_id'] for p in packet}
    actual = {p for group in review['families'].values() for p in group['paragraph_ids']}
    if expected != actual or not review['inspected_actual_oracle_text']:
        raise ValueError('Explicit paragraph family review incomplete')
    if any(not g['review_notes'] or not g['rules'] or not g['future_test_obligations'] for g in review['families'].values()):
        raise ValueError('Family lacks substantive mechanic/rules/test review')
    if set(review['exceptions']) - expected:
        raise ValueError('Exception outside reviewed Oracle text')


def rule_bindings(rules, refs):
    result = {}
    for ref in sorted(set(refs)):
        # Bind complete numbered sections; explicit subsection refs bind matching
        # paragraphs. Never rely on unpinned live rule numbering.
        pattern = r'^' + re.escape(ref) + r'(?:\.|[a-z]| )'
        lines = [line for line in rules.splitlines() if re.match(pattern, line)]
        if not lines:
            raise ValueError('No pinned rules for ' + ref)
        result[ref] = {'sha256': sha('\n'.join(lines).encode()), 'paragraphs': len(lines), 'source': RULES}
    return result


def validate_scope_deck(cards, frozen):
    resolved, errors = {}, set()
    for zone, entries in cards.items():
        if zone not in ('main', 'sideboard'):
            errors.add('unknown_zone')
        resolved[zone] = {}
        for name, count in entries.items():
            if type(count) is not int or count <= 0:
                errors.add('invalid_quantity')
                continue
            i = frozen['name_resolution'].get(name_key(name))
            if i is None:
                errors.add('unknown_identity')
                continue
            resolved[zone][i] = resolved[zone].get(i, 0) + count
            if i not in frozen['selected_card_ids']:
                errors.add('outside_selected_pool')
    if sum(resolved.get('main', {}).values()) < 60:
        errors.add('main_under_60')
    if sum(resolved.get('sideboard', {}).values()) > 15:
        errors.add('sideboard_over_15')
    if any(i in frozen.get('banned_named_identities', []) for entries in resolved.values() for i in entries):
        errors.add('illegal_legacy_named_ban')
    total = Counter()
    for zone in resolved.values():
        total.update(zone)
    for i, count in total.items():
        if i in frozen['matrix'] and count > 4 and not frozen['matrix'][i]['deck_limit_exception']:
            errors.add('copy_limit_exceeded')
    # This helper checks the bounded dataset's card/quantity scope only. Complete
    # construction/companion and engine qualification stay separate and closed.
    return {'resolved': resolved, 'scope_accepted': not errors, 'scope_errors': sorted(errors),
            'play_accepted': False, 'play_errors': ['unsupported_or_unqualified', 'whole_card_and_deck_qualification_pending_A01']}


def ability_kind(text, obj, face_index):
    face = obj['faces'][face_index]
    type_line = face.get('type_line', obj['type_line'])
    if re.match(r'^(?:I|V|X)+(?:, (?:I|V|X)+)* —', text):
        return 'saga_chapter_trigger'
    if type_line.startswith('Dungeon') and ' — ' in text:
        return 'dungeon_room_trigger'
    if re.match(r'^(?:When |Whenever |At (?:the beginning|end)|.*? — (?:When |Whenever |At the beginning))', text):
        return 'triggered'
    if re.match(r'^(?:[+−-]?\d+|[−-]X|\{[^}]+\}.*|Sacrifice .*|Discard .*|Pay .*|Return .*|Remove .*|Tap .*|Exile .*):', text):
        return 'activated_or_loyalty'
    if text.startswith('As an additional cost') or 'rather than pay' in text:
        return 'additional_or_alternative_cost_permission'
    if any(re.match(r'^' + re.escape(k) + r'(?=\b| )', text, re.I) for k in obj['keywords']):
        return 'keyword_ability_expansion_bound_to_rules'
    if ' would ' in text or re.match(r'^As (?:this|an? |SELF)', text):
        return 'replacement_or_entry_choice'
    if 'Instant' in type_line or 'Sorcery' in type_line:
        return 'spell_resolution_instruction'
    if type_line == 'Card' or text.startswith('('):
        return 'rules_helper_or_reminder_text'
    return 'static_or_continuous_effect'


def build(root=ROOT):
    inputs = {}
    historical = HistoricalSources(root)

    def raw(path):
        # These hashes identify the reviewed freeze's inputs, not this newer
        # regenerator or current runtime. Both identities have separate audits.
        value = (historical.read('freeze', path) if is_source(path)
                 else (root / path).read_bytes())
        if sha(value) != historical.freeze['input_hashes'][path]:
            raise ValueError('Reviewed freeze input changed: ' + path)
        inputs[path] = sha(value)
        return value

    base = json.loads(raw(BASE))
    inventory = json.loads(raw(INVENTORY))
    review = json.loads(raw(REVIEW))
    rules = raw(RULES).decode('utf-8-sig')
    raw('docs/GRILL_2026_11_14_rust_mtg/ANSWERS.md')
    raw('tools/freeze_selected_pool.py')
    raw('tools/test_selected_pool_freeze.py')
    raw('docs/s02-selected-pool/FAMILY_REVIEW.md')
    # Verify all historical source bytes, including unchanged files, from the
    # original committed snapshots. Corpus/rules/acquisition hashes still bind
    # their live immutable source files and fail on changes or missing inputs.
    recovery_context = historical.manifest['contexts']['recovery']
    if inputs[BASE] != recovery_context['evidence_sha256']:
        raise ValueError('Historical recovery evidence changed')
    historical.verify('recovery', base['input_hashes'])
    historical.verify('freeze', historical.freeze['input_hashes'])
    for p, expected in base['input_hashes'].items():
        value = (historical.read('recovery', p, expected) if is_source(p)
                 else (root / p).read_bytes())
        if sha(value) != expected:
            raise ValueError('Recovery source changed: ' + p)
    # Resolve the global exact-name namespace before face aliases. A prepared
    # Ancestral Recall face must not turn a banned standalone Ancestral Recall
    # deck entry into its legal parent identity.
    bulk = 'data/oracle/oracle-cards-20261114220204.jsonl.gz'
    raw(bulk)
    whole_names = defaultdict(set)
    dungeons = {}
    for card in read_cards(root / bulk):
        if card.get('layout') != 'art_series':
            whole_names[name_key(card['name'])].add(card.get('oracle_id', card['id']))
        if card.get('type_line', '').split(' // ')[0].startswith('Dungeon'):
            dungeons[card.get('oracle_id', card['id'])] = card['name']
    names = dict(base['name_resolution'])
    for name, ids in whole_names.items():
        if len(ids) == 1:
            names[name] = next(iter(ids))
        elif names.get(name) not in ids:
            names.pop(name, None)  # ambiguous without an existing pinned override
    source_base = 'data/selected-pool/review/sources/'
    source_receipts = json.loads(raw(source_base + 'manifest.json'))
    for receipt in source_receipts:
        if receipt['status'] != 200 or sha(raw(source_base + receipt['path'])) != receipt['sha256']:
            raise ValueError('Semantic exception primary evidence failed integrity')
    if dungeons != review['dungeon_inventory']:
        raise ValueError('Dungeon domain changed; explicit exception review required')
    decisions = membership(base, inventory)
    roots, objects = selected_objects(base, decisions['selected_variants'], root)
    packet = paragraphs(objects)
    verify_review(packet, review, roots, objects)
    if raw('data/selected-pool/review/oracle-inspection-packet.json') != encoded(packet):
        raise ValueError('Saved inspected Oracle packet differs')
    family_for = defaultdict(list)
    for key, family in review['families'].items():
        for pid in family['paragraph_ids']:
            family_for[pid].append(key)
    by_card = defaultdict(list)
    for paragraph in packet:
        for use in paragraph['uses']:
            text = use['exact']
            kind = ability_kind(text, objects[use['oracle_id']], use['face'])
            by_card[use['oracle_id']].append({
                'face': use['face'], 'oracle_text': text, 'paragraph_id': paragraph['paragraph_id'],
                'ability_kind': kind,
                'quoted_nested_effects': re.findall(r'["“]([^"”]+)["”]', text),
                'reviewed_families': sorted(family_for[paragraph['paragraph_id']]),
                'exception_review': review['exceptions'].get(paragraph['paragraph_id']),
                'review_status': 'reviewed_inventory_not_qualification'})
    bindings = rule_bindings(rules, [r for g in review['families'].values() for r in g['rules']])
    keyword_headings = [(m.group(1), m.group(2)) for m in re.finditer(r'^(70[12]\.\d+)\. ([^\r\n]+)$', rules, re.MULTILINE)]
    matrix = {}
    for i, obj in objects.items():
        prior = base['cards'].get(i, {})
        families = sorted({f for row in by_card[i] for f in row['reviewed_families']})
        # Vanilla/basic-land/marker entries still receive an explicit definition
        # review; their type/subtype/rules imply behavior even with no Oracle text.
        if not families:
            families = ['definitions-and-characteristics']
        matrix[i] = {'oracle_id': i, **obj, 'ability_review': by_card[i], 'reviewed_families': families,
                     'rules': {r: bindings[r] for f in families for r in review['families'][f]['rules']},
                     'definition_review': 'reviewed exact Oracle/type/face definition; empty text is not missing metadata',
                     'keyword_rule_bindings': {k: {
                         'headings': [{'rule': ref, 'title': title, 'binding': rule_bindings(rules, [ref])[ref]}
                                      for ref, title in keyword_headings if k.casefold() in [title.casefold()] + title.casefold().split(' and ')],
                         'fallback': 'Exact Oracle text and reviewed family primitives; source ability-word labels do not define separate rules'}
                                              for k in obj['keywords']},
                     'source_list_usage': sorted(v for v in decisions['selected_variants'] if any(i in z for z in base['variants'][v].values())),
                     'event_legality_statuses': prior.get('event_legality_statuses'),
                     'release_evidence': prior.get('release_evidence'),
                     'matrix_review_complete': True, 'implementation': prior.get('implementation', 'required_definition_not_implemented_or_audited'),
                     'bounded_evidence': {k: prior.get(k) for k in ('mechanic_review', 'mechanics', 'tests', 'validation', 'remaining_interactions')},
                     'existing_test_bindings': {p: base['test_evidence_bindings'][p] for p in prior.get('tests', [])},
                     'missing_implementation_and_tests': {
                         'status': 'downstream C03/A01 work, not an S02 freeze blocker',
                         'per_ability_tests': [{'paragraph_id': row['paragraph_id'], 'families': row['reviewed_families'],
                                               'requirement': 'Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient'}
                                              for row in by_card[i]],
                         'whole_card_qualification': 'not established; all abilities and integration require downstream validation'},
                     'ticket_prerequisites': sorted({'primitive:' + f for f in families} | {'object:' + e['target'] for e in base['dependencies']['edges'] if e['source'] == i}),
                     'deck_limit_exception': 'Basic' in obj['type_line'].split() or any('A deck can have' in row['oracle_text'] for row in by_card[i]),
                     'whole_card_support_certified': False}
    edges = [e for e in base['dependencies']['edges'] if e['source'] in objects]
    if any(e['target'] not in objects for e in edges):
        raise ValueError('Selected dependency closure not closed')
    closure = {'review_complete': True, 'status': 'closed_definitions_and_symbolic_domains_not_engine_qualification',
               'edges': edges,
               'generated_inline': [d for d in base['dependencies']['inline_object_descriptors'] if d['source'] in objects],
               'faces': [f for f in base['dependencies']['faces'] if f['source'] in objects],
               'rules_defined_objects': [r for r in base['dependencies']['rule_defined_dependencies'] if any(s in objects for s in r['sources'])],
               'dungeon_inventory_dispositions': review['dungeon_dispositions'],
               'symbolic_domains': review['symbolic_domains'],
               'missing_definitions': [], 'unreviewed_selected_identities': [],
               'metadata_links_not_playable': [r for r in base['dependencies']['metadata_links_not_followed'] if r['source'] in objects]}
    frozen = {'schema': 1, 'status': 'frozen_for_C03_inventory_parent_review_pending',
              'selected_card_ids': sorted(roots), 'dependency_ids': sorted(set(objects) - roots),
              'variants': {v: base['variants'][v] for v in decisions['selected_variants']},
              'name_resolution': names, 'banned_named_identities': sorted({i for n in base['dated_legality_ledger']['named_bans'] for i in whole_names.get(name_key(n), [])}), 'matrix': matrix, 'closure': closure,
              'primitive_catalog': {key: {k: value for k, value in family.items() if k != 'paragraph_ids'}
                                    for key, family in review['families'].items()},
              'reference_revisions': base['reference_revisions'], 'rules_source_hash': inputs[RULES],
              'input_hashes': inputs, 'scope_review_complete': True, 'matrix_review_complete': True,
              's02_implementation_blockers': [], 'whole_card_support_certified': False,
              'downstream_qualification_required': True, 'parent_acceptance': 'pending',
              'conservative_envelope': BASE, 'complete_all_eligible_observed_variants': True,
              'candidate_expansion_prerequisites': 'See dispositions.json; unresolved outside the selected subset are retained, not release members'}
    # Do not make pending implementation a circular prerequisite of scope freeze.
    admission = {}
    for variant, cards in frozen['variants'].items():
        named = {z: {matrix[i]['name']: n for i, n in entries.items()} for z, entries in cards.items()}
        row = validate_scope_deck(named, frozen)
        if row['resolved'] != cards or not row['scope_accepted']:
            raise ValueError('Qualifying list failed exact scope admission: ' + variant)
        admission[variant] = row
    summary = {'selected_cards': len(roots), 'dependency_objects': len(objects) - len(roots),
               'selected_variants': len(frozen['variants']), 'reviewed_matrix_rows': len(matrix),
               'reviewed_paragraphs': len(packet), 'scope_dispositions': decisions['counts'],
               'dependency_edges': len(edges), 'faces': len(closure['faces']),
               's02_implementation_blockers': [], 'parent_acceptance': 'pending', 'qualified_for_play': False}
    report = '# S02 concrete selected pool\n\n' + '\n'.join(f'- {k}: {v}' for k, v in summary.items())
    report += '\n\nPool/matrix review is complete for the declared selected subset. Missing implementation and qualification are downstream C03/A01 work. All candidates and earlier evidence remain preserved.\n'
    return {'pool.json': encoded(frozen), 'dispositions.json': encoded(decisions),
            'reviewed-oracle-paragraphs.json': encoded(packet), 'admission.json': encoded(admission),
            'summary.json': encoded(summary), 'REPORT.md': report.encode()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--output', type=Path)
    mode.add_argument('--verify', type=Path)
    parser.add_argument('--audit-current', type=Path, help='Write a separate fresh current-runtime/source-drift receipt')
    parser.add_argument('--strict-current', action='store_true', help='Reject runtime drift in addition to historical verification')
    args = parser.parse_args()
    result = build()
    if args.audit_current or args.strict_current:
        audit = current_audit(ROOT, json.loads((ROOT / BASE).read_bytes()))
        if args.audit_current:
            with args.audit_current.open('xb') as stream:
                stream.write(encoded(audit))
        if args.strict_current and (audit['runtime_drift'] or any(p.endswith('.rs') for p in audit['current_additional_sources'])):
            raise SystemExit('Current runtime differs from historical recovery sources: ' + str(len(audit['runtime_drift'])) + ' paths')
    if args.verify:
        for name, value in result.items():
            if (args.verify / name).read_bytes() != value:
                raise SystemExit('Frozen output differs: ' + name)
        print('Verified reviewed selected-pool freeze; parent acceptance pending')
    else:
        args.output.mkdir(parents=True, exist_ok=False)
        for name, value in result.items():
            (args.output / name).write_bytes(value)
        print(result['summary.json'].decode())


if __name__ == '__main__':
    main()
