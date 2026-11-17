"""Focus-safe frozen-client control on an owned, authenticated Xvfb only.

Never connects to an inherited display. XTest events target this private display,
not host input devices. Screenshot reads use XGetImage on an owned client window.
This module never builds, installs, or configures the host compositor.
"""
import ctypes as C
import hashlib
import json
import os
from pathlib import Path
import secrets
import signal
import subprocess
import time
from PIL import Image


def sha256(path):
    with path.open('rb') as source:
        return hashlib.file_digest(source, 'sha256').hexdigest()


class XImage(C.Structure):
    _fields_ = [(n, t) for n, t in [
        ('width', C.c_int), ('height', C.c_int), ('xoffset', C.c_int), ('format', C.c_int),
        ('data', C.c_void_p), ('byte_order', C.c_int), ('bitmap_unit', C.c_int),
        ('bitmap_bit_order', C.c_int), ('bitmap_pad', C.c_int), ('depth', C.c_int),
        ('bytes_per_line', C.c_int), ('bits_per_pixel', C.c_int),
        ('red_mask', C.c_ulong), ('green_mask', C.c_ulong), ('blue_mask', C.c_ulong), ('obdata', C.c_void_p)]]


class ClientData(C.Union):
    _fields_ = [('b', C.c_char * 20), ('s', C.c_short * 10), ('l', C.c_long * 5)]


class ClientMessage(C.Structure):
    _fields_ = [('type', C.c_int), ('serial', C.c_ulong), ('send_event', C.c_int),
                ('display', C.c_void_p), ('window', C.c_ulong), ('message_type', C.c_ulong),
                ('format', C.c_int), ('data', ClientData)]


class XEvent(C.Union):
    _fields_ = [('client', ClientMessage), ('pad', C.c_long * 24)]


