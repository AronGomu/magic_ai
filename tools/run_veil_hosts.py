"""Serial U02 helper/client/test packaging and isolated execution. Fresh paths only.
GUI tests use application-local egui surfaces; no native windows or host input.
"""
import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import time
from compare_damage_scenarios import ROOT, sha
from prepare_r01_native import save


def sources():
    files = sorted((ROOT/'crates').rglob('*.rs')) + sorted((ROOT/'crates').rglob('Cargo.toml'))
    files += [ROOT/'Cargo.toml', ROOT/'Cargo.lock']
    return {str(p.relative_to(ROOT)): sha(p) for p in files}


def environment():
    env = {k:v for k,v in os.environ.items() if k not in ('DISPLAY', 'WAYLAND_DISPLAY')}
    env['QT_QPA_PLATFORM'] = 'offscreen'
    return env


def commands():
    return [
        ['cargo', 'build', '--locked', '--offline', '-j', '1', '-p', 'mtg-desktop', '--features', 'gui-tests', '--bins', '--message-format=json'],
        ['cargo', 'test', '--locked', '--offline', '-j', '1', '-p', 'mtg-desktop', '--features', 'gui-tests', '--tests', '--no-run', '--message-format=json'],
    ]


def outcome(name, log, exit_code):
    counts = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;', log)
    # These are child executables intentionally launched by passing U02
    # supervisor tests, never skipped behavior/acceptance cases.
    ignored=set(re.findall(r'^test (\S+) \.\.\. ignored, child-only fixture; reexecuted by supervisor tests$',log,re.M))
    child_names={'blocked_replay_child','cpu_child','disconnected_child','human_child','mismatched_build_child','partial_export_child','published_export_child','stale_child'}
    allowed={'worker_process::tests::'+n for n in child_names} if name in {'test-lib-mtg_desktop','test-test-m01_live','test-test-m02_live','test-test-m03b_live','test-test-veil_live','test-test-veil_loyalty_live'} else set()
    rows=re.findall(r'^test (\S+) \.\.\. ok$',log,re.M)
    passed = exit_code==0 and len(counts)==1 and ignored==allowed and int(counts[0][1])==len(allowed) and int(counts[0][0])==len(rows)==len(set(rows))
    return dict(passed=passed, tests_passed=int(counts[0][0]) if counts else 0, child_fixture_dispositions=sorted(allowed))


def build(out):
    out.mkdir(parents=True, exist_ok=False)
    before = sources()
    receipt = dict(sources=before, commands=commands(), cwd=str(ROOT), builds=[], binaries={}, runner_sha256=sha(Path(__file__)))
    shutil.copy2(Path(__file__), out/'runner.py')
    for index, command in enumerate(commands()):
        log = out/f'build-{index}.jsonl'
        err = out/f'build-{index}.stderr'
        with log.open('x') as stdout, err.open('x') as stderr:
            result = subprocess.run(command, cwd=ROOT, env=environment(), stdout=stdout, stderr=stderr)
        rows = [json.loads(line) for line in log.read_text().splitlines() if line.startswith('{')]
        receipt['builds'].append(dict(exit_code=result.returncode, log_sha256=sha(log), stderr_sha256=sha(err)))
        if result.returncode or not any(r.get('reason')=='build-finished' and r.get('success') is True for r in rows):
            save(out/'receipt.json', receipt)
            return 1
        for row in rows:
            if row.get('reason')!='compiler-artifact' or not row.get('executable') or '/mtg-desktop#' not in row.get('package_id',''):
                continue
            name = ('test-' if row['profile']['test'] else 'client-') + '-'.join(row['target']['kind']) + '-' + row['target']['name']
            dest = out/name
            if dest.exists():
                assert sha(dest)==sha(Path(row['executable'])), 'paired client changed during test build'
                receipt['binaries'][name]['artifact']=row
                continue
            shutil.copy2(row['executable'], dest)
            dest.chmod(0o555)
            receipt['binaries'][name] = dict(sha256=sha(dest), artifact=row)
    receipt['sources_unchanged'] = sources()==before
    save(out/'receipt.json', receipt)
    return 0 if receipt['sources_unchanged'] else 1


