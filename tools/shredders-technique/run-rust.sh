#!/usr/bin/env bash
# Record ordinary Session choices and verify both stock replay readers headlessly.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
out=$(realpath -m "${1:?provide a fresh output directory}")
base=83116a8c509ee9a0bc5da6f81b18fca0e6b64177
scope=tools/shredders-technique
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
mkdir "$out" "$out/repeat"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
inputs=(Cargo.toml Cargo.lock crates data fixtures/shredders-technique "$scope" tools/test_coverage_index.py)
git status --porcelain --untracked-files=all -- "${inputs[@]}" >"$out/project-source.status"
test ! -s "$out/project-source.status"

printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
scratch=$(mktemp -d /var/tmp/shredders-technique-rust.XXXXXX)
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
export XDG_RUNTIME_DIR="$scratch/runtime" TMPDIR="$scratch/tmp"
export XDG_CONFIG_HOME="$scratch/config" XDG_CACHE_HOME="$scratch/cache" XDG_DATA_HOME="$scratch/data"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=5
export CARGO_TARGET_DIR="$(realpath -m "${2:-$out/target}")"
mkdir -m 700 "$XDG_RUNTIME_DIR" "$TMPDIR"
rustc --version >"$out/rustc.version"
cargo --version >"$out/cargo.version"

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
    SHREDDER_RECORDINGS="$dir/recordings" SHREDDER_PROJECTIONS="$dir/projections" \
        cargo test --offline --locked -p mtg-runner --lib shredders_technique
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
capture binaries cargo build --offline --locked -p mtg-runner -p mtg-desktop --bins
(cd "$CARGO_TARGET_DIR/debug" && sha256sum mtg-runner mtg-desktop mtg-desktop-worker) >"$out/binaries.sha256"
capture strict-replays python3 "$scope/validate.py" replays "$out" "$CARGO_TARGET_DIR/debug" "$out/replays.json"

base_tree="$scratch/base"
mkdir "$base_tree"
git archive "$base" Cargo.toml Cargo.lock crates fixtures \
    data/oracle/{nameable,land-only}-card-names.json |
    tar -x -C "$base_tree"
capture catalogue-current-build cargo build --offline --locked -p mtg-cards
capture catalogue-base-build env "CARGO_TARGET_DIR=$base_tree/target" cargo build \
    --offline --locked --manifest-path "$base_tree/Cargo.toml" -p mtg-cards
capture catalogue-current catalogue "$CARGO_TARGET_DIR" "$scratch/current-catalogue" "$out/current-catalogue.txt"
capture catalogue-base catalogue "$base_tree/target" "$scratch/base-catalogue" "$out/base-catalogue.txt"
capture roster python3 "$scope/validate.py" roster \
    "$out/base-catalogue.txt" "$out/current-catalogue.txt" "$out/identity-a01.json"
capture development python3 "$scope/validate.py" development \
    "$out" "$CARGO_TARGET_DIR/debug/mtg-desktop" "$out/development.json"

# These desktop suites use in-memory egui events or headless worker IPC.
capture desktop cargo test --offline --locked -p mtg-desktop --features gui-tests --test decision_forms --test replay
capture libraries cargo test --offline --locked --workspace --lib
capture cards-policy-replay cargo test --offline --locked -p mtg-cards -p mtg-policy -p mtg-replay --tests
regressions=(cargo test --offline --locked -p mtg-runner
    --test m05_mechanics --test m07_session --test m07_workflows --test m09_card_copy
    --test negation --test graveyard_replacements --test gust)
if ! capture runner-regressions "${regressions[@]}"; then
    # Preserve the unfiltered failure and prove the error mismatch on the frozen
    # base before continuing with the rest of the selected regressions.
    case_name=decline_and_target_loss_leave_no_copy_or_cast_permission
    test "$(cat "$out/runner-regressions.exit")" -eq 101
    rg -Fq "test $case_name ... FAILED" "$out/runner-regressions.log"
    git rev-parse "$base" "$base^{tree}" >"$out/m09-baseline.revision"
    baseline_status=0
    capture m09-baseline env "CARGO_TARGET_DIR=$base_tree/target" cargo test --offline --locked \
        --manifest-path "$base_tree/Cargo.toml" -p mtg-runner --test m09_card_copy \
        "$case_name" -- --exact || baseline_status=$?
    test "$baseline_status" -eq 101
    for log in "$out/m09-baseline.log" "$out/runner-regressions.log"; do
        rg -Fq "test $case_name ... FAILED" "$log"
        rg -Fq 'left: Err(IllegalObject)' "$log"
        rg -Fq 'right: Err(Object)' "$log"
    done
    capture runner-regressions-except-baseline "${regressions[@]}" -- --skip "$case_name"
fi
capture session-atomic cargo test --offline --locked -p mtg-runner --test session \
    human_waits_and_invalid_actions_queries_and_revisions_are_atomic -- --exact
capture clippy cargo clippy --offline --locked --workspace --all-targets --all-features -- -D warnings
capture coverage env PYTHONPATH=tools python3 -m unittest \
    test_coverage_index test_coverage_reconcile test_c03_backlog test_selected_pool_freeze
capture selected-pool python3 tools/freeze_selected_pool.py --verify data/selected-pool/frozen
capture generated-c03 python3 tools/generate_c03_backlog.py --verify
capture historical-coverage python3 tools/verify_coverage_reconcile.py --mode historical
capture frozen-diff git diff --exit-code "$base" -- data docs/coverage docs/baselines docs/r01 \
    tickets/parallel-implementation/selected ':(exclude)docs/coverage/c03/shredders-technique/**'
a01=tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md
git show "$base:$a01" | sed -n '/<!-- C03 generated dependencies: begin -->/,$p' |
    cmp - <(sed -n '/<!-- C03 generated dependencies: begin -->/,$p' "$a01")
git rev-parse HEAD 'HEAD^{tree}' | cmp - "$out/project.revision"
git status --porcelain --untracked-files=all -- "${inputs[@]}" | cmp - "$out/project-source.status"
