#!/usr/bin/env bash
# Run authored response cases and relevant native originals from a clean archive.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
shared=$(git rev-parse --path-format=absolute --git-common-dir)
deps="$(dirname "$shared")/.tmp"
out=$(realpath -m "${1:?provide a fresh output directory}")
engine=${2:-xmage}
case "$engine" in
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        adapter=MagicAiCutterResponseTest
        original=org.mage.test.cards.triggers.SpellCastTriggerTest
        original_filter="$original#testMonasteryMentor"
        ;;
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        adapter=ForgeCutterResponseTest
        original=forge.ai.ProwessTimingTest
        original_filter="$original"
        ;;
    *) echo "Expected xmage or forge" >&2; exit 2 ;;
esac
mkdir "$out" "$out/traces"
exec 9>>"$shared/magic-ai-serial-build.lock"
flock -x 9
if flock -n "$shared/magic-ai-serial-build.lock" true; then
    echo "Shared BUILD lock is not exclusive" >&2
    exit 1
fi
date -u +%FT%TZ >"$out/build-lock-acquired"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
scratch=$(mktemp -d "$out/build-XXXXXX")
trap 'rm -rf -- "$scratch"' EXIT
mkdir "$scratch/source" "$scratch/java-home"
git -C "$deps/references/$engine" archive "$pin" >"$scratch/source.tar"
sha256sum "$scratch/source.tar" >"$out/archive.sha256"
tar -xf "$scratch/source.tar" -C "$scratch/source"
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
cp fixtures/card06/flurry.json "$out/input.json"
testdir="$scratch/source/$module/src/test/java/${package//./\/}"
mkdir -p "$testdir"
test ! -e "$testdir/$adapter.java"
cp "tools/card06/$adapter.java" "$testdir/"
sha256sum "$out/input.json" "$testdir/$adapter.java" >"$out/inputs.sha256"
status=0
(
    cd "$scratch/source"
    "$deps/toolchains/apache-maven-3.9.11/bin/mvn" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" \
        -pl "$module" -am "-Dtest=$package.$adapter,$original_filter" \
        -Dsurefire.failIfNoSpecifiedTests=false -Djava.awt.headless=true "-Duser.home=$scratch/java-home" \
        "-Dmagicai.card06.input=$out/input.json" "-Dmagicai.card06.output=$out/traces" test
) >"$out/maven.log" 2>&1 || status=$?
printf '%s\n' "$status" >"$out/exit"
reports=("$package.$adapter" "$original")
if [[ "$engine" == forge ]]; then
    reports=(TestSuite)
fi
for class in "${reports[@]}"; do
    report="$scratch/source/$module/target/surefire-reports/TEST-$class.xml"
    if [[ -f "$report" ]]; then
        cp "$report" "$out/$class.xml"
    elif (( status == 0 )); then
        exit 1
    fi
done
flock -u 9
date -u +%FT%TZ >"$out/build-lock-released"
exit "$status"
