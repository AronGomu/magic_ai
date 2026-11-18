"""F01 rejects incomplete timings and mismatched workload or output evidence."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from run_complete_profile import (
    FIXTURES, PINS, ROOT, audit_process, equivalence, load, load_plan, sha, verify_preflight,
)


class CompleteProfileTests(unittest.TestCase):
    def test_preflight_binds_trace_and_policy_work(self):
        plan = load_plan(ROOT / FIXTURES)
        preflight = {**plan['expected'], 'checkpoints': plan['expected']['decisions'] + 1}
        verify_preflight(preflight, plan)
        for key in ('trace_sha256', 'policy_work_sha256', 'result', 'decisions'):
            with self.subTest(key=key), self.assertRaisesRegex(ValueError, 'pinned expectation'):
                verify_preflight({**preflight, key: 'changed'}, plan)

    def test_archived_sample_requires_exact_output_and_complete_timings(self):
        with TemporaryDirectory() as tmp:
            directory = Path(tmp)
            game = directory / 'game-0.json'
            game.write_bytes(b'{}')
            identity = {'decisions': 2, 'recording_bytes': 2, 'recording_sha256': sha(game)}
            memory = {'resident_kib': 100, 'peak_resident_kib': 110}
            components = {'selection_ns': [20, 10], 'action_ns': [5, 10], 'setup_ns': 15,
                          'observation_ns': 40, 'replay_build_ns': 60, 'replay_verify_ns': 70}
            sample = {'components': components, 'production_game_and_replay_ns': 100,
                      'encode_ns': 20, 'durable_write_ns': 30, 'production_wall_ns': 155,
                      'production_memory': memory}
            report = {'schema': 1, 'identity': identity, 'executable_sha256': 'binary', 'warmup': 3,
                      'warmed_memory': memory, 'final_memory': memory, 'samples': [sample]}
            report_file = directory / 'measurements.json'
            report_file.write_text(json.dumps(report))
            result = audit_process(directory, identity, 'binary', 3, 1)
            self.assertEqual(result['durable_recording_bytes'], 2)
            self.assertEqual(result['samples'][0]['decision_latency'],
                             {'count': 2, 'median_ns': 22.5, 'p95_ns': 25, 'p99_ns': 25, 'max_ns': 25})
            game.write_bytes(b'[]')  # Same size, different canonical bytes.
            with self.assertRaisesRegex(ValueError, 'Durable recording differs'):
                audit_process(directory, identity, 'binary', 3, 1)
            game.write_bytes(b'{}')
            components['action_ns'].pop()
            report_file.write_text(json.dumps(report))
            with self.assertRaisesRegex(ValueError, 'per-decision latencies'):
                audit_process(directory, identity, 'binary', 3, 1)

    def test_historical_adapters_do_not_pass_as_equivalent_games(self):
        verdict = equivalence(load(ROOT / PINS))
        self.assertFalse(verdict['comparison_eligible'])
        for engine in ('forge', 'xmage'):
            self.assertEqual(verdict['references'][engine]['status'], 'unavailable')


if __name__ == '__main__':
    unittest.main()
