#!/usr/bin/env bash
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
root=$PWD
out=$(realpath -m "${1:?provide a fresh output directory}")
common=$(git rev-parse --path-format=absolute --git-common-dir)
primary=$(dirname "$common")
lock="$common/magic-ai-serial-build.lock"
scope=tools/dryad-arbor
base=dcc083ca2eb9b8a0380c389406aab8886632aa10
mkdir "$out" "$out/recordings" "$out/projections" "$out/repeat"
mkdir "$out/repeat/recordings" "$out/repeat/projections"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- crates "$scope" fixtures/dryad-arbor data Cargo.toml Cargo.lock \
    tools/test_coverage_index.py >"$out/project-source.status"
rustc --version >"$out/rustc.version"
cargo --version >"$out/cargo.version"
printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
scratch=$(mktemp -d "$(dirname "$out")/arbor-rust.XXXXXX")
historical_links=()
cleanup() {
    local status=$?
    printf '%s\n' "$status" >"$out/exit"
    for link in "${historical_links[@]}"; do
        if [[ -L "$link" && "$(readlink "$link")" == "$primary/$link" ]]; then
            rm -- "$link"
        fi
    done
    rm -rf -- "$scratch"
    flock -u 9
    date -u +Released:%FT%TZ >>"$out/build-lock.log"
}
trap cleanup EXIT

unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export XDG_RUNTIME_DIR="$scratch/runtime" XDG_CONFIG_HOME="$scratch/config"
export XDG_DATA_HOME="$scratch/data" XDG_CACHE_HOME="$scratch/cache" TMPDIR="$scratch/tmp"
mkdir -m 700 "$XDG_RUNTIME_DIR" "$TMPDIR"
export CARGO_TARGET_DIR="$(realpath -m "${2:-$out/target}")"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=5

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
    DRYAD_RECORDINGS="$1/recordings" DRYAD_PROJECTIONS="$1/projections" \
        cargo test --offline --locked -p mtg-runner --lib dryad_arbor
}

catalogue() {
    local target=$1 output=$2
    rustc --edition=2024 - --extern "mtg_cards=$target/debug/libmtg_cards.rlib" \
        -L "dependency=$target/debug/deps" -o "$scratch/catalogue" <<'RS'
fn main() {
    for name in mtg_cards::turn_scenario_definitions().keys() {
        println!("{name}");
    }
}
RS
    "$scratch/catalogue" >"$output"
}

capture format cargo fmt --all -- --check
capture focused focused "$out"
capture repeat focused "$out/repeat"
for kind in recordings projections; do
    diff -qr "$out/$kind" "$out/repeat/$kind"
done >"$out/determinism.log"
capture binaries cargo build --offline --locked -p mtg-runner -p mtg-desktop --bins
(cd "$CARGO_TARGET_DIR/debug" && sha256sum mtg-runner mtg-desktop) >"$out/binaries.sha256"
capture replays python3 "$scope/audit.py" replays "$out" "$CARGO_TARGET_DIR/debug" "$out/replays.json"
capture catalogue-current-build cargo build --offline --locked -p mtg-cards
capture catalogue-current catalogue "$CARGO_TARGET_DIR" "$out/current-catalogue.txt"

mkdir "$scratch/base"
git archive "$base" Cargo.toml Cargo.lock crates data/oracle/nameable-card-names.json \
    | tar -x -C "$scratch/base"
capture catalogue-base-build env "CARGO_TARGET_DIR=$scratch/base/target" cargo build \
    --offline --locked --manifest-path "$scratch/base/Cargo.toml" -p mtg-cards
capture catalogue-base catalogue "$scratch/base/target" "$out/base-catalogue.txt"
capture identity python3 "$scope/audit.py" identity \
    "$out/base-catalogue.txt" "$out/current-catalogue.txt" "$out/identity-a01.json"

capture libraries cargo test --offline --locked --workspace --lib
capture cards-policy-replay cargo test --offline --locked -p mtg-cards -p mtg-policy -p mtg-replay --tests
capture historical-replays cargo test --offline --locked -p mtg-runner \
    --test bowmasters --test devour --test gust --test mill_watchers --test pashalik --test radiation --test supplier
# This suite uses in-memory egui and application-local AccessKit events.
capture desktop cargo test --offline --locked -p mtg-desktop --features gui-tests \
    --test decision_forms --test replay
capture clippy cargo clippy --offline --locked --workspace --all-targets --all-features -- -D warnings

# These read-only guards resolve historical artifacts and sources relative to the checkout.
for link in artifacts .tmp; do
    if [[ ! -e "$link" && ! -L "$link" && -d "$primary/$link" ]]; then
        ln -s -- "$primary/$link" "$link"
        historical_links+=("$link")
    fi
done
capture coverage env PYTHONPATH="$root/tools" python3 -m unittest \
    test_coverage_index test_coverage_reconcile test_c03_backlog test_selected_pool_freeze
capture frozen-pool python3 tools/freeze_selected_pool.py --verify data/selected-pool/frozen
capture generated-c03 python3 tools/generate_c03_backlog.py --verify
capture preserved-files git diff --exit-code "$base" -- data docs/coverage/c03/backlog.json \
    docs/coverage/c03/REPORT.md tickets/parallel-implementation
capture historical-coverage python3 tools/verify_coverage_reconcile.py --mode historical
