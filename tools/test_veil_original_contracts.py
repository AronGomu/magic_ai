"""Contract/provenance-preparation tests, no Rust/native execution credit."""
import copy,json,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
from verify_veil_original_contracts import contracts,validate_contract,validate_semantic_witness,verify,REQUIRED,CONTRACTS
from compare_damage_scenarios import ROOT,sha
HISTORY=Path('/home/aron/Projects/Magic_AI')
class VeilOriginalContractsTests(unittest.TestCase):
    def test_all_three_required_methods_keep_full_pinned_source_and_original_assertions(self):
        self.assertEqual(set(contracts()),REQUIRED)
        for case in contracts().values():
            r=validate_contract(case,HISTORY)
            self.assertTrue(r['source_and_historical_pass_verified']);self.assertFalse(r['execution_verified']);self.assertEqual(r['translation_credit'],0)
    def test_no_setup_timing_assertion_or_ai_directive_can_be_substituted(self):
        for name,case in contracts().items():
            for mutate in [lambda c:c['source_directives'].pop(),lambda c:c['source_assertions'].clear(),lambda c:c['source'].update(method_sha256='0'*64),lambda c:c['source_directives'].append(dict(api='setChoice',arguments='playerA, "-2"'))]:
                bad=copy.deepcopy(case);mutate(bad)
                # Bypass frozen-fixture equality only to exercise independent
                # source extraction and assertion preservation validation.
                with patch('verify_veil_original_contracts.contracts',return_value={name:bad}):
                    with self.assertRaises(ValueError):validate_contract(bad,HISTORY)
    def witness(self,case,engine):
        events=[{k:v for k,v in req.items() if k!='id'} for req in case['trace_requirements']]
        if engine=='rust':
            for e in events:
                if e.get('decision_origin')=='native-ai':e['decision_origin']='native-ai-observed-choice-replay'
        return dict(kind='exact-original-runtime-witness',original_class=case['original_class'],original_method=case['original_method'],contract_sha256=sha(CONTRACTS/(case['name']+'.json')),source_directives=case['source_directives'],assertion_results=[dict(**a,passed=True) for a in case['source_assertions']],execution_mode='ordinary-rules',companion_model='real-bounded-Liliana+1/-2',harness_initial_state_captured=True,private_state_visibility='actor-only',events=events,ai_attribution=dict(historical_action_observed=False,native_assertion_loyalty=3,local_bot_equivalence_claim=False,mode='native-ai-step' if engine=='xmage' else 'native-ai-observed-choice-replay',native_witness_sha256='a'*64),synthetic_test_fixture=True)
    def test_semantic_witness_can_never_grant_execution_or_translation_credit(self):
        for c in contracts().values():
            for engine in ['rust','xmage']:
                r=validate_semantic_witness(c,self.witness(c,engine),engine)
                self.assertTrue(r['semantic_contract_conformant']);self.assertFalse(r['execution_verified']);self.assertFalse(r['whole_card_qualified']);self.assertEqual(r['original_translation_credit'],0)
    def test_authored_grants_fake_liliana_and_direct_edits_are_rejected(self):
        for c in contracts().values():
            for mutate in [lambda w:w.update(kind='authored-fixture'),lambda w:w.update(companion_model='artifact-named-Liliana'),lambda w:w['events'].append(dict(event='direct-state-edit')),lambda w:w['events'].append(dict(event='grant-substitute')),lambda w:w.update(harness_initial_state_captured=False),lambda w:w.update(private_state_visibility='both-players'),lambda w:w['assertion_results'].pop()]:
                w=self.witness(c,'rust');mutate(w)
                with self.assertRaises(ValueError):validate_semantic_witness(c,w,'rust')
            with self.assertRaises(ValueError):validate_semantic_witness(c,self.witness(c,'rust'),'forge')
    def test_native_ai_attribution_is_expected_not_an_observed_old_action(self):
        c=contracts()['test_AI_MustTargetOnlyValid_2'];ai=c['native_ai_attribution']
        self.assertEqual(ai['native_asserted_loyalty'],3);self.assertFalse(ai['historical_action_observed']);self.assertTrue(ai['comment_assertion_disagreement'])
        self.assertIn('not an observed historical action trace',ai['expected_action']['basis'])
        for mutate in [lambda w:w['ai_attribution'].update(mode='scripted-minus-two'),lambda w:w['ai_attribution'].update(historical_action_observed=True),lambda w:w['ai_attribution'].update(local_bot_equivalence_claim=True),lambda w:w['events'][1].update(decision_origin='local-policy')]:
            w=self.witness(c,'xmage');mutate(w)
            with self.assertRaises(ValueError):validate_semantic_witness(c,w,'xmage')
        w=self.witness(c,'rust');w['ai_attribution']['native_witness_sha256']='missing'
        with self.assertRaises(ValueError):validate_semantic_witness(c,w,'rust')
    def test_search_order_and_own_discard_must_be_actual_ordered_events(self):
        c=contracts()['test_AI_MustTargetOnlyValid_2'];w=self.witness(c,'xmage');w['events'][-1],w['events'][-2]=w['events'][-2],w['events'][-1]
        with self.assertRaises(ValueError):validate_semantic_witness(c,w,'xmage')
        c=contracts()['veilOfSummerControllerCanTargetThemselfTest'];w=self.witness(c,'rust');w['events'][-1]['choice_actor']='playerB'
        with self.assertRaises(ValueError):validate_semantic_witness(c,w,'rust')
    def test_m03_ownership_and_post_seam_contracts_are_explicit(self):
        c=json.loads((ROOT/'fixtures/veil-original/companion-test-contracts.json').read_text())
        self.assertEqual(c['foundation_owner'],'M03');self.assertFalse(c['runtime_edits_permitted_now']);self.assertEqual(len(c['tests']),6)
        for t in c['tests']:
            self.assertEqual(t['execution_status'],'pending');self.assertFalse(t['fixture_direct_state_edits_allowed'])
        for path,digest in c['source_bindings'].items():self.assertEqual(sha(HISTORY/'.tmp/references/xmage'/path),digest)
    def test_m03_stable_signed_cost_api_is_bound_without_copying_foundation(self):
        import subprocess,hashlib
        c=json.loads((ROOT/'fixtures/veil-original/companion-test-contracts.json').read_text());binding=c['m03_stable_api']
        raw=subprocess.check_output(['git','show',binding['commit']+':'+binding['path']],cwd=ROOT);source=raw.decode()
        self.assertEqual(hashlib.sha256(raw).hexdigest(),binding['source_sha256'])
        start=source.index('pub fn pay_loyalty_cost(');brace=source.index('{',start);depth=1;i=brace+1
        while depth:depth+=(source[i]=='{')-(source[i]=='}');i+=1
        self.assertEqual(hashlib.sha256(source[start:i].encode()).hexdigest(),binding['function_sha256'])
        self.assertIn('delta: i16',source[start:i]);self.assertNotIn('state_based_actions',source[start:i])
        primitive=c['primitive_test_contract'];self.assertFalse(primitive['primitive_runs_sba'])
        self.assertEqual(primitive['wrong_type_zone_stale_error'],'IllegalObject');self.assertEqual(primitive['insufficient_or_u16_overflow_error'],'Payment')
        self.assertTrue(binding['stable_api_acknowledged']);self.assertFalse(binding['parent_integration_observed'])
        self.assertFalse(c['metadata_seam_after_integration']['runtime_implementation_started']);self.assertFalse(c['runtime_edits_permitted_now'])
        order=c['activation_order_contract'];self.assertIn('pay_loyalty_cost exactly once',order[3]);self.assertIn('on the stack',order[4]);self.assertIn('only after the ability is on the stack',order[5])

    def test_preparation_receipt_always_retains_three_blockers_and_refuses_overwrite(self):
        with tempfile.TemporaryDirectory() as d:
            out=Path(d)/'new';r=verify(HISTORY,out)
            self.assertEqual(len(r['contracts']),3);self.assertFalse(r['ticket_complete']);self.assertFalse(r['execution_verified']);self.assertEqual(r['original_translation_credit'],0)
            self.assertEqual(len(r['blockers']),3)
            with self.assertRaises(FileExistsError):verify(HISTORY,out)

if __name__=='__main__':unittest.main()
