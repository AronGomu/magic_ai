#!/usr/bin/env bash
# Exercise Session submissions and independently verify each sealed recording.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
out=$(realpath -m "${1:?provide a fresh output directory}")
suite=${2:-windows}
case "$suite" in
    windows|gates) ;;
    *) printf 'Expected windows or gates\n' >&2; exit 2 ;;
esac
shared=$(git rev-parse --path-format=absolute --git-common-dir)
registry="${CARGO_HOME:-$HOME/.cargo}/registry"
mkdir "$out" "$out/recordings"
exec 9>>"$shared/magic-ai-serial-build.lock"
flock -x 9
date -u +Acquired:%FT%TZ >"$out/build-lock.log"
scratch=$(mktemp -d "$out/build-XXXXXX")
cleanup() {
    rm -rf -- "$scratch"
    flock -u 9
    date -u +Released:%FT%TZ >>"$out/build-lock.log"
}
trap cleanup EXIT
if flock -n "$shared/magic-ai-serial-build.lock" true; then
    printf 'Shared BUILD lock is not exclusive\n' >&2
    exit 1
fi
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_HOME="$scratch/cargo" CARGO_TARGET_DIR="$scratch/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
if [[ "$suite" == gates ]]; then
    mkdir "$out/choices"
    export CARD07_CONSIGN_EVIDENCE_DIR="$out/recordings" CARD07_PRINTED_EVIDENCE_DIR="$out/recordings"
    export CARD07_GATE_CHOICES_DIR="$out/choices"
else
    export CARD07_DAZE_EVIDENCE_DIR="$out/recordings"
fi
mkdir "$CARGO_HOME"
cp -a --reflink=auto "$registry" "$CARGO_HOME/registry"
cp "fixtures/card07/daze-$suite.json" "$out/input.json"
git rev-parse HEAD >"$out/project.revision"
git rev-parse HEAD:crates >"$out/base-crates.tree"
rustc -vV >"$out/rustc.version"
cargo -V >"$out/cargo.version"
cargo fmt --all -- --check >"$out/fmt.log" 2>&1

cargo test --locked --offline -j 1 -p mtg-runner --lib >"$out/session.log" 2>&1
cargo test --locked --offline -j 1 -p mtg-cards --test daze >"$out/daze.log" 2>&1
cargo test --locked --offline -j 1 -p mtg-replay --test m02_countering >"$out/countering.log" 2>&1
cargo build --locked --offline -j 1 -p mtg-runner --bin mtg-runner >"$out/build.log" 2>&1
runner="$CARGO_TARGET_DIR/debug/mtg-runner"
sha256sum <"$runner" | cut -d ' ' -f 1 >"$out/runner.sha256"
for record in "$out/recordings/"*.json; do
    printf 'Verifying %s\n' "$(basename "$record")"
    "$runner" rules-verify "$record"
done >"$out/verify.log" 2>&1
printf '0\n' >"$out/exit"
