#!/usr/bin/env bash
# Run the adapters against pristine pinned sources in isolated headless JVMs.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
class=MagicAiSnowCoveredIslandTest
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        cards=(forge-gui/res/cardsfolder/{s/snow_covered_island,s/snow_covered_mountain,f/flooded_strand,b/bloodstained_mire,d/daze,l/lightning_bolt}.txt)
        inventory=':(glob)**/src/test/**'
        suites="$class,CardDbCardMockTestCase#testSnowCoveredBasicLandsWithCartArtPreference"
        originals=(
            forge-gui-desktop/src/test/java/forge/card/CardDbCardMockTestCase.java
            forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloGraveyardLandsTest.java
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        cards=(Mage.Sets/src/mage/cards/{s/SnowCoveredIsland,s/SnowCoveredMountain,f/FloodedStrand,b/BloodstainedMire,d/Daze,l/LightningBolt}.java)
        inventory=Mage.Tests
        suites="$class,GravenLoreTest#test_scry2,ManaWasSpentToCastTest#testSnowMana3"
        originals=(
            Mage.Tests/src/test/java/org/mage/test/cards/single/khm/GravenLoreTest.java
            Mage.Tests/src/test/java/org/mage/test/cards/conditional/ManaWasSpentToCastTest.java
            Mage.Tests/src/test/java/org/mage/test/sets/BoosterGenerationTest.java
        )
        ;;
    *) printf 'Expected forge or xmage\n' >&2; exit 2 ;;
esac

common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${SNOW_ISLAND_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out"
git rev-parse HEAD >"$out/project.revision"
git status --porcelain --untracked-files=all -- Cargo.toml Cargo.lock crates data tools/snow-covered-island \
    >"$out/project-source.status"
test ! -s "$out/project-source.status"
source="tools/snow-covered-island/$engine/$class.java"
sha256sum tools/snow-covered-island/run-native.sh "$source" >"$out/inputs.sha256"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
status=0
git -C "$reference" grep -inE 'snow[ _-]?covered[ _-]?island' "$pin" -- "$inventory" \
    >"$out/originals.log" || status=$?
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
(cd "$scratch/source" && sha256sum "${cards[@]}" "${originals[@]}") >"$out/reference-inputs.sha256"
adapter="$scratch/source/$module/src/test/java/${package//./\/}/$class.java"
test ! -e "$adapter"
install -D -m 644 "$source" "$adapter"

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
status=0
(
    cd "$scratch/source"
    "$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am \
        "-Dtest=$suites" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.output=$out/projection" test
) >"$out/maven.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
for report in "$reports"/TEST-*.xml; do
    [[ ! -f "$report" ]] || cp "$report" "$out/"
done
(cd "$scratch/source" && sha256sum -c "$out/reference-inputs.sha256") >"$out/reference-inputs-check.log"
if (( status != 0 )); then exit "$status"; fi
classes="$scratch/source/$module/target/test-classes/${package//./\/}"
(cd "$classes" && find . -name "$class*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
test -s "$out/classes.sha256"
test -s "$out/TEST-$package.$class.xml" || test -s "$out/TEST-TestSuite.xml"
for window in play flooded-strand bloodstained-mire daze; do
    for seat in One Two; do
        test -s "$out/projection/$window-$seat.json"
    done
done
