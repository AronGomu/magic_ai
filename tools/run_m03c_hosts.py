"""Use existing U02 helper/client package with private, allowlisted headless env.

Every build/run uses a fresh empty HOME/cache/runtime directory. Harness input
stays in-process. No display, D-Bus, Xauthority or compositor socket is inherited.
"""
import argparse
import os
from pathlib import Path
import run_veil_hosts as base
from compare_damage_scenarios import sha
from prepare_r01_native import save


def execute(action, package, output, targets):
    destination=package if action=='build' else output
    # Keep the package destination uncreated for the existing create-new guard.
    isolation=destination.parent/(destination.name+'-isolation')
    isolation.mkdir(parents=True,exist_ok=False)
    for name in ['home','runtime','cache','config','data']:(isolation/name).mkdir(mode=0o700)
    env={k:os.environ[k] for k in ['PATH','LANG','LC_ALL','LD_LIBRARY_PATH'] if k in os.environ}
    env.update(HOME=str(isolation/'home'),XDG_RUNTIME_DIR=str(isolation/'runtime'),XDG_CACHE_HOME=str(isolation/'cache'),XDG_CONFIG_HOME=str(isolation/'config'),XDG_DATA_HOME=str(isolation/'data'),QT_QPA_PLATFORM='offscreen',CARGO_HOME=os.environ.get('CARGO_HOME',str(Path.home()/'.cargo')),RUSTUP_HOME=os.environ.get('RUSTUP_HOME',str(Path.home()/'.rustup')))
    save(isolation/'context.json',dict(environment=env,wrapper_sha256=sha(Path(__file__)),base_sha256=sha(Path(base.__file__)),mechanism='Empty private application-local Harness surfaces and local input only; no host display/input/workspace endpoints'))
    base.environment=lambda:dict(env)
    result=base.build(package) if action=='build' else base.run(package,output,targets)
    save(isolation/'receipt.json',dict(exit_code=result,package_receipt_sha256=sha(destination/'receipt.json'),wrapper_sha256=sha(Path(__file__))))
    return result

if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('action',choices=['build','run']);p.add_argument('package',type=Path);p.add_argument('output',type=Path,nargs='?');p.add_argument('--target',action='append');a=p.parse_args()
    raise SystemExit(execute(a.action,a.package.resolve(),a.output.resolve() if a.output else None,a.target))
