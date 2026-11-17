import copy
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from selected_pool_sources import (BASE, HistoricalSources, current_audit,
                                   read_binding, runtime_inventory, sha)
from freeze_selected_pool import ROOT


class HistoricalSourceVerification(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.history = HistoricalSources(ROOT)
        cls.recovery = json.loads((ROOT / 'data/selected-pool/recovered-proposal/pool.json').read_bytes())
        cls.logical = 'crates/mtg-cards/src/cantrip_family.rs'
        cls.binding = cls.history.manifest['contexts']['recovery']['source_bindings'][cls.logical]
        cls.expected = cls.recovery['input_hashes'][cls.logical]

    def test_all_original_sources_and_commit_identities_verified(self):
        self.assertEqual(self.history.verify('recovery', self.recovery['input_hashes']), 228)
        self.assertEqual(self.history.verify('freeze', self.history.freeze['input_hashes']), 2)
        self.assertEqual(sha(self.history.read('recovery', self.logical)), self.expected)
        self.assertEqual(self.history.manifest['contexts']['recovery']['commit'],
                         '3c12f2e40548c081e729d65222eef41bb062bb86')

    def test_tampered_archive_rejected_even_when_live_bytes_are_original(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            live = root / self.logical
            live.parent.mkdir(parents=True)
            live.write_bytes(self.history.read('recovery', self.logical))
            archive = root / self.binding['snapshot']
            archive.parent.mkdir(parents=True)
            archive.write_bytes(b'tampered original')
            with self.assertRaisesRegex(ValueError, 'Tampered historical source'):
                read_binding(root, self.logical, self.binding, self.expected)

    def test_missing_archive_does_not_fall_back_to_matching_live_source(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            live = root / self.logical
            live.parent.mkdir(parents=True)
            live.write_bytes(self.history.read('recovery', self.logical))
            with self.assertRaises(FileNotFoundError):
                read_binding(root, self.logical, self.binding, self.expected)

    def test_binding_hash_and_git_blob_tampering_rejected(self):
        for field in ('sha256', 'snapshot', 'git_blob'):
            binding = dict(self.binding)
            binding[field] = 'invalid'
            with self.subTest(field=field), self.assertRaises(ValueError):
                read_binding(ROOT, self.logical, binding, self.expected)

    def test_missing_logical_binding_is_not_a_skipped_check(self):
        history = HistoricalSources(ROOT)
        del history.manifest['contexts']['recovery']['source_bindings'][self.logical]
        with self.assertRaisesRegex(ValueError, 'Incomplete'):
            history.verify('recovery', self.recovery['input_hashes'])

    def test_manifest_tampering_rejected_before_source_lookup(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            manifest = root / BASE / 'manifest.json'
            manifest.parent.mkdir(parents=True)
            manifest.write_text('{}')
            with self.assertRaisesRegex(ValueError, 'manifest changed'):
                HistoricalSources(root)

    def test_strict_current_rejects_added_rust_even_without_changed_paths(self):
        from freeze_selected_pool import main
        report = {'runtime_drift': [], 'current_additional_sources': {'crates/new.rs': 'hash'}}
        with patch('freeze_selected_pool.build', return_value={}), patch('freeze_selected_pool.current_audit', return_value=report), patch('sys.argv', ['freeze', '--verify', 'unused', '--strict-current']):
            with self.assertRaisesRegex(SystemExit, 'Current runtime differs'):
                main()

    def test_corpus_and_rules_still_reject_changed_live_inputs(self):
        from freeze_selected_pool import build, INVENTORY, RULES
        original_read = Path.read_bytes
        for logical in (INVENTORY, RULES):
            def read(path):
                return b'tampered immutable input' if path == ROOT / logical else original_read(path)
            with self.subTest(path=logical), patch.object(Path, 'read_bytes', read), self.assertRaisesRegex(ValueError, 'Reviewed freeze input changed'):
                build()

    def test_runtime_identity_is_separate_and_live_drift_is_reported(self):
        report = current_audit(ROOT, self.recovery)
        self.assertFalse(report['qualification_promoted'])
        self.assertEqual(report['historical_sources_verified'], 228)
        self.assertEqual(report['current_runtime_source_inventory'], runtime_inventory(ROOT))
        expected = self.expected
        actual = sha((ROOT / self.logical).read_bytes())
        row = next((r for r in report['runtime_drift'] if r['path'] == self.logical), None)
        if actual != expected:
            self.assertEqual(row['historical_sha256'], expected)
            self.assertEqual(row['current_sha256'], actual)
        else:
            self.assertIsNone(row)
        # No source inventory claims to be the runner's engine identity.
        self.assertNotIn('engine_source_hash', report)


if __name__ == '__main__':
    unittest.main()
