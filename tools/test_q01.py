"""Q01 must fail closed on dropped abilities, evidence, identities and blockers."""
import copy
import re
import unittest
from pathlib import Path
from audit_q01 import ROOT, build, validate


class Q01Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.report = build()

    def test_complete_full_registered_sideboards(self):
        self.assertTrue(validate(self.report))
        self.assertEqual(len(self.report['cards']), 32)
        self.assertEqual(sum(c['registered_copies_per_deck']['main'] for c in self.report['cards']), 60)
        self.assertEqual(sum(c['registered_copies_per_deck']['sideboard'] for c in self.report['cards']), 15)
        self.assertFalse(any(c['qualified'] for c in self.report['cards']))

    def test_reject_loss_of_card_or_oracle_clause(self):
        for kind in ('card', 'clause', 'identity', 'reference', 'rule', 'gaps'):
            r = copy.deepcopy(self.report)
            if kind == 'card': r['cards'].pop()
            elif kind == 'clause': r['cards'][26]['abilities'].pop()
            elif kind == 'identity': r['cards'][0]['oracle_id'] = ''
            elif kind == 'reference': r['cards'][0]['references']['forge'] = None
            elif kind == 'rule': r['cards'][0]['rules_text'] = {}
            else: r['cards'][0]['remaining_interactions'] = []
            with self.subTest(kind=kind), self.assertRaises(AssertionError): validate(r)

    def test_reject_promotion_or_missing_evidence_or_blocker(self):
        for kind in ('card', 'deck', 'missing', 'blocker'):
            r = copy.deepcopy(self.report)
            if kind == 'card': r['cards'][0]['qualified'] = True
            elif kind == 'deck': r['whole_card_or_deck_certified'] = True
            elif kind == 'missing': r['cards'][0]['evidence'][0]['status'] = 'missing'
            else: r['cards'][0]['blockers'].pop()
            with self.subTest(kind=kind), self.assertRaises(AssertionError): validate(r)

    def test_ticket_edges_resolve_and_are_reciprocal(self):
        base = ROOT / 'tickets/parallel-implementation'
        for c in self.report['cards']:
            text = next(base.glob(c['ticket'].lower() + '-*.md')).read_text()
            blockers = text.split('## Blocked by')[1].split('## Q01')[0]
            for mid in c['blockers']:
                target = next(base.glob(mid.lower() + '-*.md'))
                self.assertIn('](' + target.name + ')', blockers)
                if mid not in ('M01', 'M02'): self.assertIn('[' + c['ticket'] + ']', target.read_text())
            for link in re.findall(r'\]\(([^)#]+)(?:#[^)]*)?\)', text):
                self.assertTrue((base / link).exists(), link)

    def test_pinned_rule_meanings(self):
        rows = self.report['cards']
        self.assertIn('Surveil', ' '.join(rows[7]['rules_text']['701.25']))
        self.assertIn('Search', ' '.join(rows[1]['rules_text']['701.23']))
        self.assertIn('Shuffle', ' '.join(rows[1]['rules_text']['701.24']))
        self.assertIn('Destroy', ' '.join(rows[0]['rules_text']['701.8']))
        self.assertIn('Counter', ' '.join(rows[6]['rules_text']['701.6']))
        self.assertIn('Exchange', ' '.join(rows[12]['rules_text']['701.12']))

    def test_no_false_native_reexecution(self):
        r = self.report
        self.assertIsNone(r['cards'][30]['bounded_review'])
        self.assertIn('creature-only', r['cards'][29]['interaction_obligations'])
        self.assertIn('discrepancy', r['cards'][11]['interaction_obligations'])
        self.assertTrue(all('Q01 did not execute' in x['disposition'] for c in r['cards'] for x in c['upstream_candidates']))


if __name__ == '__main__': unittest.main()
