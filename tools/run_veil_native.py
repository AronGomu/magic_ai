"""Veil native qualification preparation. Requires exclusive BUILD for run."""
import argparse
from pathlib import Path
from run_m02_native import prepare, run
if __name__ == '__main__':
    p=argparse.ArgumentParser()
    p.add_argument('action', choices=['prepare','run'])
    p.add_argument('output', type=Path)
    p.add_argument('--engine', choices=['forge','xmage'])
    p.add_argument('--attempt')
    a=p.parse_args()
    if a.action == 'prepare': prepare(a.output.resolve())
    else:
        if not a.engine or not a.attempt: p.error('run requires --engine and --attempt')
        raise SystemExit(run(a.output.resolve(),a.engine,a.attempt,'veil','MagicAiVeilTest'))
