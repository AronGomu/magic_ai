#!/usr/bin/env python3
"""Run fresh featured-match worker-count and cancellation/recovery campaigns.

First run run_featured_matches.py. A nonempty output directory is rejected so
prior evidence is preserved. The standalone fixture and binary must still match.
"""
import argparse
import json
from pathlib import Path
import subprocess
import time

import run_featured_matches as trials
import verify_featured_match_jobs as audit


def run(output):
    root = trials.ROOT
    manifest = json.loads((root / trials.DESTINATION / 'manifest.json').read_text())
    trials.verify_manifest(manifest, verify_replays=False)
    output = output.resolve()
    output.relative_to(root)  # Proof artifacts use repository-relative paths.
    if output.exists() and any(output.iterdir()):
        raise ValueError('Use a new output directory; previous campaigns are preserved')
    output.mkdir(parents=True, exist_ok=True)
    runner = str(root / 'target/debug/mtg-runner')

    def command(name, workers):
        return [runner, 'match-gauntlet', str(root / audit.FIXTURE),
                str(output / name), str(workers), '120000']

    def campaign(name, workers, log):
        with (output / log).open('w') as stream:
            subprocess.run(command(name, workers), stdout=stream, stderr=subprocess.STDOUT, check=True)
        print(log, (output / log).read_text().strip(), flush=True)

    campaign('workers-one', 1, 'workers-one.log')
    campaign('workers-two', 2, 'workers-two.log')
    campaign('workers-one', 3, 'resume.log')
    with (output / 'interrupted.log').open('w') as stream:
        proc = subprocess.Popen(command('interrupted', 1), stdout=stream, stderr=subprocess.STDOUT)
        try:
            deadline = time.monotonic() + 180
            while not list((output / 'interrupted/receipts').glob('*.json')):
                if proc.poll() is not None:
                    raise RuntimeError('Campaign exited before cancellation')
                if time.monotonic() > deadline:
                    raise TimeoutError('Cancellation setup exceeded its external timeout')
                time.sleep(.01)
            subprocess.run([runner, 'cancel-gauntlet', str(output / 'interrupted')], check=True)
            code = proc.wait(timeout=10)
        finally:
            if proc.poll() is None:
                proc.kill()
                proc.wait()
    if code != 1:
        raise RuntimeError('Expected cancelled campaign exit status')
    saved = {p.name: trials.digest(p.read_bytes())
             for p in (output / 'interrupted/receipts').glob('*.json')}
    if not 0 < len(saved) < len(manifest['runs']):
        raise RuntimeError('Cancellation did not interrupt a partially completed campaign')
    campaign('interrupted', 3, 'interrupted-resume.log')
    (output / 'interruption.json').write_text(json.dumps({
        'first_exit_code': code, 'resume_exit_code': 0, 'preserved_receipts': saved,
    }, indent=2) + '\n')
    audit.BASE = output.relative_to(root)
    audit.verify()


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, default=trials.ROOT / audit.BASE)
    run(parser.parse_args().output)
