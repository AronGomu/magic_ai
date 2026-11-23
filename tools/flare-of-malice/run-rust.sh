#!/usr/bin/env bash
# Verify Session, stock replay readers, offscreen forms, and frozen-roster coverage.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
out=$(realpath -m "${1:?provide a fresh output directory}")
scope=tools/flare-of-malice
base=eabe911567a3b4c9a17ebc8211fb08c93550768a
common=$(git rev-parse --path-format=absolute --git-common-dir)
lock="$common/magic-ai-serial-build.lock"
mkdir "$out" "$out/repeat"
rustc --version >"$out/rustc.version"
cargo --version >"$out/cargo.version"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
status_paths=(crates data fixtures/flare-of-malice "$scope" Cargo.toml Cargo.lock tools/test_coverage_index.py)
git status --porcelain --untracked-files=all -- "${status_paths[@]}" >"$out/project-source.status"
test ! -s "$out/project-source.status"

printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
# Keep the worker's private Unix socket path short.
scratch=$(mktemp -d /var/tmp/flare-rust.XXXXXX)
cleanup() {
    local status=$?
    printf '%s\n' "$status" >"$out/exit"
    rm -rf -- "$scratch"
    flock -u 9
    date -u +Released:%FT%TZ >>"$out/build-lock.log"
}
trap cleanup EXIT
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
unset DESKTOP_STARTUP_ID XDG_ACTIVATION_TOKEN
export XDG_RUNTIME_DIR="$scratch/rt" TMPDIR="$scratch/tmp"
export XDG_CONFIG_HOME="$scratch/config" XDG_CACHE_HOME="$scratch/cache" XDG_DATA_HOME="$scratch/data"
mkdir -m 700 "$XDG_RUNTIME_DIR" "$TMPDIR"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=5
export CARGO_TARGET_DIR="$(realpath -m "${2:-$out/target}")"

capture() {
    local name=$1 status=0
    shift
    printf '%q ' "$@" >"$out/$name.command"
    printf '\n' >>"$out/$name.command"
    "$@" >"$out/$name.log" 2>&1 || status=$?
    printf '%s\n' "$status" >"$out/$name.exit"
    return "$status"
}

focused() {
    local dir=$1
    mkdir "$dir/recordings" "$dir/projections"
    FLARE_RECORDINGS="$dir/recordings" FLARE_PROJECTIONS="$dir/projections" \
        cargo test --offline --locked -p mtg-runner --lib flare_of_malice
}

catalogue() {
    local target=$1 executable=$2 output=$3
    rustc --edition=2024 - --extern "mtg_cards=$target/debug/libmtg_cards.rlib" \
        -L "dependency=$target/debug/deps" -o "$executable" <<'RS'
fn main() {
    for name in mtg_cards::turn_scenario_definitions().keys() {
        println!("{name}");
    }
}
RS
    "$executable" >"$output"
}

capture formatting cargo fmt --all -- --check
capture focused focused "$out"
capture repeat focused "$out/repeat"
for collection in recordings projections; do
    diff -qr "$out/$collection" "$out/repeat/$collection"
done >"$out/determinism.log"
capture binaries cargo build --offline --locked -p mtg-desktop -p mtg-runner --bins
(cd "$CARGO_TARGET_DIR/debug" && sha256sum mtg-runner mtg-desktop mtg-desktop-worker) >"$out/binaries.sha256"
capture replay-readers python3 "$scope/validate.py" replays "$out" "$CARGO_TARGET_DIR/debug" "$out/replays.json"

base_tree="$scratch/base"
mkdir "$base_tree"
git archive "$base" Cargo.toml Cargo.lock crates data/oracle/{nameable,land-only}-card-names.json | tar -x -C "$base_tree"
capture catalogue-current-build cargo build --offline --locked -p mtg-cards
capture catalogue-base-build env "CARGO_TARGET_DIR=$base_tree/target" cargo build \
    --offline --locked --manifest-path "$base_tree/Cargo.toml" -p mtg-cards
capture catalogue-current catalogue "$CARGO_TARGET_DIR" "$scratch/current-catalogue" "$out/current-catalogue.txt"
capture catalogue-base catalogue "$base_tree/target" "$scratch/base-catalogue" "$out/base-catalogue.txt"
capture identity python3 "$scope/validate.py" roster \
    "$out/base-catalogue.txt" "$out/current-catalogue.txt" "$out/identity-a01.json"
capture development python3 "$scope/validate.py" preflight "$out" "$CARGO_TARGET_DIR/debug/mtg-desktop" "$out/development.json"

# This form suite uses application-local AccessKit events in an in-memory egui context.
capture desktop cargo test --offline --locked -p mtg-desktop --features gui-tests --test decision_forms --test replay
capture libraries cargo test --offline --locked --workspace --lib
capture cards-policy-replay cargo test --offline --locked -p mtg-cards -p mtg-policy -p mtg-replay --tests
capture historical-replays cargo test --offline --locked -p mtg-runner \
    --test bowmasters --test devour --test gust --test mill_watchers --test pashalik --test radiation --test supplier
capture clippy cargo clippy --offline --locked --workspace --all-targets --all-features -- -D warnings
capture coverage env PYTHONPATH=tools python3 -m unittest \
    test_coverage_index test_coverage_reconcile test_c03_backlog test_selected_pool_freeze
capture frozen-pool python3 tools/freeze_selected_pool.py --verify data/selected-pool/frozen
capture generated-c03 python3 tools/generate_c03_backlog.py --verify
capture preserved-coverage python3 tools/verify_coverage_reconcile.py --mode historical
capture frozen-diff git diff --exit-code "$base" -- data docs/coverage docs/baselines docs/r01 \
    tickets/parallel-implementation/selected ':(exclude)docs/coverage/c03/flare-of-malice/**'
git rev-parse HEAD 'HEAD^{tree}' | cmp - "$out/project.revision"
git status --porcelain --untracked-files=all -- "${status_paths[@]}" | cmp - "$out/project-source.status"
