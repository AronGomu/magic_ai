"""Narrow adjudication of one frozen scripted target-injection discrepancy.
This is not an exact translation, a legal-play waiver, or a runtime rules change.
"""
import copy
import hashlib
import json
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from verify_m01_native import require, differences

METHOD = 'veilOfSummerOpponentCantTargetTest'
DISPOSITION = 'original assertion passes but scripted illegal announcement is not a valid legal-play translation'
CONTRACT = ROOT/'data/references/veil-opponent-harness-disposition.json'


def digest(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(',', ':'), ensure_ascii=False).encode()).hexdigest()


def contract():
    return json.loads(CONTRACT.read_text())


def helper_pins(base, pins=None):
    pins = contract() if pins is None else pins
    require(json.loads((base/'preparation.json').read_text())['xmage'] == pins['native_pin'], 'frozen native revision/archive changed')
    require(pins['method'] == METHOD and pins['disposition'] == DISPOSITION, 'harness disposition identity changed')
    for relative, binding in pins['native_helpers'].items():
        path = base/'xmage'/relative
        require(sha(path) == binding['source_sha256'], 'frozen native helper source changed: '+relative)
        lines = path.read_text().splitlines()
        for excerpt in binding['excerpts']:
            text = '\n'.join(lines[excerpt['first_line']-1:excerpt['last_line']])+'\n'
            require(hashlib.sha256(text.encode()).hexdigest() == excerpt['sha256'], 'helper excerpt changed')
    for relative, value in pins['retained_compiled_classes'].items():
        require(sha(base/'xmage'/relative) == value, 'retained helper class changed: '+relative)
    rules = ROOT/pins['rules']['path']
    require(sha(rules) == pins['rules']['sha256'], 'frozen rules changed')
    require(json.loads((ROOT/'data/rules/manifest.json').read_text())['sha256'] == pins['rules']['sha256'], 'rules manifest pin changed')
    lines = rules.read_text().splitlines()
    for prefix, value in pins['rules']['clauses'].items():
        matches = [line for line in lines if line.startswith(prefix)]
        require(len(matches) == 1 and digest(matches[0]) == value, 'frozen announcement/rollback rule changed: '+prefix)
    return dict(contract_sha256=sha(CONTRACT), native_source_files=len(pins['native_helpers']), retained_class_files=len(pins['retained_compiled_classes']), compiled_class_attribution=pins['compiled_class_attribution'], rules_sha256=sha(rules))


def adjudicate(native_trace, native_projection, rust, pins=None):
    pins = contract() if pins is None else pins
    require(pins['method'] == METHOD and pins['disposition'] == DISPOSITION, 'unexpected harness disposition')
    require(native_trace['original_method'] == rust['original_method'] == METHOD and native_trace['original_assertions_passed'] is True, 'wrong method or original assertions failed')
    actual = rust['projection']
    frozen = pins['signature']
    require(digest(native_projection) == frozen['native_projection_sha256'], 'native illegal-helper signature changed; re-adjudication required')
    require(digest(actual) == frozen['rust_projection_sha256'], 'new Rust projection difference; re-adjudication required')
    require(rust['exact'] is False, 'harness mismatch must never receive exact translation credit')
    reject = rust['retained_disagreement']
    require(reject == frozen['rust_atomic_rejection'], 'Rust must reject exactly the frozen illegal announcement atomically')
    require(reject['error'] == 'Target' and reject['before_sha256'] == reject['after_sha256'], 'announcement failure must roll back all state/costs')
    checkpoint = rust['recording']['checkpoints'][frozen['rust_before_checkpoint']]
    require(checkpoint['state_hash'] == reject['before_sha256'] and digest(checkpoint) == frozen['rust_before_checkpoint_sha256'], 'actual pre-announcement checkpoint changed')
    actions = checkpoint['priority_prompt']['loyalty_actions']
    legal = {'ActivateLoyalty': {'source': 2, 'ability': 0, 'target': {'Player': 'Two'}}}
    require(checkpoint['priority_prompt']['actor'] == 'Two' and legal in actions and reject['action'] not in actions, 'actual Rust announcement candidates changed')
    require(len(native_projection) == 19 and len(actual) == 17, 'unrecognized extra/missing stages')
    require(native_projection[:16] == actual[:16], 'difference before helper injection')
    before, injected, after = native_projection[15:18]
    require(before['turn'] == 2 and before['phase'] == 'PostcombatMain', 'wrong announcement boundary')
    require(before['discard_targets'] == actual[15]['discard_targets'] == ['Two'], 'native and Rust legal candidates must both reject protected One')
    require(reject['actor'] == 'Two' and reject['action']['ActivateLoyalty']['target'] == {'Player':'One'}, 'wrong rejected target/controller')
    expected = copy.deepcopy(before)
    walker = next(o for o in expected['battlefield'] if o['card'] == 'Liliana Vess')
    require(walker['loyalty'] == 5 and walker['controller'] == 'Two', 'wrong actual source/cost')
    walker['loyalty'] = 6
    expected['stack'] = [dict(card='Liliana Vess', controller='Two', kind='loyalty', mode='+1', targets=['One'])]
    require(injected == expected, 'new injected announcement difference')
    expected['stack'] = []
    require(after == expected and native_trace['operations_test_inspector_only'] == [], 'unexpected discard/resolution change')
    final = copy.deepcopy(actual[16])
    walker = next(o for o in final['battlefield'] if o['card'] == 'Liliana Vess')
    require(walker['loyalty'] == 5 and final['phase'] == 'End', 'Rust must retain unpaid loyalty at the original endpoint')
    walker['loyalty'] = 6
    require(native_projection[18] == final, 'difference outside the exact retained helper loyalty delta')
    require(actual[16]['graveyards'][0] == ['Veil of Summer'], 'original final graveyard assertion must agree')
    final = copy.deepcopy(native_projection[18])
    walker = next(o for o in final['battlefield'] if o['card'] == 'Liliana Vess')
    require(walker['loyalty'] == 6, 'helper payment changed')
    walker['loyalty'] = 5
    require(final == actual[16], 'new final-state difference beyond frozen helper loyalty payment')
    aligned_delta = differences(native_projection[18], actual[16])
    return dict(disposition=DISPOSITION, harness_disposition_satisfied=True, legal_play_agreement=True,
                original_assertions_passed=True, exact_translation=False, original_translation_credit=0,
                original_final_assertions_agree=True,
                waived_valid_rules_behavior=False, native_legal_candidates=before['discard_targets'],
                rust_legal_candidates=actual[15]['discard_targets'], raw_sequence_difference=differences(native_projection,actual),
                final_aligned_differences=aligned_delta, native_extra_stages=[16,17],
                native_before=before, native_illegal_announcement=injected, native_after_resolution=after,
                native_final=native_projection[18], rust_before=actual[15], rust_final=actual[16],
                rust_atomic_rejection=reject, rust_before_checkpoint=frozen['rust_before_checkpoint'],
                signature_sha256=digest(frozen))
