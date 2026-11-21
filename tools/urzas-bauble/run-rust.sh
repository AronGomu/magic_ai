#!/usr/bin/env bash
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
out=$(realpath -m "${1:?provide a fresh output directory}")
common=$(git rev-parse --path-format=absolute --git-common-dir)
lock="$common/magic-ai-serial-build.lock"
mkdir "$out" "$out/recordings" "$out/projection" "$out/tmp"
git rev-parse HEAD HEAD^{tree} >"$out/source.revision"
sha256sum "$0" Cargo.lock fixtures/urzas-bauble/windows.json >"$out/inputs.sha256"
rustc --version >"$out/rustc.version"
cargo --version >"$out/cargo.version"

exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >"$out/build-lock.log"
trap 'status=$?; printf "%s\n" "$status" >"$out/exit"; flock -u 9; date -u +Released:%FT%TZ >>"$out/build-lock.log"' EXIT
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_TARGET_DIR="${URZAS_BAUBLE_CARGO_TARGET:-$out/target}" TMPDIR="$out/tmp"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export URZAS_BAUBLE_RECORDINGS="$out/recordings" URZAS_BAUBLE_PROJECTIONS="$out/projection"

cargo fmt --all --check >"$out/fmt.log" 2>&1
cargo test --locked --offline -j 2 -p mtg-core -p mtg-cards -p mtg-policy -p mtg-replay \
    >"$out/tests.log" 2>&1
cargo test --locked --offline -j 2 -p mtg-runner --lib \
    --test bauble_draw_loss --test bauble_draw_routing --test bauble_schedule \
    --test bauble_target_control --test channeler_bauble --test decision_contract \
    --test m08_turn_schedule --test private_library >>"$out/tests.log" 2>&1
cargo test --locked --offline -j 2 -p mtg-desktop --features gui-tests --test decision_forms \
    >"$out/form-tests.log" 2>&1
cargo clippy --locked --offline -j 2 --workspace --all-targets --features mtg-desktop/gui-tests -- -D warnings \
    >"$out/clippy.log" 2>&1
cargo build --locked --offline -j 2 -p mtg-runner --bin mtg-runner >"$out/build.log" 2>&1
runner="$CARGO_TARGET_DIR/debug/mtg-runner"
sha256sum "$runner" >"$out/runner.sha256"
for recording in "$out"/recordings/*.json; do
    printf 'Verifying %s\n' "${recording##*/}"
    "$runner" rules-verify "$recording"
done >"$out/verify.log" 2>&1
