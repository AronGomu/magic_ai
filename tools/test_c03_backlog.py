"""Offline publication invariants and adversarial dependency mutations."""
from copy import deepcopy
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

import generate_c03_backlog as c03


class BacklogTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.files, cls.data = c03.build()

    def test_full_frozen_identity_coverage_and_exact_owner_reuse(self):
        ids = self.data['identities']
        self.assertEqual(len(ids), 812)
        self.assertEqual(sum(x['reused_owner'] for x in ids.values()), 33)
        self.assertEqual(ids['002965be-a36f-4a09-9ce0-c6535bca1703']['ticket'], c03.BASE + 'veil-implement-and-qualify-veil-of-summer.md')
        self.assertEqual(sum(p.startswith(c03.GEN + 'card-') for p in self.files), 712)
        self.assertEqual(sum(p.startswith(c03.GEN + 'object-') for p in self.files), 67)

    def test_exact_rows_include_faces_exceptions_and_test_evidence(self):
        pool = json.loads((c03.ROOT / 'data/selected-pool/frozen/pool.json').read_text())
        for i, row in pool['matrix'].items():
            self.assertEqual(self.data['identities'][i]['frozen_matrix'], row)
        self.assertEqual(self.data['semantic_closure'], pool['closure'])
        self.assertEqual(len(self.data['semantic_closure']['edges']), 96)

    def test_authored_sections_are_preserved_and_owners_unchanged(self):
        for p, content in self.files.items():
            if c03.START in content:
                self.assertEqual(c03.strip_block(content), c03.strip_block((c03.ROOT / p).read_text()))
        for prefix in ('q01-', 'm01-', 'm02-', 'm03-', 'm04-', 'm05-', 'm06-', 'm07-', 'm08-', 'm09-', 'p03-'):
            self.assertFalse(any(Path(p).name.startswith(prefix) for p in self.files))

    def test_no_card_or_expansion_promotion(self):
        self.assertFalse(self.data['qualification_granted'])
        self.assertFalse(self.data['expansion']['release_members'])
        self.assertEqual(self.data['expansion']['counts']['unresolved_outside_selected_subset'], 1111)
        self.assertEqual(len(self.data['decks']), 20)
        c03.validate(self.files, self.data)

    def mutate(self, fn):
        data = deepcopy(self.data)
        fn(data)
        with self.assertRaises(ValueError):
            c03.validate(self.files, data)

    def test_missing_identity_fails(self):
        self.mutate(lambda d: d['identities'].pop(next(iter(d['identities']))))

    def test_duplicate_owner_fails(self):
        def change(d):
            rows = list(d['identities'].values())
            rows[1]['ticket'] = rows[0]['ticket']
        self.mutate(change)

    def test_lost_exact_clause_evidence_fails(self):
        self.mutate(lambda d: next(iter(d['identities'].values()))['frozen_matrix']['ability_review'].clear())

    def test_missing_mechanic_object_decision_native_and_release_edges_fail(self):
        ids = self.data['identities']
        for prefix in ('mechanic-', 'object-', 'p03-', 'r01-'):
            with self.subTest(prefix=prefix):
                def change(d):
                    for entry in d['identities'].values():
                        deps = d['blockers'][entry['ticket']]
                        if entry['kind'] == 'card' and any(Path(p).name.startswith(prefix) for p in deps):
                            deps[:] = [p for p in deps if not Path(p).name.startswith(prefix)]
                            return
                    self.fail('No edge to mutate')
                self.mutate(change)
        self.mutate(lambda d: d['blockers'][next(p for p in d['blockers'] if Path(p).name.startswith('a01-'))].clear())

    def test_missing_deck_and_performance_blockers_fail(self):
        paths = c03.ticket_paths(c03.ROOT)
        deck = self.data['decks']['Izzet Delver']['ticket']
        for key in ('P03', 'B02', 'R01', 'Q02'):
            with self.subTest(gate=key):
                self.mutate(lambda d: d['blockers'][deck].remove(paths[key]))
        self.mutate(lambda d: d.update(next_matchup=paths['R02']))
        self.mutate(lambda d: d['representative_decks'].remove('Doomsday'))
        performance = paths['F02']
        for prerequisite in (deck, paths['A01'], paths['F01'], paths['Q02']):
            with self.subTest(gate=prerequisite):
                self.mutate(lambda d: d['blockers'][performance].remove(prerequisite))

    def test_variant_omission_and_changed_semantic_graph_fail(self):
        self.mutate(lambda d: next(iter(d['decks'].values()))['variants'].clear())
        self.mutate(lambda d: d['semantic_closure']['edges'].pop())

    def test_false_qualification_and_candidate_promotion_fail(self):
        self.mutate(lambda d: d.update(qualification_granted=True))
        self.mutate(lambda d: d['expansion'].update(release_members=True))

    def test_broken_links_and_cycles_fail(self):
        files = dict(self.files)
        files[c03.GEN + 'README.md'] += '\n[bad](absent.md)\n'
        with self.assertRaisesRegex(ValueError, 'Broken link'):
            c03.validate(files, self.data)
        def change(d):
            p = next(iter(d['blockers']))
            d['blockers'][p].append(p)
        self.mutate(change)

    def test_determinism_and_output_overwrite_refusal(self):
        again, _ = c03.build()
        self.assertEqual(self.files, again)
        with tempfile.TemporaryDirectory() as temp:
            output = Path(temp) / 'fresh'
            cmd = [sys.executable, str(c03.ROOT / 'tools/generate_c03_backlog.py'), '--output', str(output)]
            result = subprocess.run(cmd, capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            result = subprocess.run(cmd, capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn('FileExistsError', result.stderr)
            self.assertEqual((output / c03.DOC / 'backlog.json').read_text(), self.files[c03.DOC + 'backlog.json'])


if __name__ == '__main__':
    unittest.main()
