"""Read-only pinned evidence audit and frozen-runner reproductions for R01.

Writes exclusively to a fresh output directory. Never builds or patches an engine.
Rules adjudication is separate from raw equality; unresolved native defects stay red.
"""
import argparse
import json
import subprocess
from pathlib import Path

from compare_damage_scenarios import ROOT, sha, normalize, compare, reference_results
from surgical_projection import projection as surgical_projection
from compare_surgical_scenarios import check_diagnostics as surgical_diagnostics
from compare_supplier_control import verify_native
from supplier_control_projection import projection, check_diagnostics

HISTORY = Path('/home/aron/Projects/Magic_AI')
CONTRACT = ROOT / 'data/r01/retained.json'


def read(p):
    return json.loads(p.read_text())


def require(condition, message):
    if not condition:
        raise ValueError(message)


def adjudicate(case, actual, natives, differences, outcome=None):
    """Admit only the exact retained signature; never broadly drop terminal fields."""
    require(differences == case['before']['differences'], case['scenario'] + ': changed raw signature')
    if case['group'] != 'terminal':
        return dict(status='required-native-correction-pending', raw_equal=False,
                    behavioral_exemption=False, rules=case['rules'])
    require(compare(actual, natives)['differences'] == differences, 'incomplete full agreement predicate')
    require(outcome in ('Winner:One', 'Winner:Two', 'Draw'), 'not terminal')
    # Exact signatures also bind checkpoint differences (not just their paths).
    # Full compare above verifies every other projected field, including choices,
    # payment, pre-loss snapshots where supplied, life totals and outcome.
    for engine, native in natives.items():
        if 'outcome' in native:
            require(native['outcome'] == outcome, engine + ': changed outcome')
    return dict(status='post-game-container-nonapplicable', raw_equal=False,
                behavioral_exemption=False, rules=case['rules'],
                agreement_predicates=dict(full_selected_native_comparison=True, exact_retained_signature=True,
                                          outcome_matches=True, no_unlisted_field_difference=True),
                reason='104.1 ends the duel immediately; 800.4 multiplayer departure cleanup is not a duel requirement. Exact raw signature retained; no live field exempted.')


