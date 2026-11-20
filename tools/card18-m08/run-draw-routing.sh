#!/usr/bin/env bash
# Run the headless Rust replay or the authored adapter on a fresh pinned archive.
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"
out=$(realpath -m "${1:?provide a fresh output directory}")
engine=${2:?provide rust, forge or xmage}
test "$#" -le 3
mode=${3:-}
case "$mode" in
    '')
        fixture=fixtures/card18-m08/draw-routing.json
        rust_test=printed_draw_routing_and_observers_replay_in_both_seats
        ;;
    --redirect-empty-destination)
        fixture=fixtures/card18-m08/redirect-empty-destination.json
        rust_test=bauble_redirect_to_empty_library_loses_for_the_recipient
        ;;
    *) printf 'Unknown scenario option %s\n' "$3" >&2; exit 2 ;;
esac
test_class=MagicAiBaubleDrawRoutingTest
case "$engine" in
    rust) ;;
    forge) module=forge-gui-desktop; package=forge.ai.simulation ;;
    xmage) module=Mage.Tests; package=org.mage.test.magicai ;;
    *) printf 'Unknown engine %s\n' "$engine" >&2; exit 2 ;;
esac

common=$(git rev-parse --path-format=absolute --git-common-dir)
deps="$(dirname "$common")/.tmp"
mkdir "$out" "$out/traces"
cp "$fixture" "$out/input.json"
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
    export CARGO_INCREMENTAL=0 MTG_BAUBLE_DRAW_ROUTING_EVIDENCE="$out/traces"
    rustc --version >"$out/rustc-version.txt"
    cargo --version >"$out/cargo-version.txt"
    cargo test --locked --offline -j 1 -p mtg-runner --test bauble_draw_routing -- "$rust_test" --exact --nocapture \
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
helper="$module/src/test/java/magicai/BaubleDrawRoutingTrace.java"
test ! -e "$source/$adapter"
test ! -e "$source/$helper"
install -D -m 644 "tools/card18-m08/$engine/$test_class.java" "$source/$adapter"
install -D -m 644 tools/card18-m08/BaubleDrawRoutingTrace.java "$source/$helper"
(cd "$source" && sha256sum "$adapter" "$helper") >"$out/adapter.sha256"

status=0
tests="$package.$test_class"
originals=()
if [[ $engine == xmage && -z $mode ]]; then
    originals=(
        'org.mage.test.cards.replacement.DrawEffectsTest'
        'org.mage.test.cards.watchers.SpiritOfTheLabyrinthTest'
    )
    tests+=",${originals[0]}#testNotionThief+testNotionThief2+testNotionThiefReflection1+testNotionThiefReflection2+testNotionThiefReflection3+testReflectionNotionThief1+testAncientExcavationNotionThief,${originals[1]}"
fi
(
    cd "$source"
    "$maven" -B -ntp -o "-Dmaven.repo.local=$out/m2" -pl "$module" -am \
        "-Dtest=$tests" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$out/java-home" \
        "-Dmagicai.bauble.input=$out/input.json" "-Dmagicai.bauble.output=$out/traces" test
) >"$out/maven.log" 2>&1 || status=$?
printf '%s\n' "$status" >"$out/maven.exit"
report="$source/$module/target/surefire-reports/TEST-$package.$test_class.xml"
if [[ -f $report ]]; then cp "$report" "$out/junit.xml"; fi
for original in "${originals[@]}"; do
    report="$source/$module/target/surefire-reports/TEST-$original.xml"
    if [[ -f $report ]]; then cp "$report" "$out/${original##*.}.xml"; fi
done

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
    for original in "${originals[@]}"; do test -f "$out/${original##*.}.xml"; done
    python3 - "$out/input.json" "$out/traces" <<'CHECK'
import json
from pathlib import Path
import sys

fixture, traces = map(Path, sys.argv[1:])
for case in json.loads(fixture.read_text())["cases"]:
    for seat in ("One", "Two"):
        if not (traces / f"{case}-{seat}.json").is_file():
            sys.exit(f"missing {case}-{seat}.json")
CHECK
fi
exit "$status"
