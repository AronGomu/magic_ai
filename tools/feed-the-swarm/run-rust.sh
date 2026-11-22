#!/usr/bin/env bash
# Exercise both seats and compare compiled catalogues from the branch and frozen base.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
root=$PWD
out=$(realpath -m "${1:?provide a fresh output directory}")
scope=tools/feed-the-swarm
fixture=fixtures/feed-the-swarm
base=5420fe083dbde388d8b73d81cbd37cf9b4b6649f
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
mkdir "$out" "$out/repeat"
rustc --version >"$out/rustc.version"
cargo --version >"$out/cargo.version"

printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
runtime=$(mktemp -d "$(dirname "$out")/feed-the-swarm-runtime.XXXXXX")
base_tree=$(mktemp -d "$(dirname "$out")/feed-the-swarm-base.XXXXXX")
cleanup() {
    local status=$?
    printf '%s\n' "$status" >"$out/exit"
    rm -rf -- "$runtime" "$base_tree"
    flock -u 9
    date -u +Released:%FT%TZ >>"$out/build-lock.log"
}
trap cleanup EXIT

git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- crates data "$fixture" "$scope" \
    Cargo.toml Cargo.lock tools/test_coverage_index.py >"$out/project-source.status"
test ! -s "$out/project-source.status"

unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export XDG_RUNTIME_DIR="$runtime" XDG_CONFIG_HOME="$runtime/config"
export XDG_CACHE_HOME="$runtime/cache" XDG_DATA_HOME="$runtime/data" TMPDIR="$runtime/tmp"
mkdir "$TMPDIR"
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
    mkdir "$dir/recordings" "$dir/fixture-recordings" "$dir/projections"
    SWARM_RECORDINGS="$dir/recordings" SWARM_FIXTURE_RECORDINGS="$dir/fixture-recordings" \
        SWARM_PROJECTIONS="$dir/projections" \
        cargo test --offline --locked -p mtg-runner --lib feed_the_swarm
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
for kind in recordings fixture-recordings projections; do
    diff -qr "$out/$kind" "$out/repeat/$kind"
done >"$out/determinism.log"

capture resolution-copy cargo test --offline --locked -p mtg-core --lib destruction_life_loss_uses

capture binaries cargo build --offline --locked -p mtg-runner -p mtg-desktop --bins
(cd "$CARGO_TARGET_DIR/debug" && sha256sum mtg-runner mtg-desktop) >"$out/binaries.sha256"
capture replay-readers python3 "$scope/verify-replays.py" "$out" "$CARGO_TARGET_DIR/debug"

git archive "$base" Cargo.toml Cargo.lock crates data/oracle/nameable-card-names.json \
    | tar -x -C "$base_tree"
capture catalogue-current-build cargo build --offline --locked -p mtg-cards
capture catalogue-base-build env "CARGO_TARGET_DIR=$base_tree/target" cargo build \
    --offline --locked --manifest-path "$base_tree/Cargo.toml" -p mtg-cards
capture catalogue-current catalogue "$CARGO_TARGET_DIR" "$base_tree/current-catalogue" "$out/current-catalogue.txt"
capture catalogue-base catalogue "$base_tree/target" "$base_tree/base-catalogue" "$out/base-catalogue.txt"
capture identity python3 "$scope/audit.py" identity \
    "$out/base-catalogue.txt" "$out/current-catalogue.txt" "$out/identity-a01.json"

# The form harness uses in-memory egui and application-local AccessKit events.
capture desktop cargo test --offline --locked -p mtg-desktop --features gui-tests --test decision_forms --test replay
capture libraries cargo test --offline --locked --workspace --lib
capture cards-policy-replay cargo test --offline --locked -p mtg-cards -p mtg-policy -p mtg-replay --tests
capture historical-replays cargo test --offline --locked -p mtg-runner \
    --test bowmasters --test devour --test gust --test mill_watchers --test pashalik --test radiation --test supplier
capture clippy cargo clippy --offline --locked --workspace --all-targets --all-features -- -D warnings
# The two historical checks read preserved artifacts and pinned sources.
capture coverage env PYTHONPATH="$root/tools" python3 -m unittest \
    test_coverage_index test_coverage_reconcile test_c03_backlog test_selected_pool_freeze
capture frozen-pool python3 tools/freeze_selected_pool.py --verify data/selected-pool/frozen
capture generated-c03 python3 tools/generate_c03_backlog.py --verify
capture preserved-coverage python3 tools/verify_coverage_reconcile.py --mode historical
git rev-parse HEAD 'HEAD^{tree}' | cmp - "$out/project.revision"
git status --porcelain --untracked-files=all -- crates data "$fixture" "$scope" \
    Cargo.toml Cargo.lock tools/test_coverage_index.py | cmp - "$out/project-source.status"
