"""Finite, allowlisted command driver for u02_x11_window's private display.

Commands and results stay under the fresh receipt directory. No host display,
external shell command, arbitrary executable, or global input is supported.
"""
import argparse
import json
from pathlib import Path
import time
import traceback
from u02_x11_window import Session

p=argparse.ArgumentParser()
p.add_argument('--output',required=True)
p.add_argument('--tools',required=True)
p.add_argument('--frozen',required=True)
a=p.parse_args()
s=Session(a.output,a.tools,a.frozen)
try:
    s.start()
    (s.out/'ready').write_text('private display ready\n')
    deadline=time.monotonic()+3600
    while time.monotonic()<deadline:
        commands=sorted((s.out/'commands').glob('*.json'))
        for command in commands:
            result=s.out/'results'/command.name
            if result.exists():continue
            q=json.loads(command.read_text())
            try:
                op=q['op'];name=q.get('name')
                if op=='launch':value=s.launch(name,q['binary'],q.get('args',[]))
                elif op=='capture':value=str(s.capture(name,q['label']))
                elif op=='click':value=s.click(name,q['x'],q['y'])
                elif op=='text':value=s.text(name,q['text'])
                elif op=='close':value=s.close(name)
                elif op=='stall':value=s.stop_worker(name)
                elif op=='workers':value=s.workers(name)
                elif op=='quit':value=None
                else:raise ValueError('operation not allowlisted')
                result.write_text(json.dumps({'ok':True,'value':value})+'\n')
                if op=='quit':raise SystemExit(0)
            except Exception:
                error=traceback.format_exc();s.log('command-failure',command=q,error=error)
                result.write_text(json.dumps({'ok':False,'error':error})+'\n')
        time.sleep(.05)
    raise TimeoutError('finite private-display deadline expired')
finally:
    s.finish()
