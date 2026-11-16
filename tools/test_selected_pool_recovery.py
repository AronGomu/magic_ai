import hashlib
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import Mock, patch

from recover_selected_pool import Capture, HEADERS, printing_identity
from selected_pool_review import (release_evidence, event_legality, scope_review, ban_ledger,
                                 announcement_section, semantic_review, verify_printing_pages, apply_mtgo_release)


class Acquisition(unittest.TestCase):
    def test_offline_pagination_requires_every_returned_page(self):
        from urllib.parse import urlencode
        query = 'https://api.scryfall.com/cards/search?' + urlencode({
            'q': 'oracleid:a', 'order': 'released', 'dir': 'asc', 'unique': 'prints', 'include_extras': 'true'})
        pages = {'one': json.dumps({'object': 'list', 'data': [{'oracle_id': 'a', 'released_at': '2000-01-01', 'games': ['paper']}], 'has_more': True, 'next_page': 'next'}).encode(),
                 'two': json.dumps({'object': 'list', 'data': [], 'has_more': False}).encode()}
        receipts = [{'url': query, 'path': 'one'}, {'url': 'next', 'path': 'two'}]
        expected = {'a': {'paper': '2000-01-01', 'mtgo': None}}
        self.assertTrue(verify_printing_pages(receipts, pages.__getitem__, ['a'], expected)['complete_returned_pagination'])
        with self.assertRaises(ValueError):
            verify_printing_pages(receipts[:1], pages.__getitem__, ['a'], expected)

    def test_identified_headers_and_exact_uuid(self):
        with tempfile.TemporaryDirectory() as tmp:
            c = Capture(Path(tmp) / 'fresh')
            self.assertEqual(c.session.headers['User-Agent'], HEADERS['User-Agent'])
            self.assertNotIn('python-requests', c.session.headers['User-Agent'])
            self.assertEqual(c.session.headers['Accept'], 'application/json')
            response = Mock(status_code=200, content=b'{"object":"card","id":"exact"}', url='https://api.scryfall.com/cards/exact')
            response.json.return_value = {'object': 'card', 'id': 'exact'}
            c.session.get = Mock(return_value=response)
            with patch('recover_selected_pool.time.sleep'):
                self.assertEqual(c.get(response.url)['id'], 'exact')
            self.assertEqual(c.rows[0]['sha256'], hashlib.sha256(response.content).hexdigest())

    def test_returned_pagination_followed_not_guessed(self):
        c = object.__new__(Capture)
        c.get = Mock(side_effect=[{'object': 'list', 'data': [1], 'has_more': True, 'next_page': 'returned-page'},
                                  {'object': 'list', 'data': [2], 'has_more': False}])
        self.assertEqual(list(c.pages('first')), [1, 2])
        self.assertEqual(c.get.call_args_list[1].args, ('returned-page',))

    def test_missing_next_page_and_cycle_fail_closed(self):
        c = object.__new__(Capture)
        for page in [{'object': 'list', 'data': [], 'has_more': True},
                     {'object': 'list', 'data': [], 'has_more': True, 'next_page': 'first'}]:
            c.get = Mock(return_value=page)
            with self.assertRaises(ValueError):
                list(c.pages('first'))

    def test_http400_body_retained_and_not_cached_as_card(self):
        with tempfile.TemporaryDirectory() as tmp:
            c = Capture(Path(tmp) / 'fresh')
            r = Mock(status_code=400, content=b'{"rule":"generic_user_agent"}', url='https://api.scryfall.com/cards/exact')
            r.json.return_value = {'rule': 'generic_user_agent'}
            c.session.get = Mock(return_value=r)
            with patch('recover_selected_pool.time.sleep'), self.assertRaises(RuntimeError):
                c.get(r.url)
            self.assertEqual((c.output / c.rows[0]['path']).read_bytes(), r.content)
            self.assertFalse(c.cache)

    def test_reversible_faces_require_single_exact_identity(self):
        self.assertEqual(printing_identity({'card_faces': [{'oracle_id': 'a'}, {'oracle_id': 'a'}]}), 'a')
        self.assertIsNone(printing_identity({'card_faces': [{'oracle_id': 'a'}, {'oracle_id': 'b'}]}))
        self.assertIsNone(printing_identity({'layout': 'art_series'}))

    def test_reuse_checks_raw_hash(self):
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp)
            (p / 'body').write_text('tampered')
            (p / 'manifest.json').write_text(json.dumps([{'path': 'body', 'sha256': 'wrong', 'status': 200}]))
            with self.assertRaises(ValueError):
                Capture(p / 'fresh', p)


