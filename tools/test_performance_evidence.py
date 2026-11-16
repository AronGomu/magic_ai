"""Benchmark receipts cannot hide missing work or invent inconsistent timings."""
import copy
import unittest

from verify_performance_evidence import validate_java_samples, validate_rust_samples


class PerformanceEvidenceTests(unittest.TestCase):
    def test_java_coverage_and_counts_cannot_be_changed(self):
        report = {'schema': 1, 'warmup': 3, 'samples_per_family': 1,
                  'rows': [{'family': 'damage', 'scenarios': 6,
                            'samples': [{'adapter_batch_ns': 1000, 'scenario_count': 6,
                                         'gc_collections': 0, 'gc_millis': 0, 'heap_used_after_bytes': 100}]}]}
        validate_java_samples(report, ['damage'], {'damage': 6}, 3, 1)
        changes = []
        bad = copy.deepcopy(report); bad['rows'].append(copy.deepcopy(bad['rows'][0])); changes.append(bad)
        bad = copy.deepcopy(report); bad['rows'][0]['samples'].clear(); changes.append(bad)
        bad = copy.deepcopy(report); bad['rows'][0]['samples'][0]['scenario_count'] = 5; changes.append(bad)
        bad = copy.deepcopy(report); bad['rows'][0]['samples'][0]['adapter_batch_ns'] = 0; changes.append(bad)
        bad = copy.deepcopy(report); bad['rows'][0]['samples'][0]['gc_millis'] = -1; changes.append(bad)
        for bad in changes:
            with self.assertRaises(ValueError):
                validate_java_samples(bad, ['damage'], {'damage': 6}, 3, 1)

    def rust(self):
        sample = {'setup_ns': 1, 'decision_selection_ns': 5, 'engine_actions_ns': 7,
                  'online_observation_hash_ns': 2, 'replay_build_ns': 3, 'json_encode_ns': 4,
                  'json_decode_ns': 3, 'replay_verify_ns': 5, 'measured_pass_wall_ns': 50,
                  'production_pipeline_ns': 40, 'action_latencies_ns': [3, 4],
                  'selection_latencies_ns': [2, 3]}
        return {'schema': 1, 'debug_assertions': False, 'samples_per_case': 1,
                'rows': [{'input': 'fixture.json', 'seed': 1, 'decisions': 2,
                          'recording_bytes': 500, 'samples': [sample]}]}

    def test_rust_requires_release_build_and_complete_policy_action_timings(self):
        report = self.rust()
        validate_rust_samples(report, 1)
        changes = []
        bad = copy.deepcopy(report); bad['debug_assertions'] = True; changes.append(bad)
        bad = copy.deepcopy(report); bad['rows'][0]['samples'][0]['selection_latencies_ns'].pop(); changes.append(bad)
        bad = copy.deepcopy(report); bad['rows'][0]['samples'][0]['engine_actions_ns'] += 1; changes.append(bad)
        bad = copy.deepcopy(report); bad['rows'][0]['samples'][0]['measured_pass_wall_ns'] = 1; changes.append(bad)
        bad = copy.deepcopy(report); bad['rows'][0]['samples'][0]['production_pipeline_ns'] = True; changes.append(bad)
        bad = copy.deepcopy(report); bad['rows'].append(copy.deepcopy(bad['rows'][0])); changes.append(bad)
        for bad in changes:
            with self.assertRaises(ValueError):
                validate_rust_samples(bad, 1)

    def test_scripted_profiles_cannot_claim_policy_timings(self):
        report = self.rust()
        report['rows'][0]['seed'] = None
        with self.assertRaisesRegex(ValueError, 'policy timings'):
            validate_rust_samples(report, 1)
        sample = report['rows'][0]['samples'][0]
        sample['selection_latencies_ns'] = []
        sample['decision_selection_ns'] = 0
        validate_rust_samples(report, 1)


if __name__ == '__main__':
    unittest.main()
