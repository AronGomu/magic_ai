#!/usr/bin/env bash
# Run the paired Swamp windows against disposable copies of the pinned engines.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
tool=tools/snow-covered-swamp
fixture=fixtures/snow-covered-swamp/windows.json
classes=(MagicAiSnowCoveredSwampTest MagicAiSnuffOutTest MagicAiMassacreTest)
selectors=$(IFS=,; printf '%s' "${classes[*]}")
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        selectors+=,FlatMonteCarloGraveyardLandsTest#printWhatEachDeckIsRead
        sources=(
            forge-gui/res/cardsfolder/{s/snow_covered_swamp,s/snow_covered_island,b/bloodstained_mire,p/polluted_delta,m/marsh_flats,v/verdant_catacombs,s/scalding_tarn,s/snuff_out,m/massacre}.txt
            forge-gui-desktop/src/test/java/forge/ai/{FlatMonteCarloGraveyardLandsTest,FlatMonteCarloVintageMetaTest}.java
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        selectors+=,SerraParagonTest#testLandGainsAbility,BoosterGenerationTest#testMastersEditionII
        selectors+=,DraugrNecromancerTest#testCastFromExileWithSnow+testCastAdventureCreatureFromExileWithSnow+testCastAdventureSpellFromExileWithSnow+testCastMDFCFrontFromExileWithSnow+testCastMDFCBackFromExileWithSnow
        sources=(
            Mage.Sets/src/mage/cards/{s/SnowCoveredSwamp,s/SnowCoveredIsland,b/BloodstainedMire,p/PollutedDelta,m/MarshFlats,v/VerdantCatacombs,s/ScaldingTarn,s/SnuffOut,m/Massacre}.java
            Mage.Tests/src/test/java/org/mage/test/cards/single/{dmu/SerraParagonTest,khm/DraugrNecromancerTest}.java
            Mage.Tests/src/test/java/org/mage/test/sets/BoosterGenerationTest.java
        )
        ;;
    *) printf 'Usage: %s forge|xmage FRESH_OUTPUT\n' "$0" >&2; exit 2 ;;
esac

common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${SNOW_SWAMP_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
adapters=("$tool/$engine/${classes[0]}.java" "tools/snuff-out/$engine/${classes[1]}.java"
    "tools/massacre/$engine/${classes[2]}.java")
mkdir "$out" "$out/projection" "$out/reports"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- crates data "$tool" "$fixture" "${adapters[@]}" Cargo.toml Cargo.lock \
    >"$out/project-source.status"
test ! -s "$out/project-source.status"
sha256sum "$tool/run-native.sh" "$fixture" "${adapters[@]}" >"$out/inputs.sha256"
jq '.snuff_out' "$fixture" >"$out/snuff-out.json"
jq '.massacre' "$fixture" >"$out/massacre.json"
pin=$(jq -er --arg engine "$engine" '.[$engine].revision' data/reference-engines.json)
printf '%s\n' "$pin" >"$out/revision"
printf '%s\n' "$selectors" >"$out/test-selectors"
git -C "$reference" grep -inE 'snow[ _-]?covered[ _-]?swamp' "$pin" -- ':(glob)**/src/test/**' \
    >"$out/originals.log" || test "$?" -eq 1

printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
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
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export XDG_RUNTIME_DIR="$scratch/runtime" XDG_CACHE_HOME="$scratch/cache"
export XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data"
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
mkdir "$scratch/source" "$scratch/java-home" "$scratch/java-tmp"
mkdir -m 700 "$XDG_RUNTIME_DIR"
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
git -C "$reference" archive "$pin" >"$scratch/source.tar"
sha256sum <"$scratch/source.tar" >"$out/archive.sha256"
tar -xf "$scratch/source.tar" -C "$scratch/source"
(cd "$scratch/source" && sha256sum "${sources[@]}") >"$out/sources.sha256"
testpath="$scratch/source/$module/src/test/java/${package//./\/}"
for adapter in "${adapters[@]}"; do
    test ! -e "$testpath/${adapter##*/}"
    install -D -m 644 "$adapter" "$testpath/${adapter##*/}"
done

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
status=0
(
    cd "$scratch/source"
    "$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am \
        "-Dtest=$selectors" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.output=$out/projection" \
        "-Dmagicai.snuffout.input=$out/snuff-out.json" "-Dmagicai.snuffout.output=$out/projection" \
        "-Dmagicai.massacre.input=$out/massacre.json" "-Dmagicai.massacre.output=$out/projection" test
) >"$out/maven.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
if [[ -d "$reports" ]]; then
    find "$reports" -maxdepth 1 -name 'TEST-*.xml' -exec cp -t "$out/reports" {} +
fi
(cd "$scratch/source" && sha256sum -c "$out/sources.sha256") >"$out/sources-check.log"
if (( status != 0 )); then exit "$status"; fi
compiled="$scratch/source/$module/target/test-classes/${package//./\/}"
(cd "$compiled" && find . -name 'MagicAi*.class' -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
test -s "$out/classes.sha256"
