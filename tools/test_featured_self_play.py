"""Integration receipts must not conflate incidents, inputs, seeds or results."""
import copy
import json
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest.mock import patch

import run_featured_self_play as trials


class FeaturedTrialEvidenceTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        source_root = trials.ROOT
        # Preserved diagnostic evidence remains a stable tampering fixture after
        # the mana-window policy repair. No current-policy certification inferred.
        self.manifest = json.loads((source_root / trials.DESTINATION / 'before-mana-window-fix.json').read_text())
        self.manifest['seeds'] = [1]
        self.manifest['runs'] = self.manifest['runs'][:2]
        paths = {str(trials.FIXTURE)}
        for run in self.manifest['runs']:
            paths.update(run[field]['path'] for field in ('input', 'log', 'recording'))
        for path in paths:
            destination = self.root / path
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source_root / path, destination)
        self.runner = self.root / 'target/debug/mtg-runner'
        self.runner.parent.mkdir(parents=True)
        self.runner.write_bytes(b'fixture runner; never executed')
        self.manifest['runner_sha256'] = trials.digest(self.runner.read_bytes())
        self.addCleanup(patch.stopall)
        patch.object(trials, 'ROOT', self.root).start()
        patch.object(trials, 'source_hashes', return_value=copy.deepcopy(self.manifest['sources'])).start()

    def test_complete_pairs_validate_but_duplicates_and_missing_trials_do_not(self):
        trials.verify_manifest(self.manifest, verify_replays=False)
        for seeds in ([], [1,1], [True], [-1], [2**64]):
            changed = copy.deepcopy(self.manifest)
            changed['seeds'] = seeds
            with self.assertRaisesRegex(ValueError, 'Seeds'):
                trials.verify_manifest(changed, verify_replays=False)
        changed = copy.deepcopy(self.manifest)
        changed['runs'].pop()
        with self.assertRaisesRegex(ValueError, 'Missing'):
            trials.verify_manifest(changed, verify_replays=False)
        changed = copy.deepcopy(self.manifest)
        changed['runs'][1] = changed['runs'][0]
        with self.assertRaisesRegex(ValueError, 'Duplicate'):
            trials.verify_manifest(changed, verify_replays=False)

    def test_recorded_result_and_exact_input_are_verified(self):
        changed = copy.deepcopy(self.manifest)
        changed['runs'][0]['summary']['result'] = 'Draw'
        with self.assertRaisesRegex(ValueError, 'summary'):
            trials.verify_manifest(changed, verify_replays=False)
        path = self.root / self.manifest['runs'][0]['input']['path']
        path.write_text('{}')
        with self.assertRaisesRegex(ValueError, 'Corrupt trial input'):
            trials.verify_manifest(self.manifest, verify_replays=False)

    def test_technical_failures_cannot_carry_a_game_result(self):
        changed = copy.deepcopy(self.manifest)
        run = changed['runs'][0]
        run['status'] = 'technical_failure'
        run['exit_code'] = 1
        del run['recording']
        with self.assertRaisesRegex(ValueError, 'misclassified'):
            trials.verify_manifest(changed, verify_replays=False)
        del run['summary']
        trials.verify_manifest(changed, verify_replays=False)
        run['result'] = 'Draw'
        with self.assertRaisesRegex(ValueError, 'misclassified'):
            trials.verify_manifest(changed, verify_replays=False)

    def test_stale_sources_and_runner_are_rejected(self):
        changed = copy.deepcopy(self.manifest)
        changed['limits']['decisions'] = 1
        with self.assertRaisesRegex(ValueError, 'algorithm or limits'):
            trials.verify_manifest(changed, verify_replays=False)
        changed = copy.deepcopy(self.manifest)
        changed['sources']['crates/mtg-core/src/lib.rs'] = 'different source'
        with self.assertRaisesRegex(ValueError, 'Stale trial sources'):
            trials.verify_manifest(changed, verify_replays=False)
        self.runner.write_bytes(b'different runner')
        with self.assertRaisesRegex(ValueError, 'Stale compiled runner'):
            trials.verify_manifest(self.manifest, verify_replays=False)
