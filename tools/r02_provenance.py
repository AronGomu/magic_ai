"""R02 compiled native output freeze and headless environment."""
import os
from pathlib import Path
import shutil
import subprocess
from r02 import sha, require


def environment():
    return {k:v for k,v in os.environ.items() if k not in ('DISPLAY','WAYLAND_DISPLAY','DBUS_SESSION_BUS_ADDRESS','XAUTHORITY') } | {'MAVEN_OPTS':'-Xmx4g','QT_QPA_PLATFORM':'offscreen'}


def freeze(source, output):
    dest = output/'compiled'; dest.mkdir()
    for target in sorted(source.glob('*/target')):
        subprocess.run(['cp','-a','--reflink=auto',str(target),str(dest/target.parent.name)],check=True)
    return {str(p.relative_to(output)):sha(p) for p in dest.rglob('*') if p.is_file()}


def verify(output, files):
    require(bool(files), 'compiled artifacts absent')
    for path,digest in files.items(): require(sha(output/path)==digest, 'compiled artifact tampered: '+path)
