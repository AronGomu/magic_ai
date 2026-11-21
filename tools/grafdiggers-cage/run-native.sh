#!/usr/bin/env bash
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
class=MagicAiGrafdiggersCageTest
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        card=forge-gui/res/cardsfolder/g/grafdiggers_cage.txt
        tests=':(glob)**/src/test/**'
        suites="$class"
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        card=Mage.Sets/src/mage/cards/g/GrafdiggersCage.java
        tests=Mage.Tests
        suites="$class,GrafdiggersCageTest"
        ;;
    *) exit 2 ;;
esac
common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${GRAFDIGGERS_CAGE_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
lock="$common/magic-ai-serial-build.lock"
mkdir "$out"
git rev-parse HEAD >"$out/project.revision"
sha256sum "$0" "tools/grafdiggers-cage/$engine/$class.java" >"$out/inputs.sha256"
reference="$deps/references/$engine"
pin=$(jq -r --arg engine "$engine" '.[$engine].revision' data/reference-engines.json)
printf '%s\n' "$pin" >"$out/revision"
status=0
git -C "$reference" grep -inE "Grafdigger.?s Cage|GrafdiggersCage|grafdiggers_cage" "$pin" \
    -- "$tests" >"$out/originals.log" || status=$?
if (( status > 1 )); then exit "$status"; fi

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
if [[ "$engine" == xmage ]]; then
    original=Mage.Tests/src/test/java/org/mage/test/cards/single/dka/GrafdiggersCageTest.java
    (cd "$scratch/source" && sha256sum "$original") >"$out/original.sha256"
fi
adapter="$scratch/source/$module/src/test/java/${package//./\/}/$class.java"
test ! -e "$adapter"
install -D -m 644 "tools/grafdiggers-cage/$engine/$class.java" "$adapter"
cp "$adapter" "$out/$class.java"

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
status=0
(
    cd "$scratch/source"
    "$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am \
        "-Dtest=$suites" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.cage.output=$out/projection" test
) >"$out/adapter.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
for report in "$reports"/TEST-*.xml; do
    [[ ! -f "$report" ]] || cp "$report" "$out/"
done
(cd "$scratch/source" && sha256sum -c "$out/card.sha256") >"$out/card-check.log"
classes="$scratch/source/$module/target/test-classes/${package//./\/}"
if [[ -d "$classes" ]]; then
    (cd "$classes" && find . -name "$class*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
fi
if (( status != 0 )); then exit "$status"; fi
test -s "$out/classes.sha256"
test -s "$out/TEST-$package.$class.xml" || test -s "$out/TEST-TestSuite.xml"
if [[ "$engine" == xmage ]]; then
    test -s "$out/TEST-org.mage.test.cards.single.dka.GrafdiggersCageTest.xml"
fi
