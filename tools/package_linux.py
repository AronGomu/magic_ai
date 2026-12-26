#!/usr/bin/env python3
"""Build a relocatable development package from an exact Git commit."""

import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile

ROOT = Path(__file__).resolve().parents[1]
TARGET = "x86_64-unknown-linux-gnu"
BINARIES = ("mtg-desktop", "mtg-desktop-worker", "mtg-play", "mtg-replay-viewer")
FIXTURE = "fixtures/matches/forest-creatures.json"
GUIDE = "docs/INSTALL_LINUX.md"
CARD_NAMES = "data/oracle/nameable-card-names.json"
LAND_CARD_NAMES = "data/oracle/land-only-card-names.json"
CARD_INDEX = "data/oracle/card-index.bin.gz"
LEGACY_CARD_INDEX = "data/oracle/oracle-cards-20261114220204.jsonl.gz"


def capture(*command):
    return subprocess.check_output(command, text=True).strip()


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def archive(stage, output, epoch):
    with tempfile.TemporaryDirectory(dir=output.parent) as scratch:
        archive_path = Path(scratch) / output.name
        with archive_path.open("wb") as raw, gzip.GzipFile(
            filename="", fileobj=raw, mode="wb", mtime=0
        ) as zipped, tarfile.open(fileobj=zipped, mode="w", format=tarfile.USTAR_FORMAT) as tar:
            for path in sorted(stage.rglob("*")):
                if not path.is_file():
                    continue
                info = tarfile.TarInfo(str(path.relative_to(stage.parent)))
                info.size = path.stat().st_size
                info.mode = 0o755 if path.parent.name == "bin" else 0o644
                info.mtime = epoch
                with path.open("rb") as stream:
                    tar.addfile(info, stream)
        # Publish only the finished archive and never replace an earlier build.
        os.link(archive_path, output)


def package(args):
    if sys.platform != "linux" or os.uname().machine != "x86_64":
        raise ValueError(f"Build on a {TARGET} host")
    output = args.output.resolve()
    if output.exists():
        raise FileExistsError(f"{output} already exists. Choose a new output path.")
    output.parent.mkdir(parents=True, exist_ok=True)

    commit = capture("git", "-C", ROOT, "rev-parse", "--verify", f"{args.commit}^{{commit}}")
    epoch = int(capture("git", "-C", ROOT, "show", "-s", "--format=%ct", commit))
    with tempfile.TemporaryDirectory(prefix="magic-ai-build-") as scratch:
        scratch = Path(scratch)
        source = scratch / "source"
        source.mkdir()

        def tracked(path):
            return subprocess.run(
                ["git", "-C", ROOT, "cat-file", "-e", f"{commit}:{path}"],
                stderr=subprocess.DEVNULL,
            ).returncode == 0

        oracle_inputs = [CARD_NAMES]
        if tracked(LAND_CARD_NAMES):
            oracle_inputs.append(LAND_CARD_NAMES)
        card_index_input = None
        # Older revisions contain the snapshot without embedding it in the editor.
        if tracked("crates/mtg-desktop/src/deck_document/index.rs"):
            if tracked(CARD_INDEX):
                card_index_input = CARD_INDEX
            elif tracked(LEGACY_CARD_INDEX):
                card_index_input = LEGACY_CARD_INDEX
            if card_index_input is not None:
                oracle_inputs.append(card_index_input)
        # Stream the tracked build inputs. Local edits never enter the package.
        with subprocess.Popen(
            [
                "git", "-C", ROOT, "archive", commit, "Cargo.toml", "Cargo.lock",
                "crates", *oracle_inputs, FIXTURE, GUIDE,
            ],
            stdout=subprocess.PIPE,
        ) as snapshot:
            with tarfile.open(fileobj=snapshot.stdout, mode="r|") as tar:
                tar.extractall(source, filter="data")
            if snapshot.wait():
                raise ValueError(f"Cannot extract build inputs from {commit}")

        env = os.environ.copy()
        cargo_home = Path(env.get("CARGO_HOME", Path.home() / ".cargo")).resolve()
        env.update(
            CARGO_ENCODED_RUSTFLAGS="\x1f".join([
                f"--remap-path-prefix={scratch}=/magic-ai",
                f"--remap-path-prefix={cargo_home}=/cargo",
            ]),
            CARGO_INCREMENTAL="0",
            CARGO_PROFILE_RELEASE_DEBUG="0",
            CARGO_PROFILE_RELEASE_STRIP="symbols",
            SOURCE_DATE_EPOCH=str(epoch),
            MAGIC_DESKTOP_PACKAGE_SOURCE=commit,
            LC_ALL="C",
            TZ="UTC",
        )
        target = scratch / "target"
        command = [
            "cargo", "build", "--locked", "--release", "--target", TARGET,
            "--target-dir", target, "--jobs", str(args.jobs), "-p", "mtg-desktop",
            "--features", "gui", "--bins",
        ]
        if args.offline:
            command.append("--offline")
        subprocess.run(command, cwd=source, env=env, check=True)

        stage = scratch / "magic-ai"
        (stage / "bin").mkdir(parents=True)
        share = stage / "share/magic-ai"
        share.mkdir(parents=True)
        for binary in BINARIES:
            shutil.copyfile(target / TARGET / "release" / binary, stage / "bin" / binary)
        shutil.copyfile(source / FIXTURE, share / "forest-creatures.json")
        shutil.copyfile(source / GUIDE, stage / "INSTALL_LINUX.md")

        identity = capture(target / TARGET / "release" / "mtg-desktop", "--version")
        for binary in BINARIES:
            if capture(target / TARGET / "release" / binary, "--version") != identity:
                raise ValueError(f"{binary} reports a different package identity")
        manifest = {
            "schema": 1,
            "identity": identity,
            "source_commit": commit,
            "source_date_epoch": epoch,
            "target": TARGET,
            "cargo_lock_sha256": digest(source / "Cargo.lock"),
            "embedded_card_names_sha256": digest(source / CARD_NAMES),
            "toolchain": {
                "rustc": capture("rustc", "-Vv"),
                "cargo": capture("cargo", "-V"),
                "cc": capture("cc", "-dumpfullversion"),
                "ld": capture("ld", "--version").splitlines()[0],
                "build_libc": capture("getconf", "GNU_LIBC_VERSION"),
            },
        }
        if LAND_CARD_NAMES in oracle_inputs:
            manifest["embedded_land_names_sha256"] = digest(source / LAND_CARD_NAMES)
        if card_index_input is not None:
            manifest["embedded_card_index_sha256"] = digest(source / card_index_input)
        (stage / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
        checksums = [
            f"{digest(path)}  {path.relative_to(stage)}"
            for path in sorted(stage.rglob("*"))
            if path.is_file()
        ]
        (stage / "SHA256SUMS").write_text("\n".join(checksums) + "\n", encoding="utf-8")
        archive(stage, output, epoch)
    print(f"{digest(output)}  {output}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="new .tar.gz archive path")
    parser.add_argument("--commit", default="HEAD", help="Git commit to package (default: HEAD)")
    parser.add_argument("--jobs", type=int, default=4, help="maximum parallel Cargo jobs")
    parser.add_argument("--offline", action="store_true", help="use already cached Cargo dependencies")
    args = parser.parse_args()
    if args.jobs < 1:
        parser.error("--jobs must be positive")
    try:
        package(args)
    except (OSError, subprocess.CalledProcessError, tarfile.TarError, ValueError) as error:
        parser.exit(1, f"Linux packaging failed: {error}\n")


if __name__ == "__main__":
    main()
