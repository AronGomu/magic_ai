"""Evidence validation must fail closed even when the compared states agree."""
import copy
import json
import shutil
import tempfile
import unittest
from pathlib import Path

from compare_damage_scenarios import ENGINES, ROOT, compare, normalize, reference_results, sha


class DifferentialEvidenceTests(unittest.TestCase):
    def test_karakas_receipts_bind_ten_original_engine_executions(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/karakas').glob('*.json')}
        self.assertEqual(len(inputs), 10)
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/karakas' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiKarakasAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-karakas-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Karakas') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'karakas')
            self.assertEqual(set(values), set(inputs))
            for path in paths:
                if path.name == 'receipt.json':
                    continue
                destination = self.root / path.relative_to(ROOT)
                original = destination.read_bytes()
                destination.write_bytes(original + b'corrupt')
                with self.assertRaises(ValueError, msg=str(path)):
                    reference_results(self.root, engine, inputs, 'karakas')
                destination.write_bytes(original)

    def test_karakas_projection_reads_real_activation_and_legend_choices(self):
        report = json.loads((ROOT / 'artifacts/differential/karakas-comparison.json').read_text())
        self.assertEqual(len(report['cases']), 10)
        for case in report['cases']:
            self.assertTrue(case['equal'])
            record = json.loads((ROOT / case['rust_recording']).read_text())
            actual = normalize(record, 'karakas')
            self.assertTrue(compare(actual, case['references'])['equal'])
            for index, decision in enumerate(record['case']['decisions']):
                if not isinstance(decision['action'], dict):
                    continue
                if 'ActivateLand' in decision['action']:
                    changed = copy.deepcopy(record)
                    source = decision['action']['ActivateLand']['source']
                    prompt = next(p for p in changed['checkpoints'][index]['activation_prompts'] if p['source'] == source)
                    prompt['targets'] = []
                    self.assertFalse(compare(normalize(changed, 'karakas'), case['references'])['equal'])
                if 'KeepLegend' in decision['action']:
                    changed = copy.deepcopy(record)
                    prompt = changed['checkpoints'][index]['legend_prompt']
                    chosen = decision['action']['KeepLegend']['object']
                    changed['case']['decisions'][index]['action']['KeepLegend']['object'] = next(oid for oid in prompt['candidates'] if oid != chosen)
                    self.assertFalse(compare(normalize(changed, 'karakas'), case['references'])['equal'])
                    changed = copy.deepcopy(actual)
                    changed['legend_requests'][0]['actor'] = 'wrong actor'
                    self.assertFalse(compare(changed, case['references'])['equal'])
            changed = copy.deepcopy(actual)
            changed['mana'][0][0] += 1
            self.assertFalse(compare(changed, case['references'])['equal'])

    def test_original_karakas_and_legend_baselines_are_source_bound_and_not_certification(self):
        import xml.etree.ElementTree as ET
        evidence = json.loads((ROOT / 'artifacts/reference-tests/xmage-karakas-baseline-result.json').read_text())
        self.assertEqual(evidence['exit_code'], 0)
        self.assertEqual(sha(ROOT / evidence['log']), evidence['log_sha256'])
        ledger = json.loads((ROOT / 'data/references/xmage/dispositions.json').read_text())
        passed = 0
        for suite in evidence['suites']:
            self.assertEqual(sha(ROOT / suite['source']), suite['source_sha256'])
            self.assertEqual(sha(ROOT / suite['report']), suite['report_sha256'])
            report = ET.parse(ROOT / suite['report']).getroot()
            self.assertEqual(suite['failures'] + suite['errors'] + suite['skipped'], 0)
            for field in ('tests', 'failures', 'errors', 'skipped'):
                self.assertEqual(int(report.attrib[field]), suite[field])
            passed += suite['tests']
            for case in report.findall('testcase'):
                entry = next(c for c in ledger['cases'] if c['method'] == case.attrib['name']
                             and c['file'].endswith(suite['suite'].split('.')[-1] + '.java'))
                self.assertEqual(entry['upstream_execution'], 'passed')
                self.assertIn('pending', entry['rust_implementation'])
        self.assertEqual(passed, 7)

    def test_replicate_receipts_bind_all_eight_shared_executions(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/replicate').glob('*.json')}
        self.assertEqual(len(inputs), 8)
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/replicate' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiReplicateAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-replicate-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Replicate') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'replicate')
            self.assertEqual(set(values), set(inputs))
            for path in paths:
                if path.name == 'receipt.json':
                    continue
                destination = self.root / path.relative_to(ROOT)
                original = destination.read_bytes()
                destination.write_bytes(original + b'corrupt')
                with self.assertRaises(ValueError, msg=str(path)):
                    reference_results(self.root, engine, inputs, 'replicate')
                destination.write_bytes(original)

    def test_replicate_projection_uses_recorded_cost_target_and_copy_decisions(self):
        report = json.loads((ROOT / 'artifacts/differential/replicate-comparison.json').read_text())
        self.assertEqual(len(report['cases']), 8)
        self.assertEqual(sum(c['equal'] for c in report['cases']), 7)
        for case in report['cases']:
            record = json.loads((ROOT / case['rust_recording']).read_text())
            actual = normalize(record, 'replicate')
            self.assertTrue(compare(actual, {'forge': case['references']['forge']})['equal'])
            changed = copy.deepcopy(record)
            index, decision = next((i, d) for i, d in enumerate(changed['case']['decisions'])
                                   if isinstance(d['action'], dict) and 'CastReplicate' in d['action'])
            spell = decision['action']['CastReplicate']['spell']
            prompt = next(p for p in changed['checkpoints'][index]['cast_prompts'] if p['spell'] == spell)
            self.assertTrue(prompt['targets'])
            prompt['targets'] = []
            self.assertFalse(compare(normalize(changed, 'replicate'), case['references'])['matches']['forge'])
            changed = copy.deepcopy(actual)
            changed['replicate_paid'] += 1
            self.assertFalse(compare(changed, case['references'])['matches']['forge'])
            if actual['copy_requests']:
                for field in ('targets', 'original_target', 'selected'):
                    changed = copy.deepcopy(actual)
                    changed['copy_requests'][0][field] = [] if field == 'targets' else 'wrong target'
                    self.assertFalse(compare(changed, case['references'])['matches']['forge'])
                changed = copy.deepcopy(actual)
                changed['after_copies']['copies'][0]['target'] = 'wrong committed target'
                self.assertFalse(compare(changed, case['references'])['matches']['forge'])

    def test_replicate_exile_mismatch_preserves_native_container_and_zone_evidence(self):
        import xml.etree.ElementTree as ET
        diagnosis = json.loads((ROOT / 'artifacts/differential/replicate-exile-diagnosis.json').read_text())
        self.assertEqual(sha(ROOT / diagnosis['comparison']), diagnosis['comparison_sha256'])
        report = json.loads((ROOT / diagnosis['comparison']).read_text())
        mismatches = [{k: c[k] for k in ('scenario', 'differences')} for c in report['cases'] if not c['equal']]
        self.assertEqual(diagnosis['cases'], mismatches)
        self.assertEqual([c['scenario'] for c in mismatches], ['consignOriginalGone'])
        self.assertEqual(mismatches[0]['differences']['forge'], [])
        for path, digest in diagnosis['sources'].items():
            self.assertEqual(sha(ROOT / path), digest)
        evidence = diagnosis['runtime_evidence']
        self.assertEqual(sha(ROOT / evidence['report']), evidence['report_sha256'])
        lines = [line for node in ET.parse(ROOT / evidence['report']).iter('system-out')
                 for line in (node.text or '').splitlines() if line.startswith('EXILE_DIAG')]
        self.assertEqual(lines, evidence['lines'])
        copies = [line for line in lines if 'copy=true' in line]
        self.assertEqual(len(copies), 2)
        self.assertIn('zone=STACK', copies[0])
        self.assertIn('zone=OUTSIDE', copies[1])
        self.assertEqual(copies[0].split(' copy=')[0], copies[1].split(' copy=')[0])

    def test_original_replicate_baselines_keep_disabled_and_untranslated_cases_explicit(self):
        import xml.etree.ElementTree as ET
        evidence = json.loads((ROOT / 'artifacts/reference-tests/xmage-replicate-baseline-result.json').read_text())
        self.assertEqual(evidence['exit_code'], 0)
        self.assertEqual(sha(ROOT / evidence['log']), evidence['log_sha256'])
        ledger = json.loads((ROOT / 'data/references/xmage/dispositions.json').read_text())
        passed = skipped = 0
        for suite in evidence['suites']:
            self.assertEqual(sha(ROOT / suite['source']), suite['source_sha256'])
            self.assertEqual(sha(ROOT / suite['report']), suite['report_sha256'])
            doc = ET.parse(ROOT / suite['report']).getroot()
            for field in ('tests', 'failures', 'errors', 'skipped'):
                self.assertEqual(int(doc.attrib[field]), suite[field])
            self.assertEqual(suite['failures'] + suite['errors'], 0)
            passed += suite['tests'] - suite['skipped']
            skipped += suite['skipped']
            for case in doc.findall('testcase'):
                entry = next(c for c in ledger['cases'] if c['method'] == case.attrib['name'] and c['file'].endswith(suite['suite'].split('.')[-1] + '.java'))
                self.assertEqual(entry['upstream_execution'], 'skipped' if case.find('skipped') is not None else 'passed')
                self.assertIn('pending', entry['rust_implementation'])
                self.assertIn('pending' if entry['upstream_execution'] == 'passed' else '@Ignore', entry['differential'])
        self.assertEqual((passed, skipped), (15, 1))

    def test_divided_reference_receipts_bind_all_eleven_scenarios(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/divided').glob('*.json')}
        self.assertEqual(len(inputs), 11)
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/divided' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiDividedAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-divided-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Divided') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'divided')
            self.assertEqual(set(values), set(inputs))
            for path in paths:
                if path.name == 'receipt.json':
                    continue
                destination = self.root / path.relative_to(ROOT)
                original = destination.read_bytes()
                destination.write_bytes(original + b'corrupt')
                with self.assertRaises(ValueError, msg=str(path)):
                    reference_results(self.root, engine, inputs, 'divided')
                destination.write_bytes(original)

    def test_divided_projection_compares_actual_allocations_candidates_and_partial_target_loss(self):
        report = json.loads((ROOT / 'artifacts/differential/divided-comparison.json').read_text())
        self.assertEqual(len(report['cases']), 11)
        for case in report['cases']:
            record = json.loads((ROOT / case['rust_recording']).read_text())
            actual = normalize(record, 'divided')
            self.assertTrue(compare(actual, case['references'])['equal'])
            changed = copy.deepcopy(actual)
            changed['allocations'].append('fabricated target|Two|1')
            self.assertFalse(compare(changed, case['references'])['equal'])
            if actual['target_request']:
                self.assertEqual(actual['target_request']['minimum'], 0)
                self.assertEqual(actual['target_request']['maximum'], 4)
                self.assertEqual(actual['target_request']['total'], 4)
                changed = copy.deepcopy(actual)
                changed['target_request']['total'] = 5
                self.assertFalse(compare(changed, case['references'])['equal'])
                changed = copy.deepcopy(actual)
                changed['target_request']['candidates'] = []
                self.assertFalse(compare(changed, case['references'])['equal'])
            if case['scenario'] == 'pyroPartialGone':
                self.assertEqual(actual['players'][1]['creatures'], ['Craw Wurm|6|4|3'])
            if case['scenario'] == 'pyroAllGone':
                self.assertEqual(actual['players'][1]['creatures'], ['Craw Wurm|6|4|0'])
            if case['scenario'] in ('pyroZeroTargets', 'pyroNoCandidates'):
                self.assertEqual(actual['allocations'], [])

    def test_original_multi_damage_baseline_retains_all_seven_disabled_lifelink_cases(self):
        import xml.etree.ElementTree as ET
        evidence = json.loads((ROOT / 'artifacts/reference-tests/xmage-divided-baseline-result.json').read_text())
        self.assertEqual(sha(ROOT / evidence['log']), evidence['log_sha256'])
        ledger = json.loads((ROOT / 'data/references/xmage/dispositions.json').read_text())
        passed = skipped = 0
        for suite in evidence['suites']:
            self.assertEqual(sha(ROOT / suite['source']), suite['source_sha256'])
            self.assertEqual(sha(ROOT / suite['report']), suite['report_sha256'])
            doc = ET.parse(ROOT / suite['report']).getroot()
            for field in ('tests', 'failures', 'errors', 'skipped'):
                self.assertEqual(int(doc.attrib[field]), suite[field])
            self.assertEqual(suite['failures'] + suite['errors'], 0)
            passed += suite['tests'] - suite['skipped']
            skipped += suite['skipped']
            for case in doc.findall('testcase'):
                entry = next(c for c in ledger['cases'] if c['method'] == case.attrib['name'] and c['file'].endswith(suite['suite'].split('.')[-1] + '.java'))
                self.assertEqual(entry['upstream_execution'], 'skipped' if case.find('skipped') is not None else 'passed')
                self.assertIn('pending', entry['rust_implementation'])
        self.assertEqual((passed, skipped), (7, 7))

    def test_price_reference_receipts_bind_all_nine_scenarios(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/price').glob('*.json')}
        self.assertEqual(len(inputs), 9)
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/price' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiPriceAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-price-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Price') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'price')
            self.assertEqual(set(values), set(inputs))
            for path in paths:
                if path.name == 'receipt.json':
                    continue
                destination = self.root / path.relative_to(ROOT)
                original = destination.read_bytes()
                destination.write_bytes(original + b'corrupt')
                with self.assertRaises(ValueError, msg=str(path)):
                    reference_results(self.root, engine, inputs, 'price')
                destination.write_bytes(original)

    def test_price_compares_pre_loss_state_and_retains_terminal_cleanup_differences(self):
        report = json.loads((ROOT / 'artifacts/differential/price-comparison.json').read_text())
        self.assertEqual(len(report['cases']), 9)
        for case in report['cases']:
            record = json.loads((ROOT / case['rust_recording']).read_text())
            actual = normalize(record, 'price')
            checked = compare(actual, case['references'])
            self.assertEqual(checked['differences'], case['differences'])
            self.assertEqual(checked['differences']['forge'], [])
            for engine in ENGINES:
                self.assertEqual(actual['after_cast'], case['references'][engine]['after_cast'])
                self.assertEqual(actual['before_loss'], case['references'][engine]['before_loss'])
                self.assertEqual(actual['outcome'], case['references'][engine]['outcome'])
            if case['scenario'] in ('priceCasterLoses', 'priceDraw'):
                self.assertEqual(checked['differences']['xmage'], [{'path': '/players/0/graveyard', 'actual': ['Price of Progress'], 'expected': []}])
            else:
                self.assertTrue(checked['equal'])
            altered = copy.deepcopy(actual)
            altered['players'][1]['life'] += 1
            self.assertNotEqual(compare(altered, case['references'])['differences'], checked['differences'])
            if actual['before_loss']:
                altered = copy.deepcopy(actual)
                altered['before_loss']['players'][0]['life'] += 1
                self.assertNotEqual(compare(altered, case['references'])['differences'], checked['differences'])

    def test_price_original_baseline_does_not_claim_the_multiplayer_damage_trigger_case(self):
        import xml.etree.ElementTree as ET
        evidence = json.loads((ROOT / 'artifacts/reference-tests/xmage-price-baseline-result.json').read_text())
        self.assertEqual(sha(ROOT / evidence['log']), evidence['log_sha256'])
        self.assertEqual(len(evidence['suites']), 1)
        suite = evidence['suites'][0]
        self.assertEqual(sha(ROOT / suite['source']), suite['source_sha256'])
        self.assertEqual(sha(ROOT / suite['report']), suite['report_sha256'])
        report = ET.parse(ROOT / suite['report']).getroot()
        for key, expected in [('tests', 5), ('failures', 0), ('errors', 0), ('skipped', 0)]:
            self.assertEqual(suite[key], expected)
            self.assertEqual(int(report.attrib[key]), expected)
        ledger = json.loads((ROOT / 'data/references/xmage/dispositions.json').read_text())
        case = next(c for c in ledger['cases'] if c['method'] == 'testPriceOfProgressMultiplayer')
        self.assertEqual(case['upstream_execution'], 'passed')
        self.assertIn('pending', case['rust_implementation'])
        self.assertIn('multiplayer outside two-player', case['applicability'])
        self.assertEqual(len(case['related_development_scenarios']), 9)

    def test_control_reference_receipts_bind_all_eleven_scenarios(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/control').glob('*.json')}
        self.assertEqual(len(inputs), 11)
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/control' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiControlAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-control-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Control') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'control')
            self.assertEqual(set(values), set(inputs))
            for path in paths:
                if path.name == 'receipt.json':
                    continue
                destination = self.root / path.relative_to(ROOT)
                original = destination.read_bytes()
                destination.write_bytes(original + b'corrupt')
                with self.assertRaises(ValueError, msg=str(path)):
                    reference_results(self.root, engine, inputs, 'control')
                destination.write_bytes(original)

    def test_control_projection_compares_optional_choices_and_owners(self):
        report = json.loads((ROOT / 'artifacts/differential/control-comparison.json').read_text())
        self.assertEqual(len(report['cases']), 11)
        for case in report['cases']:
            record = json.loads((ROOT / case['rust_recording']).read_text())
            actual = normalize(record, 'control')
            self.assertTrue(compare(actual, case['references'])['equal'])
            changed = copy.deepcopy(actual)
            changed['permanent_owners'].append('fabricated controller')
            self.assertFalse(compare(changed, case['references'])['equal'])
            if case['scenario'] in ('drakeExchange', 'orbRemovedBeforeEntry'):
                self.assertIn('Gilded Drake|One|Two', actual['permanent_owners'])
                self.assertIn('Grizzly Bears|Two|One', actual['permanent_owners'])
            if case['scenario'] in ('drakeNoTarget', 'drakeNoCandidates', 'drakeTargetDies', 'drakeSourceDies'):
                self.assertIn('Gilded Drake', actual['players'][0]['graveyard'])
            request = actual['nonempty_target_request']
            if request:
                self.assertEqual(request['minimum'], 0)
                self.assertEqual(request['candidates'], ['Grizzly Bears'])
                self.assertEqual(request['selected'], None if case['scenario'] == 'drakeNoTarget' else 'Grizzly Bears')
                changed = copy.deepcopy(actual)
                changed['nonempty_target_request']['minimum'] = 1
                self.assertFalse(compare(changed, case['references'])['equal'])

    def test_original_control_baseline_preserves_the_upstream_disabled_copy_case(self):
        import xml.etree.ElementTree as ET
        receipt = json.loads((ROOT / 'artifacts/reference-tests/xmage-control-baseline-result.json').read_text())
        self.assertEqual(sha(ROOT / receipt['log']), receipt['log_sha256'])
        skipped = []
        passed = 0
        for suite in receipt['suites']:
            self.assertEqual(sha(ROOT / suite['report']), suite['report_sha256'])
            self.assertEqual(sha(ROOT / suite['source']), suite['source_sha256'])
            report = ET.parse(ROOT / suite['report']).getroot()
            for field in ('tests', 'failures', 'errors', 'skipped'):
                self.assertEqual(int(report.attrib[field]), suite[field])
            self.assertEqual(suite['failures'] + suite['errors'], 0)
            passed += suite['tests'] - suite['skipped']
            skipped.extend(c.attrib['name'] for c in report.findall('testcase') if c.find('skipped') is not None)
        self.assertEqual(passed, 13)
        self.assertEqual(skipped, ['testGildedDrakeCopyExchange'])
        ledger = json.loads((ROOT / 'data/references/xmage/dispositions.json').read_text())
        entry = next(c for c in ledger['cases'] if c['method'] == skipped[0])
        self.assertEqual(entry['upstream_execution'], 'skipped')
        self.assertIn('pending', entry['rust_implementation'])

    def test_modal_receipts_bind_every_original_mode_execution(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/modals').glob('*.json')}
        self.assertEqual(len(inputs), 11)
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/modals' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiModalAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-modals-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Modal') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'modals')
            self.assertEqual(set(values), set(inputs))
            for path in paths:
                if path.name == 'receipt.json':
                    continue
                destination = self.root / path.relative_to(ROOT)
                original = destination.read_bytes()
                destination.write_bytes(original + b'corrupt')
                with self.assertRaises(ValueError, msg=str(path)):
                    reference_results(self.root, engine, inputs, 'modals')
                destination.write_bytes(original)

    def test_modal_comparison_checks_selected_mode_actor_and_no_effect_outcomes(self):
        report = json.loads((ROOT / 'artifacts/differential/modals-comparison.json').read_text())
        self.assertEqual(len(report['cases']), 11)
        for case in report['cases']:
            record = json.loads((ROOT / case['rust_recording']).read_text())
            actual = normalize(record, 'modals')
            self.assertTrue(compare(actual, case['references'])['equal'])
            self.assertEqual(actual['mode_choice']['mode'], 0 if 'Counter' in case['scenario'] or case['scenario'] in ('abradeCreature', 'abradeLostTarget') else 1)
            for key, value in [('mode', 1 - actual['mode_choice']['mode']), ('actor', 'Two' if actual['mode_choice']['actor'] == 'One' else 'One')]:
                changed = copy.deepcopy(actual)
                changed['mode_choice'][key] = value
                self.assertFalse(compare(changed, case['references'])['equal'])
            if case['scenario'] == 'pyroCounterWrongColor':
                self.assertEqual(actual['players'][1]['life'], 17)
            if case['scenario'] == 'hydroCounterRed':
                self.assertEqual(actual['players'][1]['life'], 20)
            if case['scenario'] == 'abradeLostTarget':
                self.assertEqual(actual['players'][1]['exile'], ['Grizzly Bears'])
                self.assertEqual(actual['players'][1]['life'], 22)

    def test_negation_receipts_bind_all_five_inputs_and_results(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/negation').glob('*.json')}
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/negation' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiNegationAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-negation-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Negation') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'negation')
            self.assertEqual(len(values), 5)
            with self.assertRaises(ValueError):
                reference_results(self.root, engine, self.inputs, 'negation')
            for path in paths:
                if path.name == 'receipt.json':
                    continue
                destination = self.root / path.relative_to(ROOT)
                original = destination.read_bytes()
                destination.write_bytes(original + b'corrupt')
                with self.assertRaises(ValueError, msg=str(path)):
                    reference_results(self.root, engine, inputs, 'negation')
                destination.write_bytes(original)

    def test_negation_compares_successful_exile_and_failed_counter_outcomes(self):
        report = json.loads((ROOT / 'artifacts/differential/negation-comparison.json').read_text())
        self.assertEqual(len(report['cases']), 5)
        for case in report['cases']:
            record = json.loads((ROOT / case['rust_recording']).read_text())
            actual = normalize(record, 'negation')
            references = {engine: json.loads((ROOT / 'artifacts/differential/negation' / engine / (case['scenario'] + '.json')).read_text()) for engine in ENGINES}
            self.assertTrue(compare(actual, references)['equal'])
            self.assertEqual([p['life'] for p in actual['after_cast']['players']], [20, 20])
            if case['scenario'] == 'negationManaOwnTurn':
                self.assertEqual(actual['players'][1]['exile'], ['Lightning Bolt'])
                self.assertEqual(actual['players'][0]['hand'], ['Brainstorm'])
            elif case['scenario'] in ('negationIsCountered', 'negationLostTarget'):
                self.assertEqual(actual['players'][0]['exile'], [])
                self.assertEqual(actual['players'][1]['exile'], ['Brainstorm'])
            else:
                self.assertEqual(actual['players'][0]['exile'], ["Mishra's Bauble" if case['scenario'] == 'negationArtifact' else 'Lightning Bolt'])

    def test_cantrip_receipts_bind_inputs_adapter_logs_and_original_results(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/cantrips').glob('*.json')}
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/cantrips' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiCantripAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-cantrips-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Cantrip') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'cantrips')
            self.assertEqual(len(values), 8)
            with self.assertRaisesRegex(ValueError, 'input'):
                reference_results(self.root, engine, self.inputs, 'cantrips')
            for path in paths:
                if path.name == 'receipt.json':
                    continue
                destination = self.root / path.relative_to(ROOT)
                original = destination.read_bytes()
                destination.write_bytes(original + b'corrupt')
                with self.assertRaises(ValueError, msg=str(path)):
                    reference_results(self.root, engine, inputs, 'cantrips')
                destination.write_bytes(original)

    def test_cantrip_choices_and_pre_loss_state_match_without_hiding_terminal_cleanup(self):
        report = json.loads((ROOT / 'artifacts/differential/cantrips-comparison.json').read_text())
        self.assertEqual(len(report['cases']), 8)
        losses = {'brainstormOne': ['Brainstorm'], 'brainstormShort': ['Brainstorm'], 'ponderEmpty': ['Ponder']}
        for item in report['cases']:
            record = json.loads((ROOT / item['rust_recording']).read_text())
            actual = normalize(record, 'cantrips')
            self.assertEqual(actual, item['actual'])
            self.assertTrue(compare(actual, item['references'])['matches']['forge'])
            if item['scenario'] in losses:
                self.assertFalse(item['equal'])
                self.assertEqual(actual['outcome'], 'Winner:Two')
                for ref in item['references'].values():
                    self.assertEqual(actual['before_loss'], ref['before_loss'])
                    self.assertEqual(actual['outcome'], ref['outcome'])
                expected = [{'path': '/players/0/graveyard', 'actual': losses[item['scenario']], 'expected': []}]
                if item['scenario'] != 'ponderEmpty':
                    expected.insert(0, {'path': '/library_sizes/0', 'actual': 1 if item['scenario'] == 'brainstormOne' else 2, 'expected': 0})
                self.assertEqual(item['differences'], {'xmage': expected, 'forge': []})
            else:
                self.assertTrue(item['equal'])
                self.assertIsNone(actual['before_loss'])
            for index, checkpoint in enumerate(record['checkpoints']):
                if not checkpoint['resolution_prompt']:
                    continue
                kind, prompt = next(iter(checkpoint['resolution_prompt'].items()))
                changed = copy.deepcopy(record)
                changed['checkpoints'][index]['resolution_prompt'][kind]['actor'] = 'Two'
                self.assertFalse(compare(normalize(changed, 'cantrips'), item['references'])['matches']['forge'])
                changed = copy.deepcopy(record)
                choice = changed['case']['decisions'][index]['action']['Resolve']['choice']
                if kind == 'Shuffle':
                    choice['Shuffle']['shuffle'] = not choice['Shuffle']['shuffle']
                else:
                    choice['Order']['cards'] = []
                self.assertFalse(compare(normalize(changed, 'cantrips'), item['references'])['matches']['forge'])
            if actual['before_loss'] is not None:
                self.assertEqual(actual['before_loss']['players'][0]['graveyard'], losses[item['scenario']])

    def test_talent_evidence_binds_inputs_adapter_and_execution(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/talent').glob('*.json')}
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/talent' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiTalentAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-talent-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Talent') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'talent')
            self.assertEqual(set(values), set(inputs))
            with self.assertRaisesRegex(ValueError, 'input'):
                reference_results(self.root, engine, self.inputs, 'talent')
            log = self.root / 'artifacts/reference-tests' / f'{engine}-talent-adapter.log'
            log.write_text('unrelated execution')
            with self.assertRaisesRegex(ValueError, 'corrupt execution'):
                reference_results(self.root, engine, inputs, 'talent')

    def test_talent_comparison_binds_level_timing_tokens_and_graveyard_target_choice(self):
        report = json.loads((ROOT / 'artifacts/differential/talent-comparison.json').read_text())
        for item in report['cases']:
            record = json.loads((ROOT / item['rust_recording']).read_text())
            actual = normalize(record, 'talent')
            self.assertTrue(compare(actual, item['references'])['equal'])
            name = item['scenario']
            level = 3 if name == 'talentLevelThree' else 2 if name in ('talentReturn', 'talentReturnStifled') else 1
            self.assertEqual(actual['players'][0]['levels'], ["Stormchaser's Talent|" + str(level)])
            changed = copy.deepcopy(record)
            next(o for o in changed['checkpoints'][-1]['observations'][0]['state']['public_objects'] if o['card'] == "Stormchaser's Talent")['class_level'] = 99
            self.assertFalse(any(compare(normalize(changed, 'talent'), item['references'])['matches'].values()))
            if not name.startswith('talentEntry'):
                self.assertEqual(actual['after_activation']['players'][0]['levels'], ["Stormchaser's Talent|1"])
                changed = copy.deepcopy(record)
                next(o for o in changed['checkpoints'][5]['observations'][0]['state']['public_objects'] if o['card'] == "Stormchaser's Talent")['class_level'] = 2
                self.assertFalse(any(compare(normalize(changed, 'talent'), item['references'])['matches'].values()))
            if name in ('talentReturn', 'talentReturnStifled'):
                candidates = ['Lightning Bolt', 'Ponder'] if name == 'talentReturn' else ['Lightning Bolt']
                selected = 'Ponder' if name == 'talentReturn' else 'Lightning Bolt'
                self.assertEqual(actual['target_request'], {'actor': 'One', 'candidates': candidates, 'selected': selected})
                changed = copy.deepcopy(record)
                changed['checkpoints'][7]['trigger_target_prompt']['actor'] = 'Two'
                self.assertFalse(any(compare(normalize(changed, 'talent'), item['references'])['matches'].values()))
                changed = copy.deepcopy(record)
                changed['checkpoints'][7]['trigger_target_prompt']['targets'] = []
                self.assertFalse(any(compare(normalize(changed, 'talent'), item['references'])['matches'].values()))
                if name == 'talentReturn':
                    changed = copy.deepcopy(record)
                    changed['case']['decisions'][7]['action']['ChooseTriggerTarget']['target'] = {'Object': 2}
                    self.assertFalse(any(compare(normalize(changed, 'talent'), item['references'])['matches'].values()))
            else:
                self.assertIsNone(actual['target_request'])
            if name in ('talentEntry', 'talentLevelThree'):
                self.assertEqual(actual['players'][0]['tokens'], ['Otter Token'])
                changed = copy.deepcopy(record)
                next(o for o in changed['checkpoints'][-1]['observations'][0]['state']['public_objects'] if o['token'])['token'] = False
                self.assertFalse(any(compare(normalize(changed, 'talent'), item['references'])['matches'].values()))

    def test_cutter_evidence_binds_inputs_adapter_and_execution(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/cutter').glob('*.json')}
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/cutter' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiCutterAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-cutter-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Cutter') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'cutter')
            self.assertEqual(set(values), set(inputs))
            with self.assertRaisesRegex(ValueError, 'input'):
                reference_results(self.root, engine, self.inputs, 'cutter')
            log = self.root / 'artifacts/reference-tests' / f'{engine}-cutter-adapter.log'
            log.write_text('unrelated execution')
            with self.assertRaisesRegex(ValueError, 'corrupt execution'):
                reference_results(self.root, engine, inputs, 'cutter')

    def test_cutter_comparison_checks_counts_tokens_attachment_and_prowess_boundaries(self):
        report = json.loads((ROOT / 'artifacts/differential/cutter-comparison.json').read_text())
        for item in report['cases']:
            record = json.loads((ROOT / item['rust_recording']).read_text())
            actual = normalize(record, 'cutter')
            self.assertTrue(compare(actual, item['references'])['equal'])
            name = item['scenario']
            self.assertEqual(actual['after_second_cast']['cast_counts'], [2, 0])
            self.assertEqual(actual['after_second_cast']['players'][0]['tokens'], [])
            self.assertEqual(actual['attach_request'], None if name == 'cutterStifled' else
                {'actor': 'One', 'equipment': 'Cori-Steel Cutter', 'creature': 'Monk Token'})
            final = actual['players'][0]
            self.assertEqual(final['tokens'], [] if name in ('cutterStifled', 'cutterBounceToken') else ['Monk Token'])
            self.assertEqual(final['attachments'], [] if name in ('cutterStifled', 'cutterBounceToken', 'cutterDecline') else ['Cori-Steel Cutter|Monk Token'])
            self.assertEqual(actual['cast_counts'], [3 if name in ('cutterProwess', 'cutterBounceToken') else 2,
                                                    1 if name == 'cutterStifled' else 0])
            changed = copy.deepcopy(record)
            changed['checkpoints'][6]['observations'][0]['turn']['spells_cast'][0] = 1
            self.assertFalse(any(compare(normalize(changed, 'cutter'), item['references'])['matches'].values()))
            if name != 'cutterStifled':
                changed = copy.deepcopy(record)
                changed['checkpoints'][8]['resolution_prompt']['Attach']['actor'] = 'Two'
                self.assertFalse(any(compare(normalize(changed, 'cutter'), item['references'])['matches'].values()))
                changed = copy.deepcopy(record)
                token = next(o for o in changed['checkpoints'][9]['observations'][0]['state']['public_objects'] if o['token'])
                token['token'] = False
                self.assertFalse(any(compare(normalize(changed, 'cutter'), item['references'])['matches'].values()))
                if name not in ('cutterDecline', 'cutterEquip'):
                    changed = copy.deepcopy(record)
                    next(o for o in changed['checkpoints'][9]['observations'][0]['state']['public_objects'] if o['card'] == 'Cori-Steel Cutter')['attached_to'] = None
                    self.assertFalse(any(compare(normalize(changed, 'cutter'), item['references'])['matches'].values()))
            if name in ('cutterProwess', 'cutterBounceToken'):
                self.assertEqual(actual['after_third_cast']['players'][0]['creatures'], ['Monk Token|2|2|0'])
                self.assertEqual(actual['after_prowess']['players'][0]['creatures'], ['Monk Token|3|3|0'])
                changed = copy.deepcopy(record)
                changed['checkpoints'][15]['observations'][0]['creatures'][0]['power'] = 2
                self.assertFalse(any(compare(normalize(changed, 'cutter'), item['references'])['matches'].values()))

    def test_lessons_evidence_binds_inputs_adapter_logs_and_original_results(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/lessons').glob('*.json')}
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/lessons' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiLessonAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-lessons-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Lesson') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'lessons')
            self.assertEqual(set(values), set(inputs))
            with self.assertRaisesRegex(ValueError, 'input'):
                reference_results(self.root, engine, self.inputs, 'lessons')
            log = self.root / 'artifacts/reference-tests' / f'{engine}-lessons-adapter.log'
            log.write_text('unrelated execution')
            with self.assertRaisesRegex(ValueError, 'corrupt execution'):
                reference_results(self.root, engine, inputs, 'lessons')

    def test_lessons_comparison_checks_private_branch_and_resolution_boundaries(self):
        report = json.loads((ROOT / 'artifacts/differential/lessons-comparison.json').read_text())
        for item in report['cases']:
            record = json.loads((ROOT / item['rust_recording']).read_text())
            actual = normalize(record, 'lessons')
            self.assertTrue(compare(actual, item['references'])['equal'])
            name = item['scenario']
            if name.startswith('flow'):
                index = 8 if name == 'flowSurveil' else 5
                self.assertEqual(actual['selection_request'], {'actor': 'One',
                    'cards': ['Forest', 'Mountain', 'Grizzly Bears'],
                    'count': 1 if name == 'flowOne' else 2})
                for field, value in [('actor', 'Two'), ('count', 3),
                                     ('cards', [{'card': 'Ponder'}])]:
                    changed = copy.deepcopy(record)
                    changed['checkpoints'][index]['resolution_prompt']['Keep'][field] = value
                    self.assertFalse(any(compare(normalize(changed, 'lessons'), item['references'])['matches'].values()))
                if name == 'flowSurveil':
                    self.assertEqual(actual['surveil_request'], {'actor': 'One', 'cards': ['Ponder']})
                    self.assertEqual(actual['after_trigger']['players'][0]['graveyard'], ['Lightning Bolt', 'Ponder'])
                    changed = copy.deepcopy(record)
                    changed['checkpoints'][6]['observations'][0]['state']['public_objects'] = [
                        o for o in changed['checkpoints'][6]['observations'][0]['state']['public_objects'] if o['card'] != 'Ponder']
                    self.assertFalse(any(compare(normalize(changed, 'lessons'), item['references'])['matches'].values()))
            else:
                expected = {'bounceOwn': [['Grizzly Bears', 'Ponder'], []],
                            'bounceOpponent': [[], ['Grizzly Bears']], 'bounceGone': [[], []]}[name]
                self.assertEqual([p['hand'] for p in actual['players']], expected)
                self.assertIsNone(actual['selection_request'])
                if name == 'bounceGone':
                    self.assertEqual(actual['after_response']['players'][0]['graveyard'], ['Grizzly Bears'])
                    changed = copy.deepcopy(record)
                    objects = changed['checkpoints'][7]['observations'][0]['state']['public_objects']
                    next(o for o in objects if o['card'] == 'Grizzly Bears')['zone'] = 'Battlefield'
                    self.assertFalse(any(compare(normalize(changed, 'lessons'), item['references'])['matches'].values()))
            changed = copy.deepcopy(record)
            changed['checkpoints'][-1]['observations'][0]['state']['library_sizes'][0] += 1
            self.assertFalse(any(compare(normalize(changed, 'lessons'), item['references'])['matches'].values()))

    def test_combat_evidence_uses_its_own_inputs_adapter_and_execution(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/combat').glob('*.json')}
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/combat' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiCombatAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-combat-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Combat') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'combat')
            self.assertEqual(set(values), set(inputs))
            with self.assertRaisesRegex(ValueError, 'input'):
                reference_results(self.root, engine, self.inputs, 'combat')
            log = self.root / 'artifacts/reference-tests' / f'{engine}-combat-adapter.log'
            log.write_text('unrelated damage execution')
            with self.assertRaisesRegex(ValueError, 'corrupt execution'):
                reference_results(self.root, engine, inputs, 'combat')

    def test_counter_evidence_uses_its_own_inputs_adapter_and_execution(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/counter').glob('*.json')}
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/counter' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiCounterAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-counter-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Counter') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'counter')
            self.assertEqual(set(values), set(inputs))
            with self.assertRaisesRegex(ValueError, 'input'):
                reference_results(self.root, engine, self.inputs, 'counter')
            log = self.root / 'artifacts/reference-tests' / f'{engine}-counter-adapter.log'
            log.write_text('unrelated damage execution')
            with self.assertRaisesRegex(ValueError, 'corrupt execution'):
                reference_results(self.root, engine, inputs, 'counter')

    def test_fetch_evidence_uses_its_own_inputs_adapter_and_execution(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/fetch').glob('*.json')}
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/fetch' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiFetchAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-fetch-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Fetch') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'fetch')
            self.assertEqual(set(values), set(inputs))
            with self.assertRaisesRegex(ValueError, 'input'):
                reference_results(self.root, engine, self.inputs, 'fetch')
            log = self.root / 'artifacts/reference-tests' / f'{engine}-fetch-adapter.log'
            log.write_text('unrelated damage execution')
            with self.assertRaisesRegex(ValueError, 'corrupt execution'):
                reference_results(self.root, engine, inputs, 'fetch')

    def test_lands_evidence_uses_its_own_inputs_adapter_and_execution(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/lands').glob('*.json')}
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/lands' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiLandAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-lands-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Land') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'lands')
            self.assertEqual(set(values), set(inputs))
            with self.assertRaisesRegex(ValueError, 'input'):
                reference_results(self.root, engine, self.inputs, 'lands')
            log = self.root / 'artifacts/reference-tests' / f'{engine}-lands-adapter.log'
            log.write_text('unrelated damage execution')
            with self.assertRaisesRegex(ValueError, 'corrupt execution'):
                reference_results(self.root, engine, inputs, 'lands')

    def test_removal_evidence_uses_its_own_inputs_adapter_and_execution(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/removal').glob('*.json')}
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/removal' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiRemovalAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-removal-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Removal') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'removal')
            self.assertEqual(set(values), set(inputs))
            with self.assertRaisesRegex(ValueError, 'input'):
                reference_results(self.root, engine, self.inputs, 'removal')
            log = self.root / 'artifacts/reference-tests' / f'{engine}-removal-adapter.log'
            log.write_text('unrelated damage execution')
            with self.assertRaisesRegex(ValueError, 'corrupt execution'):
                reference_results(self.root, engine, inputs, 'removal')

    def test_daze_evidence_uses_its_own_inputs_adapter_and_execution(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/daze').glob('*.json')}
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/daze' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiDazeAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-daze-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Daze') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'daze')
            self.assertEqual(set(values), set(inputs))
            with self.assertRaisesRegex(ValueError, 'input'):
                reference_results(self.root, engine, self.inputs, 'daze')
            log = self.root / 'artifacts/reference-tests' / f'{engine}-daze-adapter.log'
            log.write_text('unrelated damage execution')
            with self.assertRaisesRegex(ValueError, 'corrupt execution'):
                reference_results(self.root, engine, inputs, 'daze')

    def test_force_evidence_uses_its_own_inputs_adapter_and_execution(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/force').glob('*.json')}
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/force' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiForceAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-force-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Force') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'force')
            self.assertEqual(set(values), set(inputs))
            with self.assertRaisesRegex(ValueError, 'input'):
                reference_results(self.root, engine, self.inputs, 'force')
            log = self.root / 'artifacts/reference-tests' / f'{engine}-force-adapter.log'
            log.write_text('unrelated damage execution')
            with self.assertRaisesRegex(ValueError, 'corrupt execution'):
                reference_results(self.root, engine, inputs, 'force')

    def test_surveil_evidence_uses_its_own_inputs_adapter_and_execution(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/surveil').glob('*.json')}
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/surveil' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiSurveilAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-surveil-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Surveil') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'surveil')
            self.assertEqual(set(values), set(inputs))
            with self.assertRaisesRegex(ValueError, 'input'):
                reference_results(self.root, engine, self.inputs, 'surveil')
            log = self.root / 'artifacts/reference-tests' / f'{engine}-surveil-adapter.log'
            log.write_text('unrelated damage execution')
            with self.assertRaisesRegex(ValueError, 'corrupt execution'):
                reference_results(self.root, engine, inputs, 'surveil')

    def test_channeler_evidence_uses_its_own_inputs_adapter_and_execution(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/channeler').glob('*.json')}
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/channeler' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiChannelerAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-channeler-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Channeler') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'channeler')
            self.assertEqual(set(values), set(inputs))
            with self.assertRaisesRegex(ValueError, 'input'):
                reference_results(self.root, engine, self.inputs, 'channeler')
            log = self.root / 'artifacts/reference-tests' / f'{engine}-channeler-adapter.log'
            log.write_text('unrelated damage execution')
            with self.assertRaisesRegex(ValueError, 'corrupt execution'):
                reference_results(self.root, engine, inputs, 'channeler')

    def test_heat_evidence_uses_its_own_inputs_adapter_and_execution(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/heat').glob('*.json')}
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/heat' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiHeatAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-heat-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Heat') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'heat')
            self.assertEqual(set(values), set(inputs))
            with self.assertRaisesRegex(ValueError, 'input'):
                reference_results(self.root, engine, self.inputs, 'heat')
            log = self.root / 'artifacts/reference-tests' / f'{engine}-heat-adapter.log'
            log.write_text('unrelated damage execution')
            with self.assertRaisesRegex(ValueError, 'corrupt execution'):
                reference_results(self.root, engine, inputs, 'heat')

    def test_bauble_evidence_uses_its_own_inputs_adapter_and_execution(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/bauble').glob('*.json')}
        for engine, suite in ENGINES.items():
            paths = list((ROOT / 'artifacts/differential/bauble' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiBaubleAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-bauble-adapter.log',
                      ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Bauble') + '.xml')]
            for path in paths:
                destination = self.root / path.relative_to(ROOT)
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, destination)
            values, _ = reference_results(self.root, engine, inputs, 'bauble')
            self.assertEqual(set(values), set(inputs))
            with self.assertRaisesRegex(ValueError, 'input'):
                reference_results(self.root, engine, self.inputs, 'bauble')
            log = self.root / 'artifacts/reference-tests' / f'{engine}-bauble-adapter.log'
            log.write_text('unrelated damage execution')
            with self.assertRaisesRegex(ValueError, 'corrupt execution'):
                reference_results(self.root, engine, inputs, 'bauble')

    def test_bauble_comparison_checks_private_look_and_delayed_upkeep_boundary(self):
        report = json.loads((ROOT / 'artifacts/differential/bauble-comparison.json').read_text())
        for item in report['cases']:
            record = json.loads((ROOT / item['rust_recording']).read_text())
            actual = normalize(record, 'bauble')
            self.assertTrue(compare(actual, item['references'])['equal'])
            activation = item['scenario'] == 'baubleStifleActivation'
            delayed = item['scenario'] == 'baubleStifleDelayed'
            empty = item['scenario'] == 'baubleEmptyTarget'
            self.assertEqual(actual['after_activation']['stack_size'], 1)
            self.assertEqual(actual['after_activation']['players'][0]['graveyard'], ["Mishra's Bauble"])
            self.assertEqual(actual['after_resolution']['players'][0]['hand'], [])
            self.assertEqual(actual['upkeep_pending']['turn'], {'number': 2, 'active': 'Two', 'step': 'Upkeep'})
            self.assertEqual(actual['upkeep_pending']['stack_controllers'], [] if activation else ['One'])
            self.assertEqual(actual['upkeep_pending']['players'][0]['hand'], [])
            self.assertEqual(actual['players'][0]['hand'], [] if activation or delayed else ['Ponder'])
            self.assertEqual(actual['players'][1]['hand'], [])
            self.assertEqual(actual['turn'], {'number': 2, 'active': 'Two', 'step': 'Upkeep'})
            self.assertEqual(actual['look_request'], None if activation or empty else
                             {'actor': 'One', 'player': 'Two', 'cards': ['Lightning Bolt']})
            upkeep = next(i for i, c in enumerate(record['checkpoints'])
                          if c['observations'][0]['turn']['number'] == 2)
            changed = copy.deepcopy(record)
            changed['checkpoints'][6 if activation else -1]['observations'][0]['turn']['step'] = 'Draw'
            self.assertFalse(any(compare(normalize(changed, 'bauble'), item['references'])['matches'].values()))
            changed = copy.deepcopy(record)
            objects = changed['checkpoints'][1]['observations'][0]['state']['public_objects']
            next(o for o in objects if o['card'] == "Mishra's Bauble")['zone'] = 'Battlefield'
            self.assertFalse(any(compare(normalize(changed, 'bauble'), item['references'])['matches'].values()))
            if not activation:
                changed = copy.deepcopy(record)
                changed['checkpoints'][upkeep]['observations'][0]['stack'][0]['controller'] = 'Two'
                self.assertFalse(any(compare(normalize(changed, 'bauble'), item['references'])['matches'].values()))
            if not activation and not empty:
                changed = copy.deepcopy(record)
                changed['checkpoints'][3]['resolution_prompt']['LookAtLibrary']['actor'] = 'Two'
                self.assertFalse(any(compare(normalize(changed, 'bauble'), item['references'])['matches'].values()))

    def test_heat_comparison_checks_damage_and_pre_resolution_delirium(self):
        report = json.loads((ROOT / 'artifacts/differential/heat-comparison.json').read_text())
        for item in report['cases']:
            record = json.loads((ROOT / item['rust_recording']).read_text())
            actual = normalize(record, 'heat')
            self.assertTrue(compare(actual, item['references'])['equal'])
            trigger = item['scenario'] != 'heatNoDelirium'
            enabled = item['scenario'] == 'heatSurveilDelirium'
            self.assertEqual(actual['after_cast']['stack_size'], 2 if trigger else 1)
            if trigger:
                self.assertEqual(actual['after_trigger']['stack_size'], 1)
                self.assertEqual(actual['after_trigger']['players'][1]['creatures'], ['Craw Wurm|6|4|0'])
            self.assertEqual(actual['players'][1]['creatures'], [] if enabled else ['Craw Wurm|6|4|2'])
            self.assertEqual(actual['surveil_request'], {'actor': 'One', 'cards': ['Lightning Bolt']} if enabled else None)
            changed = copy.deepcopy(record)
            changed_id = changed['checkpoints'][-1]['observations'][0]['creatures'][0]['object']
            for view in changed['checkpoints'][-1]['observations']:
                next(c for c in view['creatures'] if c['object'] == changed_id)['damage'] += 1
            self.assertFalse(any(compare(normalize(changed, 'heat'), item['references'])['matches'].values()))
            if trigger:
                changed = copy.deepcopy(record)
                changed['checkpoints'][5 if enabled else 7]['observations'][0]['stack'] = []
                self.assertFalse(any(compare(normalize(changed, 'heat'), item['references'])['matches'].values()))
            if enabled:
                changed = copy.deepcopy(record)
                changed['checkpoints'][4]['resolution_prompt']['Surveil']['cards'][0]['card'] = 'Island'
                self.assertFalse(any(compare(normalize(changed, 'heat'), item['references'])['matches'].values()))

    def test_channeler_comparison_checks_trigger_timing_and_private_choice(self):
        report = json.loads((ROOT / 'artifacts/differential/channeler-comparison.json').read_text())
        for item in report['cases']:
            if item['scenario'] == 'channelerMustAttack':
                continue
            record = json.loads((ROOT / item['rust_recording']).read_text())
            actual = normalize(record, 'channeler')
            self.assertTrue(compare(actual, item['references'])['equal'])
            self.assertEqual(actual['after_cast']['stack_size'], 2)
            self.assertEqual(actual['after_cast']['players'][0]['creatures'], ["Dragon's Rage Channeler|1|1|0"])
            self.assertEqual(actual['after_trigger']['stack_size'], 1)
            self.assertEqual(actual['after_trigger']['players'][1]['life'], 20)
            stifled = item['scenario'] == 'channelerStifled'
            self.assertEqual(actual['after_trigger']['players'][0]['creatures'],
                             ["Dragon's Rage Channeler|1|1|0" if stifled else "Dragon's Rage Channeler|3|3|0"])
            self.assertEqual(actual['surveil_request'], None if stifled else
                             {'actor': 'One', 'cards': ['Grizzly Bears']})
            changed = copy.deepcopy(record)
            changed['checkpoints'][2]['observations'][0]['stack'].pop()
            self.assertFalse(any(compare(normalize(changed, 'channeler'), item['references'])['matches'].values()))
            changed = copy.deepcopy(record)
            changed['checkpoints'][7 if stifled else 5]['observations'][0]['creatures'][0]['power'] = 2
            self.assertFalse(any(compare(normalize(changed, 'channeler'), item['references'])['matches'].values()))
            changed = copy.deepcopy(record)
            if stifled:
                # A wrongly offered choice must remain observable even if final zones match.
                changed['checkpoints'][4]['resolution_prompt'] = {'Surveil': {'actor': 'One', 'cards': []}}
            else:
                changed['checkpoints'][4]['resolution_prompt']['Surveil']['actor'] = 'Two'
            self.assertFalse(any(compare(normalize(changed, 'channeler'), item['references'])['matches'].values()))

    def test_channeler_comparison_checks_required_attackers_and_blocker_legality(self):
        report = json.loads((ROOT / 'artifacts/differential/channeler-comparison.json').read_text())
        item = next(c for c in report['cases'] if c['scenario'] == 'channelerMustAttack')
        record = json.loads((ROOT / item['rust_recording']).read_text())
        actual = normalize(record, 'channeler')
        self.assertTrue(compare(actual, item['references'])['equal'])
        self.assertEqual(actual['combat'], {'candidates': ["Dragon's Rage Channeler"],
                         'required': ["Dragon's Rage Channeler"], 'legal_pairs': []})
        changed = copy.deepcopy(record)
        changed['checkpoints'][4]['turn_prompt']['Attackers']['required'] = []
        mismatch = compare(normalize(changed, 'channeler'), item['references'])
        self.assertFalse(any(mismatch['matches'].values()))
        self.assertEqual(normalize(changed, 'channeler')['players'], actual['players'])
        changed = copy.deepcopy(record)
        changed['checkpoints'][7]['turn_prompt']['Blockers']['legal_pairs'] = [{'blocker': 2, 'attacker': 1}]
        self.assertFalse(any(compare(normalize(changed, 'channeler'), item['references'])['matches'].values()))

    def test_fetch_activation_mismatch_is_not_hidden_by_matching_final_state(self):
        report = json.loads((ROOT / 'artifacts/differential/fetch-comparison.json').read_text())
        item = next(c for c in report['cases'] if c['scenario'] == 'stifleFetchAbility')
        recording = json.loads((ROOT / item['rust_recording']).read_text())
        actual = normalize(recording, 'fetch')
        self.assertEqual(actual['after_activation']['stack_size'], 1)
        self.assertEqual(actual['stack_size'], 0)
        self.assertTrue(compare(actual, item['references'])['equal'])
        recording['checkpoints'][1]['observations'][0]['state']['life'][0] = 20
        changed = normalize(recording, 'fetch')
        self.assertEqual(changed['players'], actual['players'])
        self.assertFalse(compare(changed, item['references'])['equal'])

    def test_land_activation_mismatch_is_not_hidden_by_matching_final_state(self):
        report = json.loads((ROOT / 'artifacts/differential/lands-comparison.json').read_text())
        item = next(c for c in report['cases'] if c['scenario'] == 'stifleWasteland')
        recording = json.loads((ROOT / item['rust_recording']).read_text())
        actual = normalize(recording, 'lands')
        self.assertEqual(actual['after_activation']['stack_size'], 1)
        self.assertEqual(actual['stack_size'], 0)
        self.assertTrue(compare(actual, item['references'])['equal'])
        recording['checkpoints'][1]['observations'][0]['state']['public_objects'] = []
        changed = normalize(recording, 'lands')
        self.assertEqual(changed['players'], actual['players'])
        self.assertFalse(compare(changed, item['references'])['equal'])

    def test_removal_comparison_checks_exile_and_cast_state(self):
        report = json.loads((ROOT / 'artifacts/differential/removal-comparison.json').read_text())
        item = next(c for c in report['cases'] if c['scenario'] == 'swordsBears')
        record = json.loads((ROOT / item['rust_recording']).read_text())
        actual = normalize(record, 'removal')
        self.assertEqual(actual['players'][1]['exile'], ['Grizzly Bears'])
        self.assertEqual(actual['after_cast']['stack_size'], 1)
        self.assertTrue(compare(actual, item['references'])['equal'])
        changed = copy.deepcopy(record)
        view = changed['checkpoints'][-1]['observations'][0]
        next(o for o in view['state']['public_objects'] if o['zone'] == 'Exile')['zone'] = 'Graveyard'
        self.assertFalse(compare(normalize(changed, 'removal'), item['references'])['equal'])
        changed = copy.deepcopy(record)
        changed['checkpoints'][2]['observations'][0]['stack'] = []
        self.assertFalse(compare(normalize(changed, 'removal'), item['references'])['equal'])

    def test_daze_comparison_checks_return_cost_and_payment_actor(self):
        report = json.loads((ROOT / 'artifacts/differential/daze-comparison.json').read_text())
        for item in report['cases']:
            record = json.loads((ROOT / item['rust_recording']).read_text())
            actual = normalize(record, 'daze')
            self.assertEqual(actual['after_cast']['players'][1]['hand'], ['Island'])
            self.assertEqual(actual['after_cast']['stack_size'], 2)
            self.assertEqual(actual['payment_request'], {'actor': 'One', 'generic': 1})
            self.assertTrue(compare(actual, item['references'])['equal'])
            changed = copy.deepcopy(record)
            changed['checkpoints'][6]['resolution_prompt']['PayMana']['actor'] = 'Two'
            self.assertFalse(compare(normalize(changed, 'daze'), item['references'])['equal'])
            changed = copy.deepcopy(record)
            changed['checkpoints'][4]['observations'][1]['state']['own_hand'] = []
            self.assertFalse(compare(normalize(changed, 'daze'), item['references'])['equal'])

    def test_force_comparison_checks_compound_cost_and_terminal_outcome(self):
        report = json.loads((ROOT / 'artifacts/differential/force-comparison.json').read_text())
        for item in report['cases']:
            record = json.loads((ROOT / item['rust_recording']).read_text())
            actual = normalize(record, 'force')
            self.assertEqual(actual['after_cast']['players'][1]['exile'], ['Brainstorm'])
            self.assertEqual(actual['after_cast']['stack_size'], 2)
            comparison = compare(actual, item['references'])
            if item['scenario'] == 'forcePaysLastLife':
                # Preserve the reference engine's terminal cleanup difference.
                # A new or broader discrepancy must still fail this regression.
                self.assertFalse(comparison['equal'])
                self.assertEqual(comparison['matches'], {'xmage': True, 'forge': False})
                self.assertEqual(comparison['differences'], {
                    'xmage': [], 'forge': [{'path': '/stack_size', 'actual': 2, 'expected': 1}]})
            else:
                self.assertTrue(comparison['equal'])
            changed = copy.deepcopy(record)
            changed['checkpoints'][4]['observations'][1]['state']['life'][1] += 1
            mutated = compare(normalize(changed, 'force'), item['references'])
            self.assertFalse(any(mutated['matches'].values()))
            for engine in ENGINES:
                self.assertIn('/after_cast/players/1/life', [d['path'] for d in mutated['differences'][engine]])
            if item['scenario'] == 'forcePaysLastLife':
                self.assertEqual(actual['outcome'], 'Winner:One')
                self.assertEqual(actual['stack_size'], 2)
                changed = copy.deepcopy(record)
                changed['checkpoints'][-1]['observations'][0]['progress'] = 'Active'
                mutated = compare(normalize(changed, 'force'), item['references'])
                self.assertFalse(any(mutated['matches'].values()))
                for engine in ENGINES:
                    self.assertIn('/outcome', [d['path'] for d in mutated['differences'][engine]])

    def test_surveil_comparison_checks_entry_and_actual_private_choice(self):
        report = json.loads((ROOT / 'artifacts/differential/surveil-comparison.json').read_text())
        for item in report['cases']:
            record = json.loads((ROOT / item['rust_recording']).read_text())
            actual = normalize(record, 'surveil')
            self.assertTrue(compare(actual, item['references'])['equal'])
            self.assertEqual(actual['after_entry']['stack_size'], 1)
            self.assertIn('Thundering Falls|true', actual['after_entry']['players'][0]['battlefield'])
            if item['scenario'] == 'stifleSurveil':
                self.assertIsNone(actual['surveil_request'])
            else:
                self.assertEqual(actual['surveil_request'], {'actor': 'One',
                    'cards': ['Island' if item['scenario'] == 'fetchThenSurveil' else 'Lightning Bolt']})
                changed = copy.deepcopy(record)
                prompt = next(c['resolution_prompt']['Surveil'] for c in changed['checkpoints']
                              if c.get('resolution_prompt') and 'Surveil' in c['resolution_prompt'])
                prompt['cards'][0]['card'] = 'wrong post-shuffle card'
                self.assertFalse(any(compare(normalize(changed, 'surveil'), item['references'])['matches'].values()))
            entry_index = 4 if item['scenario'] == 'fetchThenSurveil' else 1
            changed = copy.deepcopy(record)
            changed['checkpoints'][entry_index]['observations'][0]['stack'] = []
            self.assertFalse(any(compare(normalize(changed, 'surveil'), item['references'])['matches'].values()))
            changed = copy.deepcopy(record)
            objects = changed['checkpoints'][entry_index]['observations'][0]['state']['public_objects']
            next(o for o in objects if o['card'] == 'Thundering Falls')['tapped'] = False
            self.assertFalse(any(compare(normalize(changed, 'surveil'), item['references'])['matches'].values()))

    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/rules').glob('*.json')}
        paths = [ROOT / 'data/reference-engines.json']
        for engine, suite in ENGINES.items():
            paths += list((ROOT / 'artifacts/differential' / engine).glob('*.json'))
            paths += [ROOT / 'tools/adapters' / engine / 'MagicAiDamageAdapterTest.java',
                      ROOT / 'artifacts/reference-tests' / f'{engine}-adapter.log',
                      ROOT / 'artifacts/reference-tests' / f'TEST-{suite}.xml']
        for path in paths:
            destination = self.root / path.relative_to(ROOT)
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, destination)

    def change_receipt(self, engine, key, value):
        path = self.root / 'artifacts/differential' / engine / 'receipt.json'
        receipt = json.loads(path.read_text())
        receipt[key] = value
        path.write_text(json.dumps(receipt))

    def test_archived_runs_have_complete_evidence(self):
        for engine in ENGINES:
            values, digest = reference_results(self.root, engine, self.inputs)
            self.assertEqual(set(values), set(self.inputs))
            self.assertEqual(len(digest), 64)

    def test_stale_revision_and_adapter_rejected(self):
        self.change_receipt('forge', 'revision', 'other-commit')
        with self.assertRaisesRegex(ValueError, 'revision'):
            reference_results(self.root, 'forge', self.inputs)
        path = self.root / 'tools/adapters/xmage/MagicAiDamageAdapterTest.java'
        path.write_text(path.read_text() + '\n// changed\n')
        with self.assertRaisesRegex(ValueError, 'adapter'):
            reference_results(self.root, 'xmage', self.inputs)

    def test_new_or_changed_scenario_invalidates_old_run(self):
        for inputs in ({**self.inputs, 'new.json': 'hash'}, {**self.inputs, next(iter(self.inputs)): 'changed'}):
            with self.assertRaisesRegex(ValueError, 'input'):
                reference_results(self.root, 'forge', inputs)

    def test_missing_reference_case_rejected(self):
        self.change_receipt('forge', 'results', {})
        with self.assertRaisesRegex(ValueError, 'incomplete output'):
            reference_results(self.root, 'forge', self.inputs)

    def test_changed_output_or_log_rejected(self):
        path = self.root / 'artifacts/differential/forge' / next(iter(self.inputs))
        path.write_text('{}')
        with self.assertRaisesRegex(ValueError, 'corrupt output'):
            reference_results(self.root, 'forge', self.inputs)
        path = self.root / 'artifacts/reference-tests/xmage-adapter.log'
        path.write_text('unrelated execution')
        with self.assertRaisesRegex(ValueError, 'corrupt execution'):
            reference_results(self.root, 'xmage', self.inputs)

    def test_skipped_or_failed_runs_rejected(self):
        self.change_receipt('forge', 'junit', {'tests': len(self.inputs), 'errors': 0, 'failures': 0, 'skipped': 1})
        self.change_receipt('xmage', 'exit_code', 1)
        for engine in ENGINES:
            with self.assertRaisesRegex(ValueError, 'failed adapter'):
                reference_results(self.root, engine, self.inputs)

    def test_three_way_disagreement_is_reported(self):
        values, _ = reference_results(self.root, 'forge', self.inputs)
        actual = next(iter(values.values()))
        different = copy.deepcopy(actual)
        different['players'][0]['life'] += 1
        result = compare(actual, {'xmage': actual, 'forge': different})
        self.assertFalse(result['equal'])
        self.assertEqual(result['matches'], {'xmage': True, 'forge': False})


if __name__ == '__main__':
    unittest.main()
