#!/usr/bin/env bash
# Run one pinned native adapter from a clean source archive.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide xmage or forge}
out=$(realpath -m "${2:?provide a fresh output directory}")
suite=${3:-windows}
case "$suite" in
    windows|gates) ;;
    *) printf 'Expected windows or gates\n' >&2; exit 2 ;;
esac
case "$engine" in
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        card_source=Mage.Sets/src/mage/cards/d/Daze.java
        consign_source=Mage.Sets/src/mage/cards/c/ConsignToMemory.java
        orb_source=Mage.Sets/src/mage/cards/t/TorporOrb.java
        ;;
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        card_source=forge-gui/res/cardsfolder/d/daze.txt
        consign_source=forge-gui/res/cardsfolder/c/consign_to_memory.txt
        orb_source=forge-gui/res/cardsfolder/t/torpor_orb.txt
        ;;
    *) printf 'Expected xmage or forge\n' >&2; exit 2 ;;
esac

shared=$(git rev-parse --path-format=absolute --git-common-dir)
deps="$(dirname "$shared")/.tmp"
mkdir "$out" "$out/projection"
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
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
export XDG_CACHE_HOME="$scratch/cache" XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data"
mkdir "$scratch/source" "$scratch/java-home" "$scratch/java-tmp"
cp -a --reflink=auto "$deps/m2" "$scratch/m2"

pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
git rev-parse HEAD >"$out/project.revision"
git -C "$deps/references/$engine" archive "$pin" >"$scratch/source.tar"
sha256sum <"$scratch/source.tar" | cut -d ' ' -f 1 >"$out/archive.sha256"
tar -xf "$scratch/source.tar" -C "$scratch/source"
sha256sum <"$scratch/source/$card_source" | cut -d ' ' -f 1 >"$out/daze-source.sha256"
if [[ "$suite" == gates ]]; then
    sha256sum <"$scratch/source/$consign_source" | cut -d ' ' -f 1 >"$out/consign-source.sha256"
    sha256sum <"$scratch/source/$orb_source" | cut -d ' ' -f 1 >"$out/orb-source.sha256"
fi

test_class=MagicAiDazeWindowsTest
adapter="$scratch/source/$module/src/test/java/${package//./\/}/$test_class.java"
test ! -e "$adapter"
mkdir -p "$(dirname "$adapter")"
cp "tools/card07/$engine/$test_class.java" "$adapter"
cp "fixtures/card07/daze-$suite.json" "$out/input.json"
sha256sum <"$adapter" | cut -d ' ' -f 1 >"$out/adapter.sha256"

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
status=0
(
    cd "$scratch/source"
    "$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am \
        "-Dtest=$package.$test_class" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.card07.input=$out/input.json" "-Dmagicai.card07.output=$out/projection" test
) >"$out/maven.log" 2>&1 || status=$?
printf '%s\n' "$status" >"$out/exit"
reports="$scratch/source/$module/target/surefire-reports"
report="$reports/TEST-$package.$test_class.xml"
if [[ "$engine" == forge && ! -f "$report" ]]; then report="$reports/TEST-TestSuite.xml"; fi
if [[ -f "$report" ]]; then cp "$report" "$out/junit.xml"; fi
class_dir="$scratch/source/$module/target/test-classes/${package//./\/}"
if [[ -d "$class_dir" ]]; then
    (cd "$class_dir" && find . -name "$test_class*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
fi
if (( status != 0 )); then exit "$status"; fi
test -s "$out/junit.xml"
test -s "$out/classes.sha256"
