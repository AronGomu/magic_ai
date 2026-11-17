"""Fresh, focus-safe command receipt for M02 checks; preserves failing output."""
import argparse,os,subprocess,time
from pathlib import Path
from compare_damage_scenarios import ROOT,sha
from prepare_r01_native import save
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('output',type=Path);p.add_argument('command',nargs=argparse.REMAINDER);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
 command=a.command[1:] if a.command[0]=='--' else a.command
 env={k:v for k,v in os.environ.items() if k not in ('DISPLAY','WAYLAND_DISPLAY')};env['QT_QPA_PLATFORM']='offscreen'
 start=time.time();context=dict(command=command,cwd=str(ROOT),focus_isolation='No host display sockets; headless/local test events only',source_head=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip());save(out/'context.json',context)
 with (out/'check.log').open('x') as log:r=subprocess.run(command,cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
 save(out/'execution.json',dict(exit_code=r.returncode,seconds=time.time()-start))
 save(out/'receipt.json',dict(**context,exit_code=r.returncode,seconds=time.time()-start,log_sha256=sha(out/'check.log')));print((out/'check.log').read_text()[-6500:]);raise SystemExit(r.returncode)
