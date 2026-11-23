#!/usr/bin/env bash
# Reproduce paired replays and compare actual compiled catalogue membership.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
root=$PWD
out=$(realpath -m "${1:?provide a fresh output directory}")
scope=tools/plague-engineer
base=631a1715128c1fbb76a505650432ef8789637388
common=$(git rev-parse --path-format=absolute --git-common-dir)
lock="$common/magic-ai-serial-build.lock"
sources=(crates data fixtures/plague-engineer "$scope" Cargo.toml Cargo.lock tools/test_coverage_index.py)
mkdir "$out" "$out/repeat"
rustc --version >"$out/rustc.version"
cargo --version >"$out/cargo.version"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- "${sources[@]}" >"$out/project-source.status"
test ! -s "$out/project-source.status"

printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
scratch=$(mktemp -d /var/tmp/plague-rust.XXXXXX)
locked=1
release_build_lock() {
    flock -u 9
    date -u +Released:%FT%TZ >>"$out/build-lock.log"
    locked=0
}
cleanup() {
    local status=$?
    printf '%s\n' "$status" >"$out/exit"
    rm -rf -- "$scratch"
    if (( locked )); then release_build_lock; fi
}
trap cleanup EXIT

unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE AT_SPI_BUS_ADDRESS MAGIC_DESKTOP_WORKER
unset DESKTOP_STARTUP_ID XDG_ACTIVATION_TOKEN
export XDG_RUNTIME_DIR="$scratch/runtime" TMPDIR="$scratch/tmp"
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
    mkdir "$dir/recordings" "$dir/companions" "$dir/projections"
    PLAGUE_RECORDINGS="$dir/recordings" PLAGUE_COMPANIONS="$dir/companions" PLAGUE_PROJECTIONS="$dir/projections" \
        cargo test --offline --locked -p mtg-runner --lib plague_engineer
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
# In-memory egui and application-local AccessKit events; no window or global input.
capture desktop cargo test --offline --locked -p mtg-desktop --features gui-tests --test decision_forms --test replay
capture focused focused "$out"
capture repeat focused "$out/repeat"
for collection in recordings companions projections; do
    diff -qr "$out/$collection" "$out/repeat/$collection"
done >"$out/determinism.log"

capture binaries cargo build --offline --locked -p mtg-runner -p mtg-desktop --bins
(cd "$CARGO_TARGET_DIR/debug" && sha256sum mtg-runner mtg-desktop mtg-desktop-worker) >"$out/binaries.sha256"
mkdir "$scratch/bin"
cp "$CARGO_TARGET_DIR"/debug/{mtg-runner,mtg-desktop,mtg-desktop-worker} "$scratch/bin/"

base_tree="$scratch/base"
mkdir "$base_tree"
git archive "$base" Cargo.toml Cargo.lock crates data/oracle/{nameable,land-only}-card-names.json | tar -x -C "$base_tree"
capture catalogue-current-build cargo build --offline --locked -p mtg-cards
capture catalogue-base-build env "CARGO_TARGET_DIR=$base_tree/target" cargo build \
    --offline --locked --manifest-path "$base_tree/Cargo.toml" -p mtg-cards
capture catalogue-current catalogue "$CARGO_TARGET_DIR" "$scratch/current-catalogue" "$out/current-catalogue.txt"
capture catalogue-base catalogue "$base_tree/target" "$scratch/base-catalogue" "$out/base-catalogue.txt"
capture identity python3 "$scope/audit.py" identity \
    "$out/base-catalogue.txt" "$out/current-catalogue.txt" "$out/identity-a01.json"

capture libraries cargo test --offline --locked --workspace --lib
capture cards-policy-replay cargo test --offline --locked -p mtg-cards -p mtg-policy -p mtg-replay --tests
capture historical-replays cargo test --offline --locked -p mtg-runner \
    --test bowmasters --test devour --test gust --test mill_watchers --test pashalik --test radiation --test supplier
capture clippy cargo clippy --offline --locked --workspace --all-targets --all-features -- -D warnings
release_build_lock

capture replay-readers python3 "$scope/verify-replays.py" "$out" "$scratch/bin"
capture coverage env PYTHONPATH="$root/tools" python3 -m unittest \
    test_coverage_index test_coverage_reconcile test_c03_backlog test_selected_pool_freeze
capture frozen-pool python3 tools/freeze_selected_pool.py --verify data/selected-pool/frozen
capture generated-c03 python3 tools/generate_c03_backlog.py --verify
capture preserved-coverage python3 tools/verify_coverage_reconcile.py --mode historical
capture frozen-diff git diff --exit-code "$base" -- data docs/coverage docs/baselines docs/r01 \
    tickets/parallel-implementation/selected ':(exclude)docs/coverage/c03/plague-engineer/**'
git rev-parse HEAD 'HEAD^{tree}' | cmp - "$out/project.revision"
git status --porcelain --untracked-files=all -- "${sources[@]}" | cmp - "$out/project-source.status"
