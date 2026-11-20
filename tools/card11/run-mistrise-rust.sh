#!/usr/bin/env bash
# Validate the ordinary Session ports and seal their original-stop recordings.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
out=$(realpath -m "${1:?provide a fresh output directory}")
common=$(git rev-parse --path-format=absolute --git-common-dir)
mkdir "$out" "$out/recordings"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$out/target}"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export CARD11_MISTRISE_RECORDINGS_DIR="$out/recordings"
export XDG_CACHE_HOME="$out/cache" XDG_CONFIG_HOME="$out/config" XDG_DATA_HOME="$out/data"

lock="$common/magic-ai-serial-build.lock"
exec 9>>"$lock"
flock -x 9
printf 'Acquired %s at %s\n' "$lock" "$(date -u +%FT%TZ)" >"$out/build-lock.log"
trap 'flock -u 9; printf "Released at %s\n" "$(date -u +%FT%TZ)" >>"$out/build-lock.log"' EXIT
rustc -vV >"$out/rustc.version"
cargo -V >"$out/cargo.version"
cargo fmt --all -- --check >"$out/fmt.log" 2>&1
cargo test --locked --offline -j 1 --workspace --lib >"$out/library-tests.log" 2>&1
cargo test --locked --offline -j 1 -p mtg-cards \
    --test force_of_negation --test veil_loyalty --test replicate >"$out/card-tests.log" 2>&1
cargo test --locked --offline -j 1 -p mtg-runner \
    --test negation --test m02_session --test basic_land_decisions --test m09_ability_copy >"$out/runner-tests.log" 2>&1
cargo test --locked --offline -j 1 -p mtg-replay \
    --test m02_countering --test m06_land_subtypes --test m07_payment >"$out/replay-tests.log" 2>&1
cargo test --locked --offline -j 1 -p mtg-desktop --features gui-tests \
    --test decision_forms >"$out/headless-form-tests.log" 2>&1
cargo check --locked --offline -j 1 --workspace --all-targets --features mtg-desktop/gui-tests \
    >"$out/check.log" 2>&1
cargo build --locked --offline -j 1 -p mtg-runner --example verify_card11_mistrise \
    >"$out/build-verifier.log" 2>&1

verifier="$CARGO_TARGET_DIR/debug/examples/verify_card11_mistrise"
sha256sum <"$verifier" | cut -d ' ' -f 1 >"$out/verifier.sha256"
shopt -s nullglob
recordings=("$out/recordings/"*.json)
test "${#recordings[@]}" -eq 10
for recording in "${recordings[@]}"; do
    "$verifier" "$recording"
done >"$out/verify.log"
(cd "$out/recordings" && sha256sum ./*.json) >"$out/recordings.sha256"