class Review(unittest.TestCase):
    def test_identity_first_platform_release_not_selected_reprint_date(self):
        c = {'oracle_id': 'a', 'id': 'new', 'games': ['paper'], 'released_at': '2027-04-09'}
        old = dict(c, id='old', games=['paper', 'mtgo'], released_at='2009-01-01')
        releases = release_evidence([(c, 'new-source'), (old, 'old-source')])
        card = {'name': 'A', 'legalities': {'legacy': 'legal'}}
        self.assertEqual(releases['a']['paper']['printing_id'], 'old')
        self.assertEqual(event_legality('a', card, '2026-10-16', 'MTGO', releases, {'named_bans': []}), 'legal_in_reviewed_window')
        self.assertEqual(event_legality('a', card, '2026-10-16', 'Paper', releases, {'named_bans': ['A']}), 'banned_at_event')
        self.assertEqual(event_legality('a', card, '2026-10-16', 'Unverified', releases, {'named_bans': []}), 'platform_unresolved')

    def test_official_platform_date_does_not_backdate_paper(self):
        card = {'oracle_id': 'a', 'id': 'p', 'set': 'trc', 'games': ['paper', 'mtgo'], 'released_at': '2026-11-13'}
        releases = release_evidence([(card, 'printing')])
        notice = b'<main>set code TRK November 10 at 10 a.m. set code TRC The decks will sell for $39.99 USD each in the Store starting next Tuesday.</main>'
        self.assertEqual(apply_mtgo_release(releases, [(card, 'printing')], notice, 'official-mtgo'), ['a'])
        self.assertEqual(releases['a']['mtgo']['released_at'], '2026-11-10')
        self.assertEqual(releases['a']['paper']['released_at'], '2026-11-13')
        with self.assertRaises(ValueError):
            apply_mtgo_release(releases, [(card, 'printing')], b'<main>No release date</main>', 'changed')

    def test_late_release_remains_specific_exception(self):
        card = {'name': 'A', 'legalities': {'legacy': 'legal'}}
        self.assertEqual(event_legality('a', card, '2026-11-11', 'Paper', {'a': {'paper': {'released_at': '2026-11-13'}}}, {'named_bans': []}), 'event_precedes_captured_platform_release')

    def test_scope_needs_membership_not_publication_instant_or_event_alias(self):
        observation = {'source': 'source', 'variant_id': 'v', 'platform': 'Paper', 'captured_at': '2026-11-15',
                       'provenance': {'event_date': '2026-10-16'},
                       'disposition': {'exact_selected_membership': True, 'status': 'unresolved',
                                       'reasons': ['Cross-source event identity unverified', 'Capture time unavailable']}}
        inventory = {'candidates': [observation], 'union': {'variants': {'v': {'cards': {'main': {'a': 60}, 'sideboard': {}}}}}}
        result = scope_review(inventory)
        self.assertEqual(result['observations'][0]['status'], 'eligible_observed')
        self.assertEqual(result['observations'][0]['original_s01_disposition']['status'], 'unresolved')
        observation['disposition']['exact_selected_membership'] = False
        self.assertEqual(scope_review(inventory)['observations'][0]['status'], 'unresolved')

    def test_dated_ban_chain_rejects_date_and_category_drift(self):
        from datetime import date
        facts = [('2026-03-23', 'No changes'), ('2026-05-18', 'Undercity Informer is banned.'),
                 ('2026-06-29', 'Candelabra of Tawnos is banned.'), ('2026-08-10', 'The Fantasticar is banned.'),
                 ('2026-10-12', 'No changes')]
        announcements = {}
        for stamp, summary in facts:
            d = date.fromisoformat(stamp)
            announcements[stamp] = f'<main>Changes effective as of {d:%B} {d.day}, {d.year}. Legacy {summary} Vintage No changes</main>'.encode()
        mtr = '6.6     Legacy Format Deck Construction Baseline 6.7'
        banned = ['Conspiracy', 'ante', 'offensive', 'sticker', 'Baseline', 'Undercity Informer', 'Candelabra of Tawnos', 'The Fantasticar']
        self.assertEqual(ban_ledger(announcements, mtr, banned)['format_status'], 'reviewed_for_declared_window')
        with self.assertRaises(ValueError):
            ban_ledger(announcements, mtr, banned[1:])
        announcements['2026-10-12'] = announcements['2026-03-23']
        with self.assertRaises(ValueError):
            ban_ledger(announcements, mtr, banned)

    def test_announcement_uses_summary_not_decklist_examples(self):
        data = b'<main>Standard No changes Legacy No changes Vintage No changes <h2>Legacy</h2>Candelabra example</main>'
        self.assertEqual(announcement_section(data), 'No changes')

    def test_semantic_categories_do_not_certify_lexical_negative(self):
        objects = {'a': {'name': 'A', 'oracle_text': 'Create a token that is a copy of target creature.'},
                   'b': {'name': 'B', 'oracle_text': 'Draw a card.'}}
        result = semantic_review({'a', 'b'}, objects, {'edges': []}, '111.10a A Treasure token is an artifact.\n', lambda b: hashlib.sha256(b).hexdigest())
        self.assertFalse(result['complete'])
        self.assertEqual(len(result['predefined_token_rules']), 1)
        self.assertIn('copy_or_variable_object', result['category_counts'])
        self.assertIn('manual_review_pending', result['rows']['b']['status'])
