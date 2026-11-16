"""Exact event evidence must not turn ambiguity or changed decks into identity."""
import copy
import gzip
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from bs4 import BeautifulSoup
from build_corpus import assemble
import reconcile_events as events


def row(dataset='goldfish', source='primary', original='https://melee.gg/Tournament/View/1',
        date='2026-11-01', platform='Unverified'):
    return {'dataset': dataset, 'event_source': source, 'original_source': original,
            'date': date, 'platform': platform}


class EventIdentityTests(unittest.TestCase):
    def test_original_links_and_source_labels_are_strict(self):
        self.assertEqual(events.original_event('https://melee.gg/Tournament/View/123/'),
                         'https://melee.gg/Tournament/View/123')
        for url in ('http://melee.gg/Tournament/View/123', 'https://melee.gg.evil/Tournament/View/123',
                    'https://melee.gg/Tournament/View/123?other=1', 'https://melee.gg/Tournament/View/123#deck',
                    'https://someone@melee.gg/Tournament/View/123', 'https://melee.gg/Tournament/View/not-an-id'):
            self.assertIsNone(events.original_event(url))
        soup = BeautifulSoup('<div>Related: <a href="https://melee.gg/Tournament/View/99">event</a></div>'
                             '<div>Source: <a href="https://melee.gg/Tournament/View/123">melee.gg</a></div>', 'html.parser')
        self.assertEqual(events.source_links(soup), ['https://melee.gg/Tournament/View/123'])
        soup = BeautifulSoup('<div>Source: <a href="https://melee.gg/Tournament/View/123">one</a>'
                             '<a href="https://example.test/event/other">two</a></div>', 'html.parser')
        self.assertEqual(events.source_links(soup), [])

    def test_links_require_two_publishers_and_consistent_dates_and_platforms(self):
        a, b = row(), row('mtgtop8', 'secondary', platform='Paper')
        linked = events.reconcile([a, b])
        self.assertEqual(linked['event_aliases']['primary'], linked['event_aliases']['secondary'])
        self.assertEqual(linked['event_platforms'], {'primary': 'Paper', 'secondary': 'Paper'})
        for change in ({'date': '2026-11-02'}, {'platform': 'MTGO'}, {'dataset': 'goldfish'}):
            first, second = copy.deepcopy(a), copy.deepcopy(b)
            if 'platform' in change:
                first['platform'] = 'Paper'
            second.update(change)
            with self.subTest(change=change):
                self.assertFalse(events.reconcile([first, second])['event_aliases'])
        unrelated = row('mtgtop8', 'secondary', original='https://melee.gg/Tournament/View/2', platform='Paper')
        self.assertFalse(events.reconcile([a, unrelated])['event_aliases'])

    def test_multiple_original_links_do_not_partially_alias_an_event(self):
        rows = [row(), row('mtgtop8', 'secondary', platform='Paper'),
                row('mtgtop8', 'secondary', 'https://melee.gg/Tournament/View/2', platform='Paper')]
        self.assertFalse(events.reconcile(rows)['event_aliases'])
        self.assertTrue(all(g['status'] == 'needs_review' for g in events.reconcile(rows)['groups']))

    def test_archive_body_status_url_and_source_hash_are_bound(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            url = 'https://example.test/event/1'
            base = root / 'data/corpus/mtgtop8/sources' / events.digest(url.encode())
            base.parent.mkdir(parents=True)
            body = b'<div>Source evidence</div>'
            meta = {'url': url, 'status': 200, 'sha256': events.digest(body)}
            Path(str(base) + '.html.gz').write_bytes(gzip.compress(body, mtime=0))
            metadata = Path(str(base) + '.json')
            metadata.write_text(json.dumps(meta))
            archive = events.Archives(root)
            archive.read('mtgtop8', url, events.digest(body))
            self.assertEqual(len(archive.hashes), 2)
            for changed in (dict(meta, status=403), dict(meta, url=url + 'different'), dict(meta, sha256='0'*64)):
                metadata.write_text(json.dumps(changed))
                with self.assertRaisesRegex(ValueError, 'Archive evidence mismatch'):
                    archive.read('mtgtop8', url, events.digest(body))
            metadata.write_text(json.dumps(meta))
            Path(str(base) + '.html.gz').write_bytes(gzip.compress(body + b'changed', mtime=0))
            with self.assertRaisesRegex(ValueError, 'Archive evidence mismatch'):
                archive.read('mtgtop8', url, events.digest(body))

    def test_saved_alias_edits_are_rejected_against_rebuilt_evidence(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / events.OUTPUT
            path.parent.mkdir(parents=True)
            expected = events.reconcile([row(), row('mtgtop8', 'secondary', platform='Paper')])
            path.write_text(json.dumps(expected))
            with patch.object(events, 'build', return_value=copy.deepcopy(expected)):
                self.assertEqual(events.load_verified(root), expected)
                edited = copy.deepcopy(expected)
                edited['event_aliases']['unrelated'] = edited['event_aliases']['primary']
                path.write_text(json.dumps(edited))
                with self.assertRaisesRegex(ValueError, 'Stale or modified'):
                    events.load_verified(root)

    def test_submission_merge_preserves_sources_and_keeps_different_lists(self):
        base = {'event_date': '2026-11-01', 'event': 'Title', 'player': 'Player',
                'source_sha256': 'hash', 'source_archetype': 'Label',
                'cards': {'main': {'Forest': 60}, 'sideboard': {}}}
        first = dict(base, source='one', event_source='primary', platform='Unverified')
        second = dict(base, source='two', event_source='secondary', platform='Paper', player='PLAYER')
        inventories = {name: {'start': '2026-10-16', 'end': '2026-11-14', 'decks': [deck]}
                       for name, deck in [('one', first), ('two', second)]}
        catalog = {'names': {'Forest': 'forest', 'Island': 'island'}}
        links = {'primary': 'original:event', 'secondary': 'original:event'}
        platforms = {'primary': 'Paper', 'secondary': 'Paper'}
        result = assemble(inventories, catalog, event_aliases=links, event_platforms=platforms)
        self.assertEqual(len(result['submissions']), 1)
        merged = next(iter(result['submissions'].values()))
        self.assertEqual(merged['platform'], 'Paper')
        self.assertEqual([o['platform'] for o in merged['observations']], ['Unverified', 'Paper'])
        self.assertEqual([o['player'] for o in merged['observations']], ['Player', 'PLAYER'])
        self.assertFalse(result['complete_all_variants'])
        second['cards'] = {'main': {'Forest': 59, 'Island': 1}, 'sideboard': {}}
        result = assemble(inventories, catalog, event_aliases=links, event_platforms=platforms)
        self.assertEqual(len(result['submissions']), 2)
        self.assertEqual(len(result['variants']), 2)
        self.assertEqual(len(result['submission_review']), 1)
        second['cards'] = first['cards']
        second['event_date'] = '2026-11-02'
        with self.assertRaisesRegex(ValueError, 'contradictory source metadata'):
            assemble(inventories, catalog, event_aliases=links, event_platforms=platforms)


if __name__ == '__main__':
    unittest.main()