def run(history, output):
    output.mkdir(parents=True, exist_ok=False)
    contract = read(CONTRACT)
    bindings = {}

    def bind(path, digest=None):
        require(path.is_file(), 'missing ' + str(path))
        value = sha(path)
        require(digest is None or value == digest, 'hash changed: ' + str(path))
        bindings[str(path)] = value
        return read(path) if path.suffix == '.json' else value

    combined = bind(history / contract['baseline']['path'], contract['baseline']['sha256'])
    retained = [r for r in combined['scenarios'] if not all(r['matches'].values())]
    require(retained == [c['before'] for c in contract['cases']], 'inventory drift')
    require(len(retained) == 15, 'inventory count')
    bind(ROOT / 'data/rules/MagicCompRules-20261106.txt', contract['rules_sha256'])
    rules = (ROOT / 'data/rules/MagicCompRules-20261106.txt').read_text()
    for section in {s for c in contract['cases'] for s in c['rules']} | {'609.3'}:
        require('\n' + section + ('. ' if section[-1].isdigit() else ' ') in rules, 'missing rule ' + section)
    runner = history / 'artifacts/devour-verified-binaries/mtg-runner'
    bind(runner, bind(runner.parent / 'manifest.json')['mtg-runner'])
    # Bind source bytes to the requested revisions without changing either tree.
    pins = read(ROOT / 'data/reference-engines.json')
    source_paths = {
        'xmage': ['Mage/src/main/java/mage/players/PlayerImpl.java',
                  'Mage/src/main/java/mage/game/GameImpl.java',
                  'Mage.Sets/src/mage/cards/d/DauthiVoidwalker.java'],
        'forge': ['forge-game/src/main/java/forge/game/GameAction.java',
                  'forge-game/src/main/java/forge/game/replacement/ReplacementHandler.java',
                  'forge-gui/res/cardsfolder/s/surgical_extraction.txt']}
    for engine, paths in source_paths.items():
        repo = history / '.tmp/references' / engine
        for path in paths:
            pinned = subprocess.check_output(['git', 'show', pins[engine]['revision'] + ':' + path], cwd=repo)
            require((repo / path).read_bytes() == pinned, 'reference source differs from pin: ' + path)
            bind(repo / path)
    native_cache = {}
    commands = []

    def execute(fixture, destination, expected=0):
        argv = [str(runner), 'rules-scenario', str(fixture), str(destination)]
        result = subprocess.run(argv, capture_output=True, text=True)
        (output / (destination.stem + '.log')).write_text(result.stdout + result.stderr)
        commands.append(dict(argv=argv, exit_code=result.returncode))
        require(result.returncode == expected, 'unexpected runner result: ' + str(fixture))
        if expected == 0:
            verify = subprocess.run([str(runner), 'rules-verify', str(destination)], capture_output=True, text=True)
            commands.append(dict(argv=[str(runner), 'rules-verify', str(destination)], exit_code=verify.returncode))
            require(verify.returncode == 0, 'replay failed')
            return read(destination)
        require(not destination.exists(), 'rejected choice wrote recording')

    rows = []
    for case in contract['cases']:
        family, name = case['family'], case['scenario']
        fixture = ROOT / case['fixture']
        bind(fixture, case['fixture_sha256'])
        prior = bind(history / case['before']['path'], case['before']['sha256'])
        fresh = execute(fixture, output / (name + '.json'))
        require(fresh['checkpoints'] == prior['checkpoints'], name + ': frozen trajectory changed')
        require(fresh['schema'] == 41, 'unexpected schema')
        natives = {}
        if case['group'] == 'supplier':
            inputs = {p.name: sha(p) for p in (ROOT / 'fixtures' / family).glob('*.json')}
            actual = projection(fresh)
            differences = {}
            for engine in ('xmage', 'forge'):
                base, receipt, digest = verify_native(engine, 'first', inputs, root=history, family=family)
                bind(base / 'receipt.json', digest)
                bind(base / 'maven.log', receipt['log_sha256'])
                bind(base / 'junit.xml', receipt['report_sha256'])
                native = bind(base / 'results' / (name + '.json'), receipt['results'][name + '.json'])
                require(actual == native['projection'], name + ': state drift')
                differences[engine] = check_diagnostics(fresh, native['native_diagnostics'], engine)['differences']
                natives[engine] = native
        else:
            if family not in native_cache:
                inputs = {p.name: sha(p) for p in (ROOT / 'fixtures' / family).glob('*.json')}
                native_cache[family] = {}
                for engine in ('xmage', 'forge'):
                    values, digest = reference_results(history, engine, inputs, family)
                    native_cache[family][engine] = values
                    base = history / 'artifacts/differential' / family / engine
                    receipt = bind(base / 'receipt.json', digest)
                    bind(history / 'artifacts/reference-tests' / (engine + '-' + family + '-adapter.log'), receipt['log_sha256'])
                    for filename, value in receipt['results'].items():
                        bind(base / filename, value)
            natives = {e: values[name + '.json'] for e, values in native_cache[family].items()}
            if family == 'surgical':
                for engine, native in natives.items():
                    surgical_diagnostics(fresh, engine, native['native_diagnostics'])
                natives = {e: n['projection'] for e, n in natives.items()}
                actual = surgical_projection(fresh)
            else:
                actual = normalize(fresh, family)
            differences = compare(actual, natives)['differences']
        progress = fresh['checkpoints'][-1]['observations'][0]['progress']
        outcome = 'Winner:' + progress['Winner'] if isinstance(progress, dict) else progress
        disposition = adjudicate(case, actual, natives, differences, outcome)
        rows.append(dict(scenario=name, family=family, before=case['before'], after=disposition,
                         actual=actual, native=natives, recording=str(output / (name + '.json'))))
    minimized = []
    for fixture in sorted((ROOT / 'fixtures/r01').glob('*.json')):
        record = execute(fixture, output / ('reduced-' + fixture.name))
        if fixture.stem.startswith('supplier'):
            prompts = [c['replacement_prompt'] for c in record['checkpoints'] if c.get('replacement_prompt')]
            # Single compulsory replacements have no prompt; overlap must preserve
            # both real alternatives and the battlefield controller as decider.
            if 'Overlap' in fixture.stem:
                departing = [p for p in prompts if p['object'] == 1 and p['from'] == 'Battlefield']
                require(len(departing) == 1 and departing[0]['actor'] == 'One'
                        and len(departing[0]['effects']) == 2, 'lost controller witness')
        minimized.append(dict(fixture=str(fixture), sha256=sha(fixture), recording=str(output / ('reduced-' + fixture.name)),
                              setup_objects=len(record['case']['setup']['objects'])))
    chooser = bind(history / contract['separate_chooser']['path'], contract['separate_chooser']['sha256'])
    for path, digest in chooser['sources'].items():
        bind(history / path, digest)
    probe = history / 'artifacts/dauthi-choice-probe/xmage/first'
    receipt = bind(probe / 'receipt.json')
    require(receipt['exit_code'] == 0 and receipt['junit'] == dict(tests=2, failures=0, errors=0, skipped=0), 'bad chooser receipt')
    bind(probe / 'maven.log', receipt['log_sha256'])
    bind(probe / 'junit.xml', receipt['report_sha256'])
    require(receipt['revision'] == pins['xmage']['revision'], 'chooser pin drift')
    for name, digest in receipt['results'].items():
        bind(probe / 'results' / name, digest)
    observed_skip = read(probe / 'results/skip.json')
    observed_choose = read(probe / 'results/choose.json')
    require(observed_skip['choice']['candidate_count'] == 1
            and observed_skip['choice']['minimum'] == 0
            and not observed_skip['after_resolution']['permission_granted']
            and observed_choose['after_resolution']['permission_granted'], 'chooser finding drift')
    skip = history / 'artifacts/dauthi-choice-probe/rust/second/skip.json'
    execute(skip, output / 'dauthi-skip.json', expected=1)
    report = dict(scope=__doc__, cases=rows, minimized=minimized, separate_chooser=chooser,
                  input_bindings=bindings, commands=commands,
                  terminal_nonapplicable=7, required_native_corrections_pending=9,
                  required_scenario_corrections_pending=8, separate_chooser_correction_pending=True,
                  acceptance_complete=False, current_integrated_engine_tested=False,
                  native_builds_run=0, shared_seal_promoted=False)
    (output / 'audit.json').write_text(json.dumps(report, indent=2) + '\n')
    return report


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--history', type=Path, default=HISTORY)
    p.add_argument('--output', type=Path, required=True)
    a = p.parse_args()
    report = run(a.history.resolve(), a.output.resolve())
    print(json.dumps({k: report[k] for k in ('terminal_nonapplicable', 'required_native_corrections_pending', 'acceptance_complete')}))
