"""Run an already-built M02 core probe, retaining a frozen binary and all failures.
Compilation requires BUILD; this tool never builds. The subprocess has no display.
"""
import argparse, os, shutil, subprocess, time
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from prepare_r01_native import save


def run(binary, output):
    output.mkdir(parents=True, exist_ok=False)
    frozen = output / 'core-tests'
    shutil.copy2(binary, frozen)
    command = [str(frozen), 'm02_shared_native_mechanic_traces', '--exact', '--nocapture']
    # Use the full module name; Rust's --exact does not accept a substring.
    command[1] = 'game::countering::shared_native_tests::m02_shared_native_mechanic_traces'
    env = {k: v for k, v in os.environ.items() if k not in ('DISPLAY', 'WAYLAND_DISPLAY')}
    shutil.copytree(ROOT/'fixtures/m02-native/scenarios',output/'inputs')
    env['MAGIC_M02_NATIVE_INPUTS']=str(output/'inputs')
    env['MAGIC_M02_NATIVE_RUST'] = str(output / 'results')
    context = dict(command=command, cwd=str(ROOT), binary_sha256=sha(frozen),
                   input_sha256={p.name: sha(p) for p in (ROOT/'fixtures/m02-native/scenarios').glob('*.json')})
    save(output/'context.json', context)
    start = time.time()
    with (output/'tests.log').open('x') as log:
        result = subprocess.run(command, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    outputs = {p.name: sha(p) for p in (output/'results').glob('*.json')}
    receipt = dict(**context, exit_code=result.returncode, seconds=time.time()-start,
                   log_sha256=sha(output/'tests.log'), results=outputs)
    save(output/'receipt.json', receipt)
    return result.returncode or (0 if outputs.keys() == context['input_sha256'].keys() else 1)

if __name__ == '__main__':
    p=argparse.ArgumentParser();p.add_argument('binary',type=Path);p.add_argument('output',type=Path);a=p.parse_args()
    raise SystemExit(run(a.binary.resolve(),a.output.resolve()))
