"""Featured match evidence rejects omitted trials and forged results or inputs."""
import copy
import json
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest.mock import patch

import run_featured_matches as trials


class FeaturedMatchEvidenceTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        source_root = trials.ROOT
        self.manifest = json.loads((source_root / trials.DESTINATION / 'manifest.json').read_text())
        self.manifest['seeds'] = [1]
        self.manifest['runs'] = [r for r in self.manifest['runs'] if r['seed'] == 1]
        self.base = json.loads((source_root / trials.FIXTURE).read_text())
        for run in self.manifest['runs']:
            for field in ('input', 'log', 'recording'):
                path = run[field]['path']
                destination = self.root / path
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(source_root / path, destination)
        self.runner = self.root / 'target/debug/mtg-runner'
        self.runner.parent.mkdir(parents=True)
        self.runner.write_bytes(b'fixture runner; never executed')
        self.manifest['runner_sha256'] = trials.digest(self.runner.read_bytes())
        self.addCleanup(patch.stopall)
        patch.object(trials, 'ROOT', self.root).start()
        patch.object(trials, 'sources', return_value=copy.deepcopy(self.manifest['sources'])).start()
        patch.object(trials, 'fixture', return_value=copy.deepcopy(self.base)).start()

    def verify(self, manifest):
        trials.verify_manifest(manifest, verify_replays=False)

    def test_complete_pairs_pass_but_missing_duplicate_and_invalid_seeds_fail(self):
        self.verify(self.manifest)
        for seeds in ([], [1, 1], [True], [-1], [2**64]):
            changed = copy.deepcopy(self.manifest)
            changed['seeds'] = seeds
            with self.assertRaisesRegex(ValueError, 'Seeds'):
                self.verify(changed)
        changed = copy.deepcopy(self.manifest)
        changed['runs'].pop()
        with self.assertRaisesRegex(ValueError, 'Missing'):
            self.verify(changed)
        changed = copy.deepcopy(self.manifest)
        changed['runs'][1] = changed['runs'][0]
        with self.assertRaisesRegex(ValueError, 'Duplicate'):
            self.verify(changed)

    def test_rehashed_sideboard_input_and_forged_summary_are_rejected(self):
        changed = copy.deepcopy(self.manifest)
        changed['runs'][0]['summary']['sideboarding'][0]['bring_in']['Karakas'] = 1
        with self.assertRaisesRegex(ValueError, 'summary'):
            self.verify(changed)
        changed = copy.deepcopy(self.manifest)
        ref = changed['runs'][0]['input']
        path = self.root / ref['path']
        config = json.loads(path.read_bytes())
        config['setup']['decks'][0]['sideboard']['Karakas'] = 2
        path.write_text(json.dumps(config))
        ref['sha256'] = trials.digest(path.read_bytes())
        with self.assertRaisesRegex(ValueError, 'input differs'):
            self.verify(changed)

    def test_corrupt_recording_and_stale_binary_are_rejected(self):
        path = self.root / self.manifest['runs'][0]['recording']['path']
        path.write_bytes(path.read_bytes()[:-1])
        with self.assertRaisesRegex(ValueError, 'Corrupt artifact'):
            self.verify(self.manifest)
        self.runner.write_bytes(b'different runner')
        with self.assertRaisesRegex(ValueError, 'Stale compiled runner'):
            self.verify(self.manifest)

    def test_technical_failure_cannot_keep_a_result(self):
        changed = copy.deepcopy(self.manifest)
        row = changed['runs'][0]
        row['status'], row['exit_code'] = 'technical_failure', 1
        with self.assertRaisesRegex(ValueError, 'Technical failure misclassified'):
            self.verify(changed)
        del row['summary'], row['recording']
        self.verify(changed)


if __name__ == '__main__':
    unittest.main()
