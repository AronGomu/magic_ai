"""Finish the local radiation checkpoint with serial builds and exclusive outputs.

Run only after the workspace test command has completed successfully. Failures
and prior output directories are retained; this script does not overwrite them.
"""
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path
from compare_damage_scenarios import ROOT, sha


def main():
    directory = ROOT/'artifacts/radiation-local'
    journal = directory/'commands.json'
    commands = json.loads(journal.read_text())
    workspace = directory/'workspace-first.log'
    text = workspace.read_text()
    assert sum(map(int,re.findall(r'test result: ok\. (\d+) passed',text))) == 606
    assert 'FAILED' not in text and 'Doc-tests mtg_runner' in text
    assert not any(c['log'] == str(workspace.relative_to(ROOT)) for c in commands)
    commands.append({'command':'cargo test --workspace --all-features','exit_code':0,'log':str(workspace.relative_to(ROOT)),'sha256':sha(workspace)})

    def save():
        journal.write_text(json.dumps(commands,indent=2)+'\n')

    def run(label,args):
        log = directory/(label+'.log')
        print('Starting '+label,flush=True)
        with log.open('xb') as out:
            result = subprocess.run(args,cwd=ROOT,stdout=out,stderr=subprocess.STDOUT)
        commands.append({'args':list(map(str,args)),'exit_code':result.returncode,'log':str(log.relative_to(ROOT)),'sha256':sha(log)})
        save()
        result.check_returncode()
        print('Passed '+label,flush=True)

    save()
    run('format-first',['cargo','fmt','--all','--check'])
    run('clippy-first',['cargo','clippy','--workspace','--all-targets','--all-features','--','-D','warnings'])
    run('build-first',['cargo','build','--workspace','--all-targets','--all-features'])
    frozen = ROOT/'artifacts/radiation-verified-binaries'
    frozen.mkdir(exist_ok=False)
    paths = [ROOT/'target/debug'/name for name in ('mtg-runner','mtg-desktop','mtg-play','mtg-replay-viewer')]
    paths += [ROOT/'target/debug/examples'/name for name in ('radiation_content_hashes','radiation_fixtures')]
    for source in paths:
        shutil.copy2(source,frozen/source.name)
    (frozen/'manifest.json').write_text(json.dumps({p.name:sha(frozen/p.name) for p in paths},indent=2)+'\n')
    run('fixtures-first',[str(frozen/'radiation_fixtures'),'fixtures/radiation'])
    run('upgrade-first',[sys.executable,'tools/verify_radiation_upgrade.py'])
    run('views-first',[sys.executable,'tools/verify_radiation_local.py'])
    run('python-first',[sys.executable,'-m','unittest','discover','-s','tools','-p','test_*.py'])


if __name__ == '__main__':
    main()
