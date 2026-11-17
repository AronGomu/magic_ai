"""Serial B01 remaining-check recipe; use an owned supervisor and fresh stages.
No windows/global input: graphical targets use empty application-local harnesses.
Stops on the first failing command, retaining every attempt through b01_native.
"""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / 'artifacts/b01-native'
PACKAGE = 'artifacts/b01-native/09-desktop-package'


def hosts(label, targets):
    command = ['python3', 'tools/run_veil_hosts.py', 'run', PACKAGE,
               str(BASE / label / 'results')]
    for target in targets:
        command += ['--target', 'test-test-' + target]
    return command


def main():
    plan = [
        ('15-m02-worker', hosts('15-m02-worker', ['m02_live'])),
        ('16-loyalty-worker', hosts('16-loyalty-worker', ['veil_loyalty_live'])),
        ('17-local-forms', hosts('17-local-forms', ['decision_forms', 'm01_forms', 'm03b', 'm03c_forms', 'veil_forms'])),
        ('18-local-gui', hosts('18-local-gui', ['client_gui', 'gui', 'play_gui', 'replay_process_gui'])),
        ('19-session-base', ['cargo', 'test', '--locked', '--offline', '-j', '1', '-p', 'mtg-runner',
                             '--test', 'session', '--message-format=json', '--', '--skip', 'b01_seed_', '--test-threads=1']),
    ]
    matrix = ['python3', 'tools/verify_b01_featured.py', '--package',
              'artifacts/b01-native/10-coupled-build/receipt.json', '--output', str(BASE / '20-cli-matrix/results')]
    for folder, seed, chooser in [('04-seed7-one', 7, 'One'), ('05-seed7-two', 7, 'Two'),
                                 ('07-seed17-one', 17, 'One'), ('08-seed17-two', 17, 'Two')]:
        matrix += ['--headless', str(BASE / folder / 'sessions' / f'b01-seed-{seed}-chooser-{chooser}-headless.json')]
    plan += [('20-cli-matrix', matrix), ('21-fmt', ['cargo', 'fmt', '--all', '--check']),
             ('22-whitespace', ['git', 'diff', '--check'])]
    receipt_path = BASE / 'finish-supervisor/receipt.json'
    assert not receipt_path.exists()
    assert all(not (BASE / label).exists() for label, _ in plan)
    receipt = dict(recipe_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
                   commands=[], passed=False)
    try:
        for label, command in plan:
            argv = ['python3', 'tools/b01_native.py', '--output', str(BASE / label), '--', *command]
            row = dict(stage=label, command=argv)
            receipt['commands'].append(row)
            receipt_path.write_text(json.dumps(receipt, indent=2) + '\n')
            print('Starting ' + label, flush=True)
            row['exit_code'] = subprocess.run(argv, cwd=ROOT).returncode
            if row['exit_code']:
                return row['exit_code']
        receipt['passed'] = True
        return 0
    finally:
        receipt_path.write_text(json.dumps(receipt, indent=2) + '\n')


if __name__ == '__main__':
    sys.exit(main())
