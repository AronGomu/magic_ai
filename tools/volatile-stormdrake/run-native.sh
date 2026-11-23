#!/usr/bin/env bash
# Run the printed card on an isolated archive of the selected pinned engine.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
mode=${3:-pristine}
case "$mode" in
    pristine|corrected) ;;
    *) printf 'Expected pristine or corrected mode\n' >&2; exit 2 ;;
esac
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        card=forge-gui/res/cardsfolder/v/volatile_stormdrake.txt
        tests=':(glob)**/src/test/**'
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        card=Mage.Sets/src/mage/cards/v/VolatileStormdrake.java
        tests=Mage.Tests
        ;;
    *) exit 2 ;;
esac
common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${STORMDRAKE_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
lock="$common/magic-ai-serial-build.lock"
class=MagicAiVolatileStormdrakeTest
test_classes=$class
if [[ "$engine" == xmage ]]; then
    original=org.mage.test.cards.single.mh3.VolatileStormdrakeTest
    test_classes+=",$original"
fi
mkdir "$out"
git rev-parse HEAD >"$out/project.revision"
git status --porcelain --untracked-files=all -- Cargo.toml Cargo.lock crates data fixtures/volatile-stormdrake tools/volatile-stormdrake \
    >"$out/project-source.status"
test ! -s "$out/project-source.status"
cp fixtures/volatile-stormdrake/windows.json "$out/input.json"
sha256sum "$0" "tools/volatile-stormdrake/$engine/$class.java" "$out/input.json" >"$out/inputs.sha256"
reference="$deps/references/$engine"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
status=0
git -C "$reference" grep -inE 'Volatile[[:space:]]+Stormdrake|VolatileStormdrake' "$pin" -- "$tests" >"$out/originals.log" || status=$?
if (( status > 1 )); then exit "$status"; fi
if [[ "$engine" == xmage ]]; then
    original_source="$module/src/test/java/${original//./\/}.java"
    git -C "$reference" show "$pin:$original_source" | sha256sum >"$out/original.sha256"
fi

exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >"$out/build-lock.log"
scratch=$(mktemp -d "$out/build-XXXXXX")
cleanup() {
    local status=$?
    printf '%s\n' "$status" >"$out/exit"
    rm -rf -- "$scratch"
    flock -u 9
    date -u +Released:%FT%TZ >>"$out/build-lock.log"
}
trap cleanup EXIT
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export XDG_CACHE_HOME="$scratch/cache" XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data"
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
mkdir "$out/projection" "$scratch/source" "$scratch/java-home" "$scratch/java-tmp"
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
git -C "$reference" archive "$pin" >"$scratch/source.tar"
sha256sum <"$scratch/source.tar" >"$out/archive.sha256"
tar -xf "$scratch/source.tar" -C "$scratch/source"
(cd "$scratch/source" && sha256sum "$card") >"$out/card.sha256"
card_manifest="$out/card.sha256"
if [[ "$mode" == corrected ]]; then
    patch="$out/same-controller-exchange.patch"
    cp "tools/volatile-stormdrake/$engine/same-controller-exchange.patch" "$patch"
    sha256sum "$patch" >"$out/patch.sha256"
    (cd "$scratch/source" && git apply "$patch")
    card_manifest="$out/corrected-card.sha256"
    (cd "$scratch/source" && sha256sum "$card") >"$card_manifest"
fi
adapter="$scratch/source/$module/src/test/java/${package//./\/}/$class.java"
test ! -e "$adapter"
install -D -m 644 "tools/volatile-stormdrake/$engine/$class.java" "$adapter"

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
status=0
(
    cd "$scratch/source"
    "$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am \
        "-Dtest=$test_classes" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.volatile-stormdrake.input=$out/input.json" "-Dmagicai.volatile-stormdrake.output=$out/projection" test
) >"$out/adapter.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
report="$reports/TEST-$package.$class.xml"
if [[ "$engine" == forge && ! -f "$report" ]]; then report="$reports/TEST-TestSuite.xml"; fi
if [[ -f "$report" ]]; then cp "$report" "$out/adapter.xml"; fi
if [[ "$engine" == xmage && -f "$reports/TEST-$original.xml" ]]; then
    cp "$reports/TEST-$original.xml" "$out/original.xml"
fi
(cd "$scratch/source" && sha256sum -c "$card_manifest") >"$out/card-check.log"
if (( status != 0 )); then exit "$status"; fi
test -s "$out/adapter.xml"
if [[ "$engine" == xmage ]]; then test -s "$out/original.xml"; fi
classes="$scratch/source/$module/target/test-classes/${package//./\/}"
(cd "$classes" && find . -name "$class*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
test -s "$out/classes.sha256"
