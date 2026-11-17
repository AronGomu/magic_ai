#!/usr/bin/env python3
"""Prepare/run U02 only in a NEW authenticated Xvfb, never the host session.

Default is preflight only. Missing tools keep acceptance pending (exit 77).
No installations, compositor configuration, workspace changes, activation,
OS input injection, or host screenshots. Inputs are application-local lifecycle
calls in the explicitly reviewed u02_window_smoke probe.
"""
import argparse
import json
import os
from pathlib import Path
import secrets
import shutil
import subprocess
import time


def isolated_environment(root, display, worker):
    """Construct an allowlist, never copy the caller's desktop environment."""
    return {
        "PATH": "/usr/bin:/bin", "LANG": "C.UTF-8",
        "HOME": str(root / "home"), "XDG_RUNTIME_DIR": str(root / "runtime"),
        "XDG_CACHE_HOME": str(root / "cache"),
        "DISPLAY": display, "XAUTHORITY": str(root / "authority"),
        "WINIT_UNIX_BACKEND": "x11", "WGPU_BACKEND": "vulkan",
        "MAGIC_DESKTOP_WORKER": str(worker),
        "MAGIC_U02_ISOLATED_PROBE": "private-xvfb",
    }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--probe", required=True, type=Path)
    parser.add_argument("--worker", required=True, type=Path)
    parser.add_argument("--config", required=True, type=Path)
    parser.add_argument("--execute", action="store_true")
    args = parser.parse_args(argv)
    root = args.output.resolve()
    root.mkdir(mode=0o700)  # retain every attempt; never reuse an output directory
    tools = {name: shutil.which(name) for name in ("Xvfb", "xauth", "xdpyinfo")}
    receipt = {"policy": "docs/TEST_FOCUS_POLICY.md", "tools": tools,
               "input": "Application-local probe calls only; no OS input tool",
               "workspace": "New empty Xvfb virtual screen, no physical output",
               "host_focus_or_workspace_changes": False, "executed": False}
    def finish(status, code):
        receipt["status"] = status
        (root / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
        return code
    if not all(tools.values()):
        return finish("pending: missing isolated-display prerequisites; no graphical invocation", 77)
    if not args.execute:
        return finish("preflight only; graphical execution not requested", 0)
    probe, worker, config = args.probe.resolve(), args.worker.resolve(), args.config.resolve()
    if probe.name != "u02_window_smoke" or worker.name != "mtg-desktop-worker" or not all(p.is_file() for p in (probe, worker, config)):
        return finish("pending: build/review the named probe and matching headless worker first", 77)
    for directory in ("runtime", "home", "cache"):
        (root / directory).mkdir(mode=0o700)
    number = 1000 + secrets.randbelow(20000)
    if Path(f"/tmp/.X11-unix/X{number}").exists() or Path(f"/tmp/.X{number}-lock").exists():
        return finish("pending: display collision; refusing to use any existing server", 77)
    display = f":{number}"
    env = isolated_environment(root, display, worker)
    receipt["environment"] = env
    # Xauthority plus an owned server PID prevents accidentally authenticating
    # to a pre-existing display even in a display-number allocation race.
    auth = [tools["xauth"], "-f", env["XAUTHORITY"], "add", display, ".", secrets.token_hex(16)]
    with (root / "auth.log").open("x") as log:
        if subprocess.run(auth, env=env, stdout=log, stderr=subprocess.STDOUT).returncode:
            return finish("failed: private authority creation", 1)
    os.chmod(env["XAUTHORITY"], 0o600)
    server_command = [tools["Xvfb"], display, "-screen", "0", "1500x960x24", "-nolisten", "tcp", "-auth", env["XAUTHORITY"]]
    receipt["server_command"] = server_command
    receipt["probe_command"] = [str(probe), str(config), str(root / "screenshots")]
    with (root / "server.log").open("x") as server_log:
        server = subprocess.Popen(server_command, env=env, stdin=subprocess.DEVNULL, stdout=server_log, stderr=subprocess.STDOUT)
        try:
            receipt["server_pid"] = server.pid
            ready = False
            for _ in range(50):
                if server.poll() is not None:
                    return finish("failed: own Xvfb exited; never fall back to host", 1)
                # Do not query (let alone launch a window on) a display until
                # its X server lock identifies the exact Xvfb we created.
                try:
                    lock_pid = int(Path(f"/tmp/.X{number}-lock").read_text().strip())
                except (OSError, ValueError):
                    time.sleep(0.1)
                    continue
                if lock_pid != server.pid:
                    return finish("failed: display is not owned by this Xvfb", 1)
                receipt["display_lock_pid"] = lock_pid
                with (root / "display-check.log").open("a") as log:
                    check = subprocess.run([tools["xdpyinfo"], "-display", display], env=env, stdout=log, stderr=subprocess.STDOUT, timeout=2)
                if check.returncode == 0:
                    if server.poll() is not None or int(Path(f"/tmp/.X{number}-lock").read_text().strip()) != server.pid:
                        return finish("failed: isolated display ownership changed", 1)
                    ready = True
                    break
                time.sleep(0.1)
            if not ready or server.poll() is not None:
                return finish("pending: own isolated server did not become ready", 77)
            with (root / "probe.log").open("x") as log:
                receipt["executed"] = True
                result = subprocess.run(receipt["probe_command"], env=env, stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT, timeout=30)
            receipt["exit_code"] = result.returncode
            return finish("passed" if result.returncode == 0 else "failed: isolated probe", result.returncode)
        except subprocess.TimeoutExpired:
            return finish("failed: isolated probe/display query timed out", 1)
        finally:
            # Only terminate the server we created; never touch host compositor.
            if server.poll() is None:
                server.terminate()
            try:
                server.wait(timeout=5)
            except subprocess.TimeoutExpired:
                server.kill()
                server.wait()
            receipt["server_reaped"] = True
            (root / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")


if __name__ == "__main__":
    raise SystemExit(main())
