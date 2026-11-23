#!/usr/bin/env bash
# Run the paired Rust decisions, stock replay readers and integration guards.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
out=$(realpath -m "${1:?provide a fresh output directory}")
base=3c773af7
scope=tools/baleful-strix
common=$(git rev-parse --path-format=absolute --git-common-dir)
primary=$(dirname "$common")
lock="$common/magic-ai-serial-build.lock"
mkdir "$out" "$out/repeat"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
inputs=(Cargo.toml Cargo.lock crates data fixtures/baleful-strix "$scope" tools/test_coverage_index.py)
git status --porcelain --untracked-files=all -- "${inputs[@]}" >"$out/project-source.status"
test ! -s "$out/project-source.status"

scratch=$(mktemp -d /var/tmp/baleful-strix-rust.XXXXXX)
cleanup() {
    local status=$?
    printf '%s\n' "$status" >"$out/exit"
    rm -rf -- "$scratch"
}
trap cleanup EXIT
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
unset DESKTOP_STARTUP_ID XDG_ACTIVATION_TOKEN
export XDG_RUNTIME_DIR="$scratch/runtime" TMPDIR="$scratch/tmp"
export XDG_CONFIG_HOME="$scratch/config" XDG_CACHE_HOME="$scratch/cache" XDG_DATA_HOME="$scratch/data"
export CARGO_TARGET_DIR="$(realpath -m "${2:-$out/target}")"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export CARGO_BUILD_JOBS=5
mkdir -m 700 "$XDG_RUNTIME_DIR" "$TMPDIR"
rustc --version >"$out/rustc.version"
cargo --version >"$out/cargo.version"
printf '%s\n' "$lock" >"$out/build-lock.log"

capture() {
    local name=$1 status=0
    shift
    printf '%q ' "$@" >"$out/$name.command"
    printf '\n' >>"$out/$name.command"
    "$@" >"$out/$name.log" 2>&1 || status=$?
    printf '%s\n' "$status" >"$out/$name.exit"
    return "$status"
}

build() (
    local command=$1
    printf '%s %s\n' "$(date -u +Queued:%FT%TZ)" "$*" >>"$out/build-lock.log"
    flock -x 9 || exit
    printf '%s %s\n' "$(date -u +Acquired:%FT%TZ)" "$command" >>"$out/build-lock.log"
    trap 'printf "%s %s\n" "$(date -u +Released:%FT%TZ)" "$command" >>"$out/build-lock.log"' EXIT
    "$@"
) 9>>"$lock"

focused() {
    local dir=$1
    mkdir "$dir/recordings" "$dir/projections" || return
    STRIX_RECORDINGS="$dir/recordings" STRIX_PROJECTIONS="$dir/projections" \
        build cargo test --locked --offline -p mtg-runner --lib baleful_strix
}

catalogue() {
    local target=$1 exe=$2 output=$3
    build rustc --edition=2024 - --extern "mtg_cards=$target/debug/libmtg_cards.rlib" \
        -L "dependency=$target/debug/deps" -o "$exe" <<'RS'
fn main() {
    for name in mtg_cards::turn_scenario_definitions().keys() {
        println!("{name}");
    }
}
RS
    "$exe" >"$output"
}

capture formatting cargo fmt --all -- --check
capture focused focused "$out"
capture repeat focused "$out/repeat"
for collection in recordings projections; do
    diff -qr "$out/$collection" "$out/repeat/$collection"
done >"$out/determinism.log"
capture binaries build cargo build --locked --offline -p mtg-runner -p mtg-desktop --bins
(cd "$CARGO_TARGET_DIR/debug" && sha256sum mtg-runner mtg-desktop mtg-desktop-worker) >"$out/binaries.sha256"
capture strict-replays python3 "$scope/validate.py" replays "$out" "$CARGO_TARGET_DIR/debug" "$out/replays.json"

base_tree="$scratch/base"
mkdir "$base_tree"
git archive "$base" Cargo.toml Cargo.lock crates data/oracle/{nameable,land-only}-card-names.json |
    tar -x -C "$base_tree"
capture catalogue-current-build build cargo build --locked --offline -p mtg-cards
capture catalogue-base-build build env "CARGO_TARGET_DIR=$base_tree/target" cargo build \
    --locked --offline --manifest-path "$base_tree/Cargo.toml" -p mtg-cards
capture catalogue-current catalogue "$CARGO_TARGET_DIR" "$scratch/current-catalogue" "$out/current-catalogue.txt"
capture catalogue-base catalogue "$base_tree/target" "$scratch/base-catalogue" "$out/base-catalogue.txt"
capture roster python3 "$scope/validate.py" roster \
    "$out/base-catalogue.txt" "$out/current-catalogue.txt" "$out/identity-a01.json"
capture development python3 "$scope/validate.py" development \
    "$out" "$CARGO_TARGET_DIR/debug/mtg-desktop" "$out/development.json"

# Use in-memory egui input and headless worker IPC.
capture desktop build cargo test --locked --offline -p mtg-desktop --features gui-tests \
    --test decision_forms --test replay
capture libraries build cargo test --locked --offline --workspace --lib
capture cards-policy-replay build cargo test --locked --offline -p mtg-cards -p mtg-policy -p mtg-replay --tests
capture runner-regressions build cargo test --locked --offline -p mtg-runner \
    --test draws --test cantrips --test gust --test m09_ability_copy --test m09_card_copy --test m09_stack_copy
capture clippy build cargo clippy --locked --offline --workspace --all-targets --all-features -- -D warnings

historical() (
    local history="$scratch/history"
    mkdir -p "$history/.tmp/references" || exit
    git archive HEAD | tar -x -C "$history" || exit
    ln -s "$primary/artifacts" "$history/artifacts" || exit
    ln -s "$primary/.tmp/references/xmage" "$history/.tmp/references/xmage" || exit
    cd "$history" || exit
    PYTHONPATH=tools python3 -m unittest test_coverage_index test_coverage_reconcile \
        test_c03_backlog test_selected_pool_freeze &&
        python3 tools/verify_coverage_reconcile.py --mode historical
)
capture historical-coverage historical
capture selected-pool python3 tools/freeze_selected_pool.py --verify data/selected-pool/frozen
capture generated-c03 python3 tools/generate_c03_backlog.py --verify
capture frozen-diff git diff --exit-code "$base" -- data docs/coverage docs/baselines docs/r01 \
    tickets/parallel-implementation/selected ':(exclude)docs/coverage/c03/baleful-strix/**'
a01=tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md
git show "$base:$a01" | sed -n '/<!-- C03 generated dependencies: begin -->/,$p' |
    cmp - <(sed -n '/<!-- C03 generated dependencies: begin -->/,$p' "$a01")
git rev-parse HEAD 'HEAD^{tree}' | cmp - "$out/project.revision"
git status --porcelain --untracked-files=all -- "${inputs[@]}" | cmp - "$out/project-source.status"
