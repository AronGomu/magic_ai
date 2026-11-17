"""Execute an already-built feature-gated Veil integration-test binary, no build.
Requires BUILD permission to execute; isolated headless process, fresh output only.
"""
import argparse, os, shutil, subprocess, time
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from prepare_r01_native import save
TEST='veil_shared_native_traces'
INPUTS=ROOT/'fixtures/veil-native/scenarios'
PROBE=ROOT/'crates/mtg-cards/tests/veil_native.rs'
def source_paths():
    paths=[p for crate in ['mtg-core','mtg-cards'] for p in (ROOT/'crates'/crate/'src').rglob('*.rs') if p.name!='tests.rs' and not p.name.endswith('_tests.rs')]
    paths += [ROOT/p for p in ['Cargo.toml','Cargo.lock','crates/mtg-core/Cargo.toml','crates/mtg-cards/Cargo.toml','data/oracle/nameable-card-names.json']]
    return sorted(paths)
def sources():return {str(p.relative_to(ROOT)):sha(p) for p in source_paths()}
def run(build,out):
    from build_veil_probe import artifact,COMMAND
    out.mkdir(parents=True,exist_ok=False)
    try:
        from verify_veil_native import rust_build
        receipt=rust_build(build)
    except Exception as e:
        save(out/'failure.json',dict(accepted=False,error=type(e).__name__,message=str(e)));raise
    binary=build/"veil-tests"
    shutil.copytree(build,out/'build');frozen=out/'veil-tests';shutil.copy2(binary,frozen)
    shutil.copytree(INPUTS,out/'inputs');command=[str(frozen),TEST,'--exact','--nocapture']
    context=dict(build_receipt_sha256=sha(build/'receipt.json'),command=command,cwd=str(ROOT),binary_sha256=sha(frozen),input_sha256={p.name:sha(p) for p in INPUTS.glob('*.json')},source_sha256=sources(),probe_sha256=sha(PROBE))
    shutil.copy2(Path(__file__),out/'run_veil_rust.py');save(out/'context.json',context)
    env={k:v for k,v in os.environ.items() if k not in ['DISPLAY','WAYLAND_DISPLAY']}
    env.update(MAGIC_VEIL_NATIVE_INPUTS=str(out/'inputs'),MAGIC_VEIL_NATIVE_RUST=str(out/'results'))
    start=time.time()
    with (out/'tests.log').open('x') as log:r=subprocess.run(command,cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
    results={p.name:sha(p) for p in (out/'results').glob('*.json')}
    receipt=dict(**context,exit_code=r.returncode,seconds=time.time()-start,log_sha256=sha(out/'tests.log'),results=results,runner_sha256=sha(Path(__file__)),source_unchanged=sources()==context['source_sha256'] and sha(PROBE)==context['probe_sha256'])
    save(out/'receipt.json',receipt)
    return r.returncode or (0 if set(results)==set(context['input_sha256']) and receipt['source_unchanged'] else 1)
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('build',type=Path);p.add_argument('output',type=Path);a=p.parse_args();raise SystemExit(run(a.build.resolve(),a.output.resolve()))
