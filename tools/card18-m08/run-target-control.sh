#!/usr/bin/env bash
# Run the headless Rust replay or the authored adapter on a fresh pinned archive.
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"
out=$(realpath -m "${1:?provide a fresh output directory}")
engine=${2:?provide rust, forge or xmage}
test "$#" -eq 2
test_class=MagicAiBaubleTargetControlTest
case "$engine" in
    rust) ;;
    forge) module=forge-gui-desktop; package=forge.ai.simulation ;;
    xmage) module=Mage.Tests; package=org.mage.test.magicai ;;
    *) printf 'Unknown engine %s\n' "$engine" >&2; exit 2 ;;
esac

common=$(git rev-parse --path-format=absolute --git-common-dir)
deps="$(dirname "$common")/.tmp"
mkdir "$out" "$out/traces"
cp fixtures/card18-m08/target-protection-control.json "$out/input.json"
git rev-parse HEAD >"$out/project.revision"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR

lock="$common/magic-ai-serial-build.lock"
exec 9>>"$lock"
flock -x 9
probe=0
flock -n "$lock" true || probe=$?
printf 'Lock %s\nConcurrent acquisition exit %s\n' "$lock" "$probe" >"$out/build-lock.log"
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
trap 'date -u +Released:%FT%TZ >>"$out/build-lock.log"; flock -u 9' EXIT
test "$probe" -eq 1

if [[ $engine == rust ]]; then
    export CARGO_TARGET_DIR="$out/target" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
    export CARGO_INCREMENTAL=0 MTG_BAUBLE_TARGET_CONTROL_EVIDENCE="$out/traces"
    rustc --version >"$out/rustc-version.txt"
    cargo --version >"$out/cargo-version.txt"
    cargo test --locked --offline -j 1 -p mtg-runner --test bauble_target_control -- --nocapture \
        >"$out/replay-tests.log" 2>&1
    cargo build --locked --offline -j 1 -p mtg-runner --bin mtg-runner >"$out/build.log" 2>&1
    runner="$CARGO_TARGET_DIR/debug/mtg-runner"
    sha256sum <"$runner" >"$out/runner.sha256"
    for recording in "$out"/traces/*.replay.json; do
        printf 'Verifying %s\n' "${recording##*/}"
        "$runner" rules-verify "$recording"
    done >"$out/verify.log" 2>&1
    exit 0
fi

export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java-version.txt" 2>&1
"$maven" --version >"$out/maven-version.txt"

source="$out/source"
mkdir "$source" "$out/java-home"
cp -a --reflink=auto "$deps/m2" "$out/m2"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
git -C "$deps/references/$engine" archive "$pin" >"$out/source.tar"
sha256sum <"$out/source.tar" >"$out/archive.sha256"
tar -xf "$out/source.tar" -C "$source"
adapter="$module/src/test/java/${package//./\/}/$test_class.java"
test ! -e "$source/$adapter"
install -D -m 644 "tools/card18-m08/$engine/$test_class.java" "$source/$adapter"
(cd "$source" && sha256sum "$adapter") >"$out/adapter.sha256"

status=0
(
    cd "$source"
    "$maven" -B -ntp -o "-Dmaven.repo.local=$out/m2" -pl "$module" -am \
        "-Dtest=$package.$test_class" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$out/java-home" \
        "-Dmagicai.bauble.input=$out/input.json" "-Dmagicai.bauble.output=$out/traces" test
) >"$out/maven.log" 2>&1 || status=$?
printf '%s\n' "$status" >"$out/maven.exit"
report="$source/$module/target/surefire-reports/TEST-$package.$test_class.xml"
if [[ -f $report ]]; then cp "$report" "$out/junit.xml"; fi

python3 - "$out/source.tar" "$source" >"$out/source-check.json" <<'PY'
import hashlib
import json
from pathlib import Path
import sys
import tarfile

archive, source = map(Path, sys.argv[1:])
changed = []
count = 0
with tarfile.open(archive) as snapshot:
    for member in snapshot:
        if not member.isfile():
            continue
        count += 1
        with snapshot.extractfile(member) as archived:
            expected = hashlib.file_digest(archived, "sha256").digest()
        path = source / member.name
        if not path.is_file():
            changed.append(member.name)
            continue
        with path.open("rb") as current:
            if hashlib.file_digest(current, "sha256").digest() != expected:
                changed.append(member.name)
print(json.dumps({"files": count, "changed": changed}, indent=2))
sys.exit(bool(changed))
PY
(cd "$source" && sha256sum --check "$out/adapter.sha256") >"$out/adapter-check.log"
if (( status == 0 )); then
    test -f "$out/junit.xml"
    for case_name in unprotected hexproof veil; do
        for seat in One Two; do
            test -f "$out/traces/$case_name-$seat.json"
        done
    done
fi
exit "$status"
