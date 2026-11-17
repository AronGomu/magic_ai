"""Retain one serial B01 command, source archive, output and executable hashes.

No GUI/window/global input. Use a fresh output per invocation, including retries.
Cargo JSON artifact messages allow exact executable copies to survive rebuilds.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import tarfile
import time

ROOT = Path(__file__).resolve().parents[1]


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def sources():
    paths = sorted((ROOT / 'crates').rglob('*.rs'))
    paths += sorted((ROOT / 'crates').rglob('Cargo.toml'))
    paths += [ROOT / 'Cargo.toml', ROOT / 'Cargo.lock', Path(__file__)]
    paths += sorted(p for p in (ROOT / 'fixtures').rglob('*') if p.is_file())
    return {str(p.relative_to(ROOT)): sha(p) for p in paths}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('command', nargs=argparse.REMAINDER)
    args = parser.parse_args()
    command = args.command
    if command[:1] == ['--']:
        command = command[1:]
    if not command:
        parser.error('a command is required')
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=False)
    def interrupted(signum, _frame):
        raise SystemExit(128 + signum)

    signal.signal(signal.SIGTERM, interrupted)
    before = sources()
    with tarfile.open(out / 'source.tar.gz', 'w:gz') as archive:
        for name in before:
            archive.add(ROOT / name, arcname=name, recursive=False)
    env = {k: v for k, v in os.environ.items()
           if k not in ('DISPLAY', 'WAYLAND_DISPLAY')}
    env['QT_QPA_PLATFORM'] = 'offscreen'
    for name in ['MAGIC_GUI_ARTIFACTS', 'MAGIC_IMPORT_GUI_ARTIFACTS', 'MAGIC_LIVE_GUI_ARTIFACTS']:
        env[name] = str(out / name.lower())
    env['CARGO_BUILD_JOBS'] = '1'
    env['CARGO_TARGET_DIR'] = '/home/aron/Projects/Magic_AI/target'
    env['MAGIC_SESSION_ARTIFACTS'] = str(out / 'sessions')
    env['MAGIC_P03_ARTIFACTS'] = str(out / 'p03-worker')
    env['MAGIC_B01_WORKER_ARTIFACTS'] = str(out / 'b01-worker')
    receipt = dict(command=command, cwd=str(ROOT), sources=before,
                   source_archive_sha256=sha(out / 'source.tar.gz'),
                   environment={k: env[k] for k in env if k.startswith(('CARGO_', 'MAGIC_'))},
                   isolation='DISPLAY/WAYLAND_DISPLAY removed; engine tests or empty application-local egui surfaces only; no native windows, host focus or global input',
                   started=time.time(), executables={}, exit_code=143)
    receipt['command_inputs'] = {arg: sha(Path(arg)) for arg in command if Path(arg).is_file()}
    (out / 'context.json').write_text(json.dumps(receipt, indent=2) + '\n')
    try:
        with (out / 'stdout.log').open('x') as stdout, (out / 'stderr.log').open('x') as stderr:
            result = subprocess.run(command, cwd=ROOT, env=env, stdout=stdout, stderr=stderr)
        receipt['exit_code'] = result.returncode
        for line in (out / 'stdout.log').read_text().splitlines():
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if row.get('reason') != 'compiler-artifact' or not row.get('executable'):
                continue
            src = Path(row['executable'])
            digest = sha(src)
            dest = out / 'binaries' / (src.name + '-' + digest[:16])
            dest.parent.mkdir(exist_ok=True)
            if not dest.exists():
                shutil.copy2(src, dest)
            receipt['executables'][str(dest.relative_to(out))] = dict(sha256=digest, artifact=row)
        receipt['sources_unchanged'] = before == sources()
    finally:
        receipt['sources_unchanged'] = before == sources()
        receipt['finished'] = time.time()
        for name in ('stdout.log', 'stderr.log'):
            receipt[name + '_sha256'] = sha(out / name)
        (out / 'receipt.json').write_text(json.dumps(receipt, indent=2) + '\n')
    print(json.dumps(dict(output=str(out), exit_code=receipt['exit_code'], sources_unchanged=receipt['sources_unchanged'])))
    return receipt['exit_code'] or (0 if receipt['sources_unchanged'] else 1)


if __name__ == '__main__':
    raise SystemExit(main())
