"""Freeze binaries actually named in a completed Cargo test log and source inputs."""
import argparse
import json
import re
import shutil
from pathlib import Path
from compare_damage_scenarios import ROOT,sha
from prepare_r01_native import save
from run_veil_hosts import sources


def freeze(run,out):
    out.mkdir(parents=True,exist_ok=False)
    log=(run/'check.log').read_text()
    receipt=json.loads((run/'receipt.json').read_text())
    binaries=set(re.findall(r'Running .*?\((target/[^)]+)\)',log))
    binaries|={'target/debug/mtg-desktop-worker'}
    rows={}
    for path in sorted(binaries):
        source=ROOT/path
        if not source.is_file():raise ValueError('missing executed binary '+path)
        frozen=out/'binaries'/path;frozen.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(source,frozen)
        rows[path]=sha(frozen)
    inputs=sources()
    for directory in ['fixtures','data']:
        for p in (ROOT/directory).rglob('*'):
            if p.is_file():inputs[str(p.relative_to(ROOT))]=sha(p)
    for f,h in inputs.items():
        p=out/'source'/f;p.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(ROOT/f,p)
        assert sha(p)==h
    counts=[tuple(map(int,m)) for m in re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;',log)]
    save(out/'receipt.json',dict(command_receipt_sha256=sha(run/'receipt.json'),log_sha256=sha(run/'check.log'),exit_code=receipt['exit_code'],tests_passed=sum(p for p,i in counts),ignored_child_entrypoints=sum(i for p,i in counts),binaries=rows,source_sha256=inputs,freezer_sha256=sha(Path(__file__))))

if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('run',type=Path);p.add_argument('output',type=Path);a=p.parse_args();freeze(a.run.resolve(),a.output.resolve())
