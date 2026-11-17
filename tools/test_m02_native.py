"""Non-native adversarial validation of the M02 comparison boundary (no builds)."""
import copy,tempfile,unittest
from pathlib import Path
from verify_m02_native import cases,compare_projections,junit

class M02NativeTests(unittest.TestCase):
    def test_declared_inputs_have_distinct_expected_outcomes_and_complete_checkpoints(self):
        rows=cases();self.assertEqual(len(rows),9)
        for case in rows.values():
            trace=case['expected']
            result=compare_projections(case,{k:copy.deepcopy(trace) for k in ('rust','forge','xmage')})
            self.assertTrue(result['exact']);self.assertEqual(result['original_translation_credit'],0)
        for prefix in ['exile','conditional']:
            protected=rows[prefix+'Protected']['expected']['checkpoints'][-1]
            ordinary=rows[prefix+'Ordinary']['expected']['checkpoints'][-1]
            self.assertEqual(protected['life'],[20,17]);self.assertEqual(ordinary['life'],[20,20])
        self.assertEqual(rows['cleanupExpiry']['expected']['checkpoints'][-1]['life'],[20,20])
    def test_identical_forgery_in_all_engines_fails_against_input_oracle(self):
        for case in cases().values():
            for mutation in [lambda p:p['checkpoints'][-1]['life'].__setitem__(1,99),
                             lambda p:p['checkpoints'][0]['mana'][0].__setitem__(0,1),
                             lambda p:p['checkpoints'].pop(),
                             lambda p:p['checkpoints'][-1]['candidates']['probe'].append('forged'),
                             lambda p:p['checkpoints'][0]['objects'][0].update(cost='0'),
                             lambda p:p.update(extra='forged')]:
                bad=copy.deepcopy(case['expected']);mutation(bad)
                with self.assertRaises(ValueError):compare_projections(case,{k:copy.deepcopy(bad) for k in ('rust','forge','xmage')})
    def test_one_engine_or_missing_engine_is_rejected(self):
        case=cases()['existingSpell'];good=case['expected']
        with self.assertRaises(ValueError):compare_projections(case,{'rust':good})
        projections={k:copy.deepcopy(good) for k in ('rust','forge','xmage')}
        projections['xmage']['checkpoints'][1]['objects'][-1]['tapped']=True
        with self.assertRaises(ValueError):compare_projections(case,projections)
    def test_candidates_do_not_drop_protected_spells_and_abilities_remain_separate(self):
        for name in ('futureSpell','existingSpell'):
            self.assertTrue(any('bolt' in row['candidates']['probe'] for row in cases()[name]['expected']['checkpoints']))
        rows=cases()['abilityNotProtected']['expected']['checkpoints']
        self.assertTrue(any(r['candidates']['probe']==['ability'] for r in rows));self.assertEqual(rows[-1]['stack'],[])
    def test_junit_rejects_skip_failure_duplicate_wrong_class_and_counts(self):
        from run_m02_native import CLASS
        valid='<testsuite tests="2" failures="0" errors="0" skipped="0">'+''.join('<testcase classname="pkg.'+CLASS+'" name="runScenario['+str(i)+']"/>' for i in range(2))+'</testsuite>'
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/'junit.xml';path.write_text(valid);junit(path,2,'pkg')
            for bad in [valid.replace('runScenario[1]','runScenario[0]'),valid.replace('pkg.','wrong.'),valid.replace('tests="2"','tests="0"'),valid.replace('/>','><skipped/></testcase>',1),valid.replace('/>','><failure/></testcase>',1)]:
                path.write_text(bad)
                with self.assertRaises(ValueError):junit(path,2,'pkg')

class DesktopReceiptTests(unittest.TestCase):
    def build(self, root, features=None):
        import json
        from compare_damage_scenarios import sha
        rows=[dict(reason='compiler-artifact',package_id='path+file:///repo/mtg-desktop#0.1.0',executable='/unused/test'+str(i),features=features or [],profile={'test':True},target={'kind':['test'],'name':'case'+str(i)}) for i in range(13)]
        rows.append(dict(reason='compiler-artifact',package_id='path+file:///repo/mtg-desktop#0.1.0',executable='/unused/companion',features=[],profile={'test':False},target={'kind':['bin'],'name':'companion'}))
        (root/'check.log').write_text('\n'.join(json.dumps(r) for r in rows))
        (root/'receipt.json').write_text(json.dumps(dict(exit_code=0,log_sha256=sha(root/'check.log'))))
    def test_inventory_selects_test_harnesses_and_rejects_graphical_features(self):
        from run_m02_desktop_tests import targets
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);self.build(root)
            result=targets(root);self.assertEqual(len(result),13);self.assertFalse(any('companion' in k for k in result))
            self.build(root,['gui-tests'])
            with self.assertRaises(ValueError):targets(root)
    def test_modified_build_log_cannot_authorize_any_test_execution(self):
        from run_m02_desktop_tests import targets
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);self.build(root)
            (root/'check.log').write_text('tampered')
            with self.assertRaises(ValueError):targets(root)

if __name__=='__main__':unittest.main()