class Session:
    def __init__(self, output, tools, frozen):
        self.out = Path(output).resolve()
        self.out.mkdir(mode=0o700)
        self.tools, self.frozen = Path(tools).resolve(), Path(frozen).resolve()
        for n in ('home', 'cache', 'runtime', 'commands', 'results'):
            (self.out / n).mkdir(mode=0o700)
        self.server = self.dpy = None
        self.clients = {}
        self.counter = 0
        self.receipt = {'policy': 'docs/TEST_FOCUS_POLICY.md', 'host_endpoints_inherited': False,
                        'input': 'XTest against explicit owned private Display* and owned window PID only',
                        'screenshots': 'XGetImage of the same private client window only', 'actions': []}
        manifest = json.loads((self.frozen / 'manifest.json').read_text())
        for name, entry in manifest['binaries'].items():
            assert sha256(self.frozen / name) == entry['sha256']
        self.receipt['frozen_manifest_sha256'] = sha256(self.frozen / 'manifest.json')
        self.number = 22000 + secrets.randbelow(8000)
        self.display = ':' + str(self.number)
        self.lock = Path(f'/tmp/.X{self.number}-lock')
        assert not self.lock.exists() and not Path(f'/tmp/.X11-unix/X{self.number}').exists()
        self.env = {'PATH': '/usr/bin:/bin', 'LANG': 'C.UTF-8', 'HOME': str(self.out/'home'),
                    'XDG_RUNTIME_DIR': str(self.out/'runtime'), 'XDG_CACHE_HOME': str(self.out/'cache'),
                    'DISPLAY': self.display, 'XAUTHORITY': str(self.out/'authority'),
                    'WINIT_UNIX_BACKEND': 'x11', 'WGPU_BACKEND': 'vulkan',
                    'MAGIC_DESKTOP_WORKER': str(self.frozen/'mtg-desktop-worker')}
        self.receipt['environment'] = self.env

    def save(self):
        (self.out/'receipt.json').write_text(json.dumps(self.receipt, indent=2)+'\n')

    def log(self, action, **values):
        self.receipt['actions'].append({'at': time.time(), 'action': action, **values})
        self.save()

    def assert_server(self):
        assert self.server is not None and self.server.poll() is None
        assert int(self.lock.read_text().strip()) == self.server.pid

    def start(self):
        with (self.out/'auth.log').open('x') as log:
            subprocess.run([str(self.tools/'xauth'), '-f', self.env['XAUTHORITY'], 'add', self.display, '.', secrets.token_hex(16)], env=self.env, stdout=log, stderr=subprocess.STDOUT, check=True)
        os.chmod(self.env['XAUTHORITY'], 0o600)
        args = [str(self.tools/'Xvfb'), self.display, '-screen', '0', '1500x960x24', '-nolisten', 'tcp', '-auth', self.env['XAUTHORITY']]
        with (self.out/'server.log').open('x') as log:
            self.server = subprocess.Popen(args, env=self.env, stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT)
        self.receipt.update(server_command=args, server_pid=self.server.pid)
        for _ in range(100):
            assert self.server.poll() is None, 'own Xvfb exited'
            if self.lock.exists():
                self.assert_server()
                with (self.out/'display-check.log').open('a') as log:
                    result = subprocess.run([str(self.tools/'xdpyinfo'), '-display', self.display], env=self.env, stdout=log, stderr=subprocess.STDOUT)
                if result.returncode == 0:
                    break
            time.sleep(.05)
        else:
            raise RuntimeError('private display did not become ready')
        self.assert_server()
        self._bind()
        # XOpenDisplay uses the private authority, never HOME/user session data.
        os.environ['XAUTHORITY'] = self.env['XAUTHORITY']
        self.dpy = self.x.XOpenDisplay(self.display.encode())
        assert self.dpy
        assert self.x.XDisplayString(self.dpy).decode() == self.display
        self.root = self.x.XDefaultRootWindow(self.dpy)
        assert self.children(self.root) == [], 'new virtual workspace must be empty'
        # Prove an uncredentialed connection cannot use this display.
        denied_env = self.env | {'XAUTHORITY': str(self.out/'no-authority')}
        with (self.out/'unauthorized.log').open('x') as log:
            denied = subprocess.run([str(self.tools/'xdpyinfo'), '-display', self.display], env=denied_env, stdout=log, stderr=subprocess.STDOUT)
        assert denied.returncode != 0
        self.log('isolation-established', empty_workspace=True, unauthorized_query_rejected=True, display=self.display)
        return self

    def _bind(self):
        self.x, self.xt = C.CDLL('libX11.so.6'), C.CDLL('libXtst.so.6')
        self.x_errors = []
        self.error_callback = C.CFUNCTYPE(C.c_int, C.c_void_p, C.c_void_p)(lambda display, event: self.x_errors.append('private X11 protocol error') or 0)
        self.x.XSetErrorHandler.argtypes = [type(self.error_callback)]
        self.x.XSetErrorHandler(self.error_callback)
        D, W, I, U, P = C.c_void_p, C.c_ulong, C.c_int, C.c_uint, C.c_void_p
        signatures = {
            'XOpenDisplay': ([C.c_char_p], D), 'XDisplayString': ([D], C.c_char_p), 'XDefaultRootWindow': ([D], W),
            'XQueryTree': ([D,W,C.POINTER(W),C.POINTER(W),C.POINTER(C.POINTER(W)),C.POINTER(U)], I),
            'XFree': ([P], I), 'XInternAtom': ([D,C.c_char_p,I],W),
            'XGetWindowProperty': ([D,W,W,C.c_long,C.c_long,I,W,C.POINTER(W),C.POINTER(I),C.POINTER(W),C.POINTER(W),C.POINTER(P)],I),
            'XGetGeometry': ([D,W,C.POINTER(W),C.POINTER(I),C.POINTER(I),C.POINTER(U),C.POINTER(U),C.POINTER(U),C.POINTER(U)],I),
            'XGetImage': ([D,W,I,I,U,U,W,I],C.POINTER(XImage)), 'XDestroyImage': ([C.POINTER(XImage)],I),
            'XSetInputFocus': ([D,W,I,W],I), 'XFlush': ([D],I), 'XSync': ([D,I],I),
            'XKeysymToKeycode': ([D,W],C.c_ubyte), 'XStringToKeysym': ([C.c_char_p],W),
            'XGetKeyboardMapping': ([D,U,I,C.POINTER(I)],C.POINTER(W)),
            'XSendEvent': ([D,W,I,C.c_long,C.POINTER(XEvent)],I), 'XCloseDisplay': ([D],I),
        }
        for name,(args,result) in signatures.items():
            fn=getattr(self.x,name); fn.argtypes=args;fn.restype=result
        for name,args in {'XTestFakeMotionEvent':[D,I,I,I,W], 'XTestFakeButtonEvent':[D,U,I,W], 'XTestFakeKeyEvent':[D,U,I,W]}.items():
            fn=getattr(self.xt,name);fn.argtypes=args;fn.restype=I

    def children(self, window):
        root=C.c_ulong();parent=C.c_ulong();ptr=C.POINTER(C.c_ulong)();count=C.c_uint()
        assert self.x.XQueryTree(self.dpy,window,C.byref(root),C.byref(parent),C.byref(ptr),C.byref(count))
        result=list(ptr[:count.value]) if ptr else []
        if ptr:self.x.XFree(ptr)
        return result

    def property(self, window, name):
        actual=C.c_ulong();fmt=C.c_int();count=C.c_ulong();after=C.c_ulong();data=C.c_void_p()
        atom=self.x.XInternAtom(self.dpy,name.encode(),False)
        status=self.x.XGetWindowProperty(self.dpy,window,atom,0,10000,False,0,C.byref(actual),C.byref(fmt),C.byref(count),C.byref(after),C.byref(data))
        if status or not data:return None
        try:
            if fmt.value==32:return list(C.cast(data,C.POINTER(C.c_ulong))[:count.value])
            return C.string_at(data,count.value).decode(errors='replace')
        finally:self.x.XFree(data)

    def geometry(self, window):
        root=C.c_ulong();x=C.c_int();y=C.c_int();w=C.c_uint();h=C.c_uint();border=C.c_uint();depth=C.c_uint()
        assert self.x.XGetGeometry(self.dpy,window,C.byref(root),C.byref(x),C.byref(y),C.byref(w),C.byref(h),C.byref(border),C.byref(depth))
        return x.value,y.value,w.value,h.value

    def window(self, name):
        self.assert_server();client=self.clients[name]
        assert client.poll() is None, f'client exited {client.returncode}'
        for window in self.children(self.root):
            if self.property(window,'_NET_WM_PID') == [client.pid] and self.geometry(window)[2]>100:
                return window
        raise RuntimeError('owned client window not found')

    def launch(self, name, binary, args=()):
        self.assert_server();assert binary in ('mtg-play','mtg-replay-viewer') and name not in self.clients
        cmd=[str(self.frozen/binary),*map(str,args)]
        with (self.out/(name+'.log')).open('x') as log:
            p=subprocess.Popen(cmd,env=self.env,stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT)
        self.clients[name]=p;self.log('launch',name=name,pid=p.pid,command=cmd)
        for _ in range(150):
            if p.poll() is not None:raise RuntimeError(f'{name} exited {p.returncode}')
            try:
                window=self.window(name);time.sleep(1);self.log('owned-window',name=name,window=window,geometry=self.geometry(window));return window
            except RuntimeError:time.sleep(.05)
        raise RuntimeError('window launch deadline')

    def capture(self, name, label):
        win=self.window(name);_,_,w,h=self.geometry(win)
        image=self.x.XGetImage(self.dpy,win,0,0,w,h,C.c_ulong(-1).value,2);assert image
        try:
            meta=image.contents
            assert meta.bits_per_pixel==32 and meta.byte_order==0 and meta.red_mask==0xff0000
            raw=C.string_at(meta.data,meta.bytes_per_line*h)
            png=Image.frombytes('RGB',(w,h),raw,'raw','BGRX',meta.bytes_per_line,1)
            path=self.out/(label+'.png');assert not path.exists();png.save(path)
        finally:self.x.XDestroyImage(image)
        self.log('capture',name=name,file=str(path));return path

    def click(self,name,x,y):
        win=self.window(name);wx,wy,w,h=self.geometry(win);assert 0<=x<w and 0<=y<h
        self.x.XSetInputFocus(self.dpy,win,2,0)
        self.xt.XTestFakeMotionEvent(self.dpy,0,wx+int(x),wy+int(y),0)
        self.xt.XTestFakeButtonEvent(self.dpy,1,True,0);self.xt.XTestFakeButtonEvent(self.dpy,1,False,0);self.x.XSync(self.dpy,False)
        self.log('local-click',name=name,x=x,y=y);time.sleep(.08)

    def key(self, name, symbol, down=True):
        self.window(name);code=self.x.XKeysymToKeycode(self.dpy,self.x.XStringToKeysym(symbol.encode()));assert code
        self.xt.XTestFakeKeyEvent(self.dpy,code,down,0);self.x.XSync(self.dpy,False)

    def text(self,name,text):
        self.key(name,'Control_L');self.key(name,'a');self.key(name,'a',False);self.key(name,'Control_L',False)
        for char in text:
            code=self.x.XKeysymToKeycode(self.dpy,ord(char));assert code
            count=C.c_int();mapping=self.x.XGetKeyboardMapping(self.dpy,code,1,C.byref(count));values=list(mapping[:count.value]);self.x.XFree(mapping)
            shifted=values[0]!=ord(char)
            if shifted:self.key(name,'Shift_L')
            self.xt.XTestFakeKeyEvent(self.dpy,code,True,0);self.xt.XTestFakeKeyEvent(self.dpy,code,False,0)
            if shifted:self.key(name,'Shift_L',False)
        self.x.XSync(self.dpy,False);self.log('local-text',name=name,text=text);time.sleep(.1)

    def close(self,name):
        win=self.window(name);children=self.workers(name);event=XEvent()
        event.client=ClientMessage(type=33,serial=0,send_event=True,display=self.dpy,window=win,message_type=self.x.XInternAtom(self.dpy,b'WM_PROTOCOLS',False),format=32)
        event.client.data.l[0]=self.x.XInternAtom(self.dpy,b'WM_DELETE_WINDOW',False)
        start=time.monotonic();assert self.x.XSendEvent(self.dpy,win,False,0,C.byref(event));self.x.XSync(self.dpy,False)
        code=self.clients[name].wait(timeout=10);assert code==0,code
        assert all(not Path(f'/proc/{pid}').exists() for pid in children)
        self.log('local-close-reaped',name=name,exit_code=code,worker_pids=children,elapsed_seconds=time.monotonic()-start)

    def workers(self,name):
        parent=self.clients[name].pid;result=[]
        for p in Path('/proc').iterdir():
            if not p.name.isdigit():continue
            try:
                status=(p/'status').read_text();exe=Path(os.readlink(p/'exe'))
                ppid=int(next(l.split()[1] for l in status.splitlines() if l.startswith('PPid:')))
            except (OSError,StopIteration,ValueError):continue
            if ppid==parent and exe==self.frozen/'mtg-desktop-worker':result.append(int(p.name))
        return result

    def stop_worker(self,name):
        workers=self.workers(name);assert len(workers)==1,workers
        pid=workers[0];os.kill(pid,signal.SIGSTOP)
        self.log('stall-owned-worker',name=name,pid=pid,signal='SIGSTOP',kind='OS-stalled frozen backend; not an engine instruction deadlock')
        return pid

    def finish(self):
        for name,p in self.clients.items():
            if p.poll() is None:
                try:self.close(name)
                except Exception:
                    p.kill();p.wait();self.log('forced-cleanup-client',name=name)
        if self.dpy:self.x.XCloseDisplay(self.dpy);self.dpy=None
        if self.server:
            if self.server.poll() is None:self.server.terminate()
            self.server.wait(timeout=5)
            self.log('server-reaped',pid=self.server.pid)
