import copy
import json
import subprocess
import tempfile
import unittest
from pathlib import Path

from compare_damage_scenarios import ROOT


class RevoltAuditTests(unittest.TestCase):
    def test_bounded_audit_rejects_changed_headers_state_and_observations(self):
        index = json.loads((ROOT / 'artifacts/flute-native-upgrade-replay/verification.json').read_text())
        baseline = json.loads((ROOT / index['scenarios'][0]['path']).read_text())
        mutations = []
        for key, value in [('schema', 27), ('engine_source_hash', 'wrong'), ('content_hash', 'wrong')]:
            changed = copy.deepcopy(baseline)
            changed[key] = value
            mutations.append(changed)
        changed = copy.deepcopy(baseline)
        changed['checkpoints'][0]['state_hash'] = '0' * 64
        mutations.append(changed)
        changed = copy.deepcopy(baseline)
        changed['checkpoints'][0]['observations'][0]['state']['life'][0] += 1
        mutations.append(changed)
        changed = copy.deepcopy(baseline)
        changed['checkpoints'][0]['observations'][0]['permanent_left_battlefield_this_turn'] = [True, False]
        mutations.append(changed)
        with tempfile.TemporaryDirectory() as td:
            source, output = Path(td) / 'old.json', Path(td) / 'new.json'
            command = [str(ROOT / 'target/debug/examples/audit_revolt_upgrade'), str(source), str(output)]
            source.write_text(json.dumps(baseline))
            result = subprocess.run(command, cwd=ROOT, capture_output=True)
            self.assertEqual(result.returncode, 0, result.stderr.decode())
            # Fresh audit output uses M01's current recording schema; the
            # original schema-28 input above is never relabeled.
            self.assertEqual(json.loads(output.read_text())['schema'], 42)
            output.unlink()
            for changed in mutations:
                source.write_text(json.dumps(changed))
                result = subprocess.run(command, cwd=ROOT, capture_output=True)
                self.assertNotEqual(result.returncode, 0)
                self.assertFalse(output.exists())


if __name__ == '__main__':
    unittest.main()
