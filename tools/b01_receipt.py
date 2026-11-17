"""Freeze the completed B01 attempt inventory and copy exact receipts for review.
Run only after all native commands have finished; existing outputs are rejected.
"""
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]
NATIVE = ROOT / 'artifacts/b01-native'
OUT = ROOT / 'docs/b01-validation'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    required = ['04-seed7-one', '05-seed7-two', '06-clippy', '07-seed17-one',
                '08-seed17-two', '09-desktop-build', '10-coupled-build',
                '11-worker-featured', '12-u02-worker', '14-veil-worker',
                '15-m02-worker', '16-loyalty-worker', '17-local-forms',
                '18-local-gui', '19-session-base', '20-cli-matrix', '21-fmt', '22-whitespace']
    for name in required:
        receipt = json.loads((NATIVE / name / 'receipt.json').read_text())
        assert receipt['exit_code'] == 0 and receipt['sources_unchanged'], name
        assert all(sha(ROOT / p) == h for p, h in receipt['sources'].items()), name
    assert json.loads((NATIVE / 'finish-supervisor/receipt.json').read_text())['passed']
    matrix = json.loads((NATIVE / '20-cli-matrix/results/matrix.json').read_text())
    assert matrix['passed'] and len(matrix['cases']) == 4
    assert json.loads((NATIVE / 'release.json').read_text())['owned_native_processes'] == []
    OUT.mkdir(exist_ok=False)
    receipts = OUT / 'receipts'
    receipts.mkdir()
    stages = {}
    for path in sorted(NATIVE.glob('*/receipt.json')):
        relative = path.relative_to(NATIVE)
        data = json.loads(path.read_text())
        dest = receipts / ('-'.join(relative.parts))
        shutil.copy2(path, dest)
        stages[path.parent.name] = dict(receipt=str(dest.relative_to(ROOT)), sha256=sha(dest))
        if 'exit_code' in data:
            stages[path.parent.name].update(command=data['command'], exit_code=data['exit_code'],
                                            sources_unchanged=data.get('sources_unchanged'))
            log = path.parent / 'stdout.log'
            if log.exists():
                rows = re.findall(r'test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored;', log.read_text())
                stages[path.parent.name]['completed_test_targets'] = [
                    dict(status=s, passed=int(p), failed=int(f), ignored=int(i)) for s, p, f, i in rows]
    for path in sorted(NATIVE.glob('*/results/receipt.json')):
        dest = receipts / ('-'.join(path.relative_to(NATIVE).parts))
        shutil.copy2(path, dest)
        stages[path.parent.parent.name]['executed_results'] = dict(path=str(dest.relative_to(ROOT)), sha256=sha(dest),
                                                                 results=json.loads(path.read_text()))
    for path in sorted(NATIVE.glob('*/results/*.receipt.json')) + sorted(NATIVE.glob('20-cli-matrix/results/*/receipt.json')):
        dest = receipts / ('-'.join(path.relative_to(NATIVE).parts))
        shutil.copy2(path, dest)
    for path in [NATIVE / '20-cli-matrix/results/matrix.json', NATIVE / 'finish-supervisor/receipt.json']:
        if path.exists():
            shutil.copy2(path, receipts / ('-'.join(path.relative_to(NATIVE).parts)))
    for path in [NATIVE / 'coupled-policy-proof.json', NATIVE / 'policy-libraries/receipt.json']:
        dest = receipts / ('-'.join(path.relative_to(NATIVE).parts))
        if not dest.exists():
            shutil.copy2(path, dest)
    inventory = {str(p.relative_to(ROOT)): sha(p) for p in sorted(NATIVE.rglob('*')) if p.is_file()}
    (NATIVE / 'manifest.json').write_text(json.dumps(inventory, indent=2) + '\n')
    # No compilation here. Record toolchain identity and the precise final sources.
    rustc = subprocess.check_output(['rustc', '-Vv'], text=True)
    sources = sorted((ROOT / 'crates').rglob('*.rs')) + sorted((ROOT / 'crates').rglob('Cargo.toml'))
    sources += [ROOT / 'Cargo.toml', ROOT / 'Cargo.lock']
    source_map = {str(p.relative_to(ROOT)): sha(p) for p in sources}
    (OUT / 'source-files.json').write_text(json.dumps(source_map, indent=2) + '\n')
    summary = dict(scope='B01 bounded development fixture; zero card/deck qualification',
                   accepted_main=subprocess.check_output(['git', 'rev-parse', 'c7c5965'], text=True).strip(), source_base_commit=subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip(),
                   rustc=rustc, receipt_generator_sha256=sha(Path(__file__)), stages=stages, source_manifest_sha256=sha(OUT / 'source-files.json'),
                   frozen_inventory='artifacts/b01-native/manifest.json', frozen_inventory_sha256=sha(NATIVE / 'manifest.json'),
                   all_frozen_files=len(inventory), same_compiled_policy_proof=json.loads((NATIVE / 'coupled-policy-proof.json').read_text()),
                   focus='No native windows, host focus/workspace changes or global input; empty application-local egui harnesses only',
                   failures=['01: compile failure from old Siege test policy constructors, fixed',
                             '02: SIGTERM interrupted broad command; partial tests not suite acceptance',
                             '03: deliberately interrupted to split long seeded gate without dropping cases',
                             '13: SIGTERM interrupted grouped hosts during VEIL; individual M01/Siege receipts retained; remaining checks rerun separately'],
                   pending=['Full uninterrupted workspace test run not claimed', 'Manual native-window human session not performed',
                            'Whole-card/deck qualification and remaining Q01 obligations unchanged', 'Parent integration/review pending'])
    (OUT / 'receipt.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(json.dumps(dict(output=str(OUT), frozen_files=len(inventory))))


if __name__ == '__main__':
    main()