def run(frozen, out, selected=None):
    out.mkdir(parents=True, exist_ok=False)
    package = json.loads((frozen/'receipt.json').read_text())
    assert package['sources_unchanged'] and package['sources']==sources()
    assert package['runner_sha256']==sha(Path(__file__))==sha(frozen/'runner.py')
    assert len(package['builds'])==2 and all(b['exit_code']==0 for b in package['builds'])
    assert package['commands']==commands()
    clients={'mtg-desktop','mtg-desktop-worker','mtg-play','mtg-replay-viewer'}
    expected={prefix+'bin-'+name for name in clients for prefix in ('client-','test-')}
    expected|={'test-test-'+p.stem for p in (ROOT/'crates/mtg-desktop/tests').glob('*.rs')}
    expected.add('test-lib-mtg_desktop')
    assert set(package['binaries'])==expected, 'incomplete paired client/helper/test package'
    inventory={}
    for index in range(2):
        rows=[json.loads(line) for line in (frozen/f'build-{index}.jsonl').read_text().splitlines() if line.startswith('{')]
        assert any(r.get('reason')=='build-finished' and r.get('success') is True for r in rows)
        for row in rows:
            if row.get('reason')=='compiler-artifact' and row.get('executable') and '/mtg-desktop#' in row.get('package_id',''):
                name=('test-' if row['profile']['test'] else 'client-')+'-'.join(row['target']['kind'])+'-'+row['target']['name']
                inventory[name]=row
    assert {k:v['artifact'] for k,v in package['binaries'].items()}==inventory

    for index, binding in enumerate(package['builds']):
        assert binding['log_sha256']==sha(frozen/f'build-{index}.jsonl')
        assert binding['stderr_sha256']==sha(frozen/f'build-{index}.stderr')
    for name, binding in package['binaries'].items():
        assert binding['sha256']==sha(frozen/name)
    helper = frozen/'client-bin-mtg-desktop-worker'
    assert helper.name in package['binaries']
    env = environment()
    env['MAGIC_DESKTOP_WORKER'] = str(helper)
    env['MAGIC_VEIL_LOYALTY_LIVE_ARTIFACTS'] = str(out/'loyalty-recordings')
    env['MAGIC_VEIL_LIVE_ARTIFACTS'] = str(out/'veil-recordings')
    env['MAGIC_M03B_LIVE_ARTIFACTS'] = str(out/'siege-recordings')
    selected=set(selected) if selected else {name for name in package['binaries'] if name.startswith('test-')}
    assert selected <= set(package['binaries']) and all(name.startswith('test-') for name in selected)
    receipt = dict(selected_targets=sorted(selected), package_sha256=sha(frozen/'receipt.json'), helper_sha256=sha(helper), tests={}, focus_isolation='No DISPLAY/WAYLAND_DISPLAY; empty application-local egui surface; engine transport input only; no host window/input/workspace changes.')
    save(out/'context.json', receipt)
    failed = False
    for name, binding in sorted(package['binaries'].items()):
        if name not in selected:
            continue
        print('Executing '+name, flush=True)
        command = [str(frozen/name), '--test-threads=1']
        start = time.time()
        log = out/(name+'.log')
        with log.open('x') as stdout:
            result = subprocess.run(command, cwd=ROOT, env=env, stdout=stdout, stderr=subprocess.STDOUT)
        result_fields=outcome(name,log.read_text(),result.returncode)
        passed=result_fields['passed']
        folder='siege-recordings' if name=='test-test-m03b_live' else 'veil-recordings' if name=='test-test-veil_live' else 'loyalty-recordings' if name=='test-test-veil_loyalty_live' else None
        exports={str(p.relative_to(out)):sha(p) for p in (out/folder).rglob('*') if p.is_file()} if folder else {}
        receipt['tests'][name] = dict(exports=exports,command=command, binary_sha256=binding['sha256'], exit_code=result.returncode, seconds=time.time()-start, log_sha256=sha(log), **result_fields)
        failed |= not passed
        save(out/(name+'.receipt.json'), receipt['tests'][name])
    receipt['sources_unchanged'] = sources()==package['sources']
    receipt['binaries_unchanged'] = all(sha(frozen/name)==binding['sha256'] for name,binding in package['binaries'].items())
    receipt['binaries_unchanged']=all(sha(frozen/name)==item['sha256'] for name,item in package['binaries'].items())
    receipt['all_passed'] = not failed and receipt['sources_unchanged'] and receipt['binaries_unchanged'] and receipt['binaries_unchanged']
    save(out/'receipt.json', receipt)
    return 0 if receipt['all_passed'] else 1


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('action', choices=['build','run'])
    parser.add_argument('path', type=Path)
    parser.add_argument('output', type=Path, nargs='?')
    parser.add_argument('--target',action='append')
    args = parser.parse_args()
    destination = args.path if args.action=='build' else args.output
    existed = destination.exists() if destination else False
    destination = args.path if args.action=='build' else args.output
    existed = destination.exists() if destination else False
    try:
        status = build(args.path.resolve()) if args.action=='build' else run(args.path.resolve(), args.output.resolve(),args.target)
    except Exception as error:
        destination = args.path if args.action=='build' else args.output
        if not existed and destination and destination.is_dir() and not (destination/'failure.json').exists():
            save(destination/'failure.json', dict(accepted=False,error=type(error).__name__,message=str(error)))
        raise
    raise SystemExit(status)
