#!/usr/bin/env bash
# Verify both seats, the isolated desktop form, and the live and frozen coverage guards.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
root=$PWD
out=$(realpath -m "${1:?provide a fresh output directory}")
scope=tools/strategic-betrayal
base=534bec4a9d31b83858b5b61a2138b83ba857ed7c
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
mkdir "$out" "$out/repeat"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- crates data fixtures "$scope" Cargo.toml Cargo.lock tools/test_coverage_index.py >"$out/project-source.status"
rustc --version >"$out/rustc.version"
cargo --version >"$out/cargo.version"

printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
runtime=$(mktemp -d /tmp/sb.XXXXXX)
base_tree=$(mktemp -d "$(dirname "$out")/betrayal-base.XXXXXX")
cleanup() {
    local status=$?
    printf '%s\n' "$status" >"$out/exit"
    rm -rf -- "$runtime" "$base_tree"
    flock -u 9
    date -u +Released:%FT%TZ >>"$out/build-lock.log"
}
trap cleanup EXIT

unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export XDG_RUNTIME_DIR="$runtime" XDG_CONFIG_HOME="$runtime/config"
export XDG_CACHE_HOME="$runtime/cache" XDG_DATA_HOME="$runtime/data"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=5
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
    local target=$1
    mkdir "$target/recordings" "$target/projections" "$target/rejected"
    BETRAYAL_RECORDINGS="$target/recordings" BETRAYAL_PROJECTIONS="$target/projections" \
        BETRAYAL_REJECTED="$target/rejected" \
        cargo test --offline --locked -p mtg-runner --lib strategic_betrayal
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
for kind in recordings projections rejected; do
    diff -qr "$out/$kind" "$out/repeat/$kind"
done >"$out/determinism.log"

capture binaries cargo build --offline --locked -p mtg-runner -p mtg-desktop --bins
(cd "$CARGO_TARGET_DIR/debug" && sha256sum mtg-runner mtg-desktop) >"$out/binaries.sha256"
capture replay-readers python3 "$scope/verify-replays.py" "$out" "$CARGO_TARGET_DIR/debug"

# Build the exact base archive in a separate target directory for the roster delta.
git archive "$base" Cargo.toml Cargo.lock crates data/oracle/nameable-card-names.json \
    | tar -x -C "$base_tree"
capture catalogue-current-build cargo build --offline --locked -p mtg-cards
capture catalogue-base-build env "CARGO_TARGET_DIR=$base_tree/target" cargo build \
    --offline --locked --manifest-path "$base_tree/Cargo.toml" -p mtg-cards
capture catalogue-current catalogue "$CARGO_TARGET_DIR" "$base_tree/current-catalogue" "$out/current-catalogue.txt"
capture catalogue-base catalogue "$base_tree/target" "$base_tree/base-catalogue" "$out/base-catalogue.txt"
capture identity python3 "$scope/audit.py" identity "$out/base-catalogue.txt" "$out/current-catalogue.txt" "$out/identity-a01.json"

# These GUI-enabled tests render only in the application-local egui test harness.
capture desktop cargo test --offline --locked -p mtg-desktop --features gui-tests --test decision_forms --test replay
capture libraries cargo test --offline --locked --workspace --lib
capture cards-policy-replay cargo test --offline --locked -p mtg-cards -p mtg-policy -p mtg-replay --tests
capture historical-replays cargo test --offline --locked -p mtg-runner \
    --test bowmasters --test devour --test gust --test mill_watchers --test pashalik --test radiation --test supplier
capture clippy cargo clippy --offline --locked --workspace --all-targets --all-features -- -D warnings
capture coverage env PYTHONPATH="$root/tools" python3 -m unittest \
    test_coverage_index test_coverage_reconcile test_c03_backlog test_selected_pool_freeze
capture frozen-pool python3 tools/freeze_selected_pool.py --verify data/selected-pool/frozen
capture generated-c03 python3 tools/generate_c03_backlog.py --verify
capture preserved-coverage python3 tools/verify_coverage_reconcile.py --mode historical
