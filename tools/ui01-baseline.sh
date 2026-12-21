#!/usr/bin/env bash
# See docs/TEST_FOCUS_POLICY.md. No window, live worker or host input.
set -euo pipefail

if (( $# > 1 )); then
    echo "Usage: $0 [fresh-output-directory]" >&2
    exit 2
fi
unset MAGIC_UI01_ARTIFACTS
if (( $# )); then
    out=$(realpath -m -- "$1")
    mkdir -p -- "$(dirname -- "$out")"
    mkdir -- "$out"
    export MAGIC_UI01_ARTIFACTS="$out/screens"
    exec > >(tee "$out/run.log") 2>&1
fi

cd "$(git rev-parse --show-toplevel)"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
exec 9>>"$lock"
flock -x 9
workspace=$(mktemp -d /tmp/magic-ui01.XXXXXXXX)
trap 'rm -rf -- "$workspace"' EXIT
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE AT_SPI_BUS_ADDRESS
export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
export HOME="$workspace/home" TMPDIR="$workspace/tmp" XDG_RUNTIME_DIR="$workspace/runtime"
export XDG_CACHE_HOME="$workspace/cache" XDG_DATA_HOME="$workspace/data" XDG_CONFIG_HOME="$workspace/config"
mkdir -m 700 "$HOME" "$TMPDIR" "$XDG_RUNTIME_DIR" "$XDG_CACHE_HOME" "$XDG_DATA_HOME" "$XDG_CONFIG_HOME"
export MAGIC_DESKTOP_WORKER="$workspace/no-worker"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0

date -u -Iseconds
printf 'Root %s\nBuild lock %s\nIsolated runtime %s\n' "$PWD" "$lock" "$XDG_RUNTIME_DIR"
echo 'No display. In-process egui paint and local Tab and AccessKit events only.'
git rev-parse HEAD
git status --porcelain --untracked-files=all -- crates Cargo.toml Cargo.lock docs/UI01.md tools/ui01-baseline.sh
rustc --version
cargo --version
sha256sum Cargo.lock fixtures/matches/forest-creatures.json
set -x
cargo test --locked --offline -j 2 -p mtg-desktop --features gui-tests --lib \
    -- screen_contracts:: client::baseline:: --nocapture --test-threads=1
