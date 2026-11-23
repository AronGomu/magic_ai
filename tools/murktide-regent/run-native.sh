#!/usr/bin/env bash
# Build a project-owned adapter against the unchanged pinned native cards.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
class=MagicAiMurktideRegentTest
mode=${3:-pristine}
case "$engine:$mode" in
    forge:pristine|xmage:pristine|xmage:corrected) ;;
    *) exit 2 ;;
esac
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        cards=(forge-gui/res/cardsfolder/{m/murktide_regent,t/tormods_crypt,t/torpor_orb,s/sphere_of_resistance,h/helm_of_awakening}.txt)
        suite=$class
        tests=':(glob)**/src/test/**'
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        cards=(Mage.Sets/src/mage/cards/{m/MurktideRegent,t/TormodsCrypt,t/TorporOrb,s/SphereOfResistance,h/HelmOfAwakening}.java
               Mage.Tests/src/test/java/org/mage/test/cards/{abilities/keywords/DelveTest,cost/modification/PayDelveFromCommandZoneTest}.java)
        suite="$class,DelveTest,PayDelveFromCommandZoneTest"
        tests=Mage.Tests
        ;;
    *) exit 2 ;;
esac
common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${MURKTIDE_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- Cargo.toml Cargo.lock crates data \
    fixtures/murktide-regent tools/murktide-regent >"$out/project-source.status"
test ! -s "$out/project-source.status"
cp fixtures/murktide-regent/windows.json "$out/input.json"
sha256sum "$0" "tools/murktide-regent/$engine/$class.java" "$out/input.json" >"$out/inputs.sha256"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
status=0
git -C "$reference" grep -inE 'Murktide[ _-]*Regent|class (DelveTest|PayDelveFromCommandZoneTest)' "$pin" -- "$tests" >"$out/originals.log" || status=$?
if (( status > 1 )); then exit "$status"; fi

exec 9>>"$lock"
flock -x 9
printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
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
(cd "$scratch/source" && sha256sum "${cards[@]}") >"$out/cards.sha256"
adapter="$scratch/source/$module/src/test/java/${package//./\/}/$class.java"
test ! -e "$adapter"
install -D -m 644 "tools/murktide-regent/$engine/$class.java" "$adapter"
if [[ "$mode" == corrected ]]; then
    cp tools/murktide-regent/xmage/delve-adjusted-cost*.patch "$out/"
    sha256sum "$out"/delve-adjusted-cost*.patch >"$out/patches.sha256"
    (cd "$scratch/source" && git apply "$out"/delve-adjusted-cost*.patch)
fi

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
status=0
(
    cd "$scratch/source"
    "$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am \
        "-Dtest=$suite" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.murktide.input=$out/input.json" "-Dmagicai.murktide.output=$out/projection" test
) >"$out/adapter.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
report="$reports/TEST-$package.$class.xml"
if [[ "$engine" == forge && ! -f "$report" ]]; then report="$reports/TEST-TestSuite.xml"; fi
if [[ -f "$report" ]]; then cp "$report" "$out/adapter.xml"; fi
if [[ "$engine" == xmage ]]; then
    for original in "$reports"/TEST-*.{DelveTest,PayDelveFromCommandZoneTest}.xml; do
        if [[ -f "$original" ]]; then cp "$original" "$out/"; fi
    done
fi
(cd "$scratch/source" && sha256sum -c "$out/cards.sha256") >"$out/cards-check.log"
if (( status != 0 )); then exit "$status"; fi
test -s "$out/adapter.xml"
classes="$scratch/source/$module/target/test-classes/${package//./\/}"
(cd "$classes" && find . -name "$class*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
test -s "$out/classes.sha256"
