"""Serial current-checkout Rust build/checks with source and frozen binary receipt."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
from r02 import ROOT, read, save, sha
from build_r01_integrated import sources


def run(out, seed=None):
    out.mkdir(parents=True, exist_ok=False)
    if seed is not None:
        subprocess.run(['cp','-a','--reflink=auto',str(seed),str(out/'target')],check=True)
    before = sources(ROOT)
    env = {k:v for k,v in os.environ.items() if k not in ('DISPLAY','WAYLAND_DISPLAY','DBUS_SESSION_BUS_ADDRESS','XAUTHORITY')}
    env['CARGO_TARGET_DIR'] = str(out/'target')
    context = {'source_head': subprocess.check_output(['git','rev-parse','HEAD'], text=True).strip(),
               'sources': before, 'isolation': 'headless; no display, input or workspace operations', 'target': env['CARGO_TARGET_DIR']}
    save(out/'context.json', context)
    commands = [
        ['cargo','fmt','--all','--','--check'],
        ['cargo','build','--locked','--offline','-j1','-p','mtg-runner','--bin','mtg-runner'],
        ['cargo','test','--locked','--offline','-j1','-p','mtg-core','-p','mtg-cards','-p','mtg-replay','-p','mtg-policy','-p','mtg-runner','--lib','--message-format=json'],
        ['cargo','test','--locked','--offline','-j1','-p','mtg-runner','--test','r02','--test','session','--test','self_play','--test','decision_contract','--test','policy_routing','--message-format=json'],
        ['cargo','test','--locked','--offline','-j1','-p','mtg-cards','--test','fetchlands','--test','surveil_lands','--message-format=json'],
        ['cargo','clippy','--locked','--offline','-j1','-p','mtg-core','-p','mtg-cards','-p','mtg-replay','-p','mtg-policy','-p','mtg-runner','--all-targets','--','-D','warnings'],
    ]
    receipt = {**context, 'checks': []}
    frozen = out/'binaries'; frozen.mkdir()
    for index, command in enumerate(commands):
        with (out/f'{index}.log').open('x') as log:
            result = subprocess.run(command, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
        receipt['checks'].append({'argv': command, 'exit_code': result.returncode, 'log':f'{index}.log', 'sha256':sha(out/f'{index}.log')})
        # Freeze built runner and every executable test artifact before any later command.
        if index == 1 and (out/'target/debug/mtg-runner').exists(): shutil.copy2(out/'target/debug/mtg-runner', frozen/'mtg-runner')
        if index in (2,3,4):
            import json
            for line in (out/f'{index}.log').read_text().splitlines():
                if not line.startswith('{'): continue
                try: item = json.loads(line)
                except ValueError: continue
                if item.get('reason') == 'compiler-artifact' and item.get('executable'):
                    source = Path(item['executable']); shutil.copy2(source, frozen/source.name)
        receipt.update(source_unchanged=before == sources(ROOT), binaries={p.name:sha(p) for p in frozen.iterdir()})
        # Preserve progress even on a failing command; continue independent host checks.
        (out/'progress.json').write_text(__import__('json').dumps(receipt, indent=2)+'\n')
    save(out/'receipt.json', receipt)
    return int(not receipt['source_unchanged'] or any(c['exit_code'] for c in receipt['checks']))


if __name__ == '__main__':
    p=argparse.ArgumentParser();p.add_argument('output',type=Path);p.add_argument('--seed-target',type=Path);a=p.parse_args();raise SystemExit(run(a.output.resolve(),a.seed_target.resolve() if a.seed_target else None))
