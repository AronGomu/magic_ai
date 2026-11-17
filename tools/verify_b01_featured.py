"""Verify one B01 seeded session case using its frozen current-source runner.

Fresh output only. Re-run the actual CLI twice, verify all exports, retain failures.
This establishes supported-engine development evidence, never deck qualification.
"""
import argparse
import copy
import hashlib
import json
import os
from pathlib import Path
import subprocess


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(args):
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=False)
    package_path = args.package.resolve()
    package = json.loads(package_path.read_text())
    receipt = dict(scope='B01 current-source development CLI/session parity; no qualification',
                   package_sha256=sha(package_path), verifier_sha256=sha(Path(__file__)),
                   commands=[], inputs={}, passed=False)
    env = {k: v for k, v in os.environ.items() if k not in ('DISPLAY', 'WAYLAND_DISPLAY')}

    def command(label, argv):
        row = dict(command=list(map(str, argv)), expected_exit=0)
        receipt['commands'].append(row)
        log = out / (label + '.log')
        with log.open('x') as output:
            result = subprocess.run(row['command'], env=env, stdout=output,
                                    stderr=subprocess.STDOUT, timeout=180)
        row.update(exit_code=result.returncode, log_sha256=sha(log))
        assert result.returncode == 0, row

    try:
        assert package['exit_code'] == 0 and package['sources_unchanged']
        bins = [(name, binding) for name, binding in package['executables'].items()
                if binding['artifact']['target']['name'] == 'mtg-runner'
                and not binding['artifact']['profile']['test']]
        assert len(bins) == 1
        name, binding = bins[0]
        runner = package_path.parent / name
        assert sha(runner) == binding['sha256']
        receipt['runner'] = dict(path=str(runner), sha256=sha(runner))
        source_root = Path(__file__).resolve().parents[1]
        assert all(sha(source_root / name) == digest
                   for name, digest in package['sources'].items())
        headless = args.headless.resolve()
        receipt['inputs'][str(headless)] = sha(headless)
        reference = json.loads(headless.read_text())
        config = reference['config']
        assert config['setup']['seed'] in [7, 17]
        assert config['setup']['first_chooser'] in ['One', 'Two']
        receipt['case'] = config['setup']
        config_path = out / 'config.json'
        config_path.write_text(json.dumps(config, indent=2) + '\n')
        receipt['config_sha256'] = sha(config_path)
        a, b = out / 'cli-first.json', out / 'cli-repeat.json'
        command('cli-first', [runner, 'controlled-match', config_path, a])
        command('cli-repeat', [runner, 'controlled-match', config_path, b])
        assert a.read_bytes() == b.read_bytes(), 'CLI re-execution changed recording bytes'
        assert json.loads(a.read_text()) == reference, 'CLI differs from library headless match'
        command('cli-verify', [runner, 'match-verify', a])
        seed, chooser = config['setup']['seed'], config['setup']['first_chooser']
        for human in ['One', 'Two']:
            paths = [headless.parent / f'featured-seed-{seed}-chooser-{chooser}-{human}-inspection-{flag}.json'
                     for flag in ['false', 'true']]
            assert paths[0].read_bytes() == paths[1].read_bytes(), 'Inspection changed bytes'
            for path in paths:
                receipt['inputs'][str(path)] = sha(path)
                command(path.stem, [runner, 'match-verify', path])
                record = copy.deepcopy(json.loads(path.read_text()))
                assert record['config'] == config
                assert len(record['events']) == len(reference['events'])
                for actual, expected in zip(record['events'], reference['events']):
                    if 'Game' in actual:
                        assert 'human/bot' in actual['Game']['case']['source']['engine']
                        actual['Game']['case']['source'] = expected['Game']['case']['source']
                        actual['Game']['case']['name'] = expected['Game']['case']['name']
                assert record == reference, 'Human host changed decisions/checkpoints/seed/result'
        assert reference['result']['winner'] is not None and reference['result']['games'] >= 2
        receipt.update(passed=True, result=reference['result'],
                       cli_sha256=sha(a), exact_cli_repeat=True,
                       human_inspection_byte_equality=True,
                       human_headless_equality='Only explicit human provenance normalized in memory')
    except BaseException as error:
        receipt['failure'] = dict(type=type(error).__name__, message=str(error))
        raise
    finally:
        (out / 'receipt.json').write_text(json.dumps(receipt, indent=2) + '\n')
    print(json.dumps(dict(output=str(out), passed=receipt['passed'])))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--package', type=Path, required=True)
    parser.add_argument('--headless', type=Path, action='append', required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=False)
    matrix = dict(cases=[], passed=False)
    try:
        assert len({p.stem for p in args.headless}) == len(args.headless)
        for headless in args.headless:
            case = argparse.Namespace(package=args.package, headless=headless,
                                      output=args.output / headless.stem)
            run(case)
            matrix['cases'].append(str(case.output))
        matrix['passed'] = True
    except BaseException as error:
        matrix['failure'] = dict(type=type(error).__name__, message=str(error))
        raise
    finally:
        (args.output / 'matrix.json').write_text(json.dumps(matrix, indent=2) + '\n')
