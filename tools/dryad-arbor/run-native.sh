#!/usr/bin/env bash
# Compile the adapter with unmodified pinned reference sources on a private headless JVM.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
suite=MagicAiDryadArborTest
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge/ai/simulation
        originals='GameSimulationTest#testManifest3+testBludgeonBrawlFortificationDryad+testTeysaKarlovGitrogMonster+testTeysaKarlovGitrogMonsterGitrogDies+testTeysaKarlovGitrogMonsterTeysaDies'
        cards=(forge-gui/res/cardsfolder/{d/dryad_arbor,m/misty_rainforest,d/dragons_rage_channeler,n/nethergoyf,b/blood_moon,h/harbinger_of_the_seas,l/lightning_bolt,d/disenchant}.txt)
        ;;
    xmage)
        module=Mage.Tests
        package=org/mage/test/magicai
        originals='CastFromLibraryTest#testVizierOfTheMenagerieWithDryadArbor,BecomesCreatureAttachedTest,BecomesCreatureEffectTest,MuldrothaTheGravetideTest#test_DryadArbor_PlayedAsLand+test_DryadArbor_CantBePlayedAsCreature,TheGitrogMonsterTest#controlChange'
        cards=(Mage.Sets/src/mage/cards/{d/DryadArbor,m/MistyRainforest,d/DragonsRageChanneler,n/Nethergoyf,b/BloodMoon,h/HarbingerOfTheSeas,l/LightningBolt,d/Disenchant}.java)
        ;;
    *) printf 'Usage: %s forge|xmage FRESH_OUTPUT\n' "$0" >&2; exit 2 ;;
esac

common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${DRYAD_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
scope=tools/dryad-arbor
fixture=fixtures/dryad-arbor/windows.json
pin=$(jq -er --arg engine "$engine" '.[$engine].revision' data/reference-engines.json)
mkdir "$out" "$out/projections" "$out/reports"
cp "$fixture" "$out/input.json"
cp "$scope/$engine/$suite.java" "$out/adapter.java"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- crates "$fixture" "$scope" data/reference-engines.json >"$out/project-source.status"
printf '%s\n' "$pin" >"$out/revision"
printf '%s\n' "$suite,$originals" >"$out/test-selectors"
sha256sum "$scope/run-native.sh" "$fixture" "$scope/$engine/$suite.java" >"$out/inputs.sha256"
git -C "$reference" grep -inE 'Dryad Arbor|DryadArbor|dryad_arbor' "$pin" -- ':(glob)**/src/test/**' >"$out/originals.log"

lock="$common/magic-ai-serial-build.lock"
printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
scratch=$(mktemp -d "$(dirname "$out")/arbor-$engine.XXXXXX")
cleanup() {
    local status=$?
    printf '%s\n' "$status" >"$out/exit"
    rm -rf -- "$scratch"
    flock -u 9
    date -u +Released:%FT%TZ >>"$out/build-lock.log"
}
trap cleanup EXIT

unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export XDG_CACHE_HOME="$scratch/cache" XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data"
export XDG_RUNTIME_DIR="$scratch/runtime"
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
mkdir "$scratch/source" "$scratch/java-home" "$scratch/java-tmp"
mkdir -m 700 "$XDG_RUNTIME_DIR"
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
git -C "$reference" archive "$pin" >"$scratch/source.tar"
sha256sum <"$scratch/source.tar" >"$out/archive.sha256"
tar -xf "$scratch/source.tar" -C "$scratch/source"
(cd "$scratch/source" && sha256sum "${cards[@]}") >"$out/sources.sha256"
adapter="$scratch/source/$module/src/test/java/$package/$suite.java"
test ! -e "$adapter"
install -D -m 644 "$out/adapter.java" "$adapter"

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
status=0
(
    cd "$scratch/source"
    "$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am \
        "-Dtest=$suite,$originals" -Dsurefire.failIfNoSpecifiedTests=false -Djava.awt.headless=true \
        "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.arbor.input=$out/input.json" "-Dmagicai.arbor.output=$out/projections" test
) >"$out/adapter.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
if [[ -d "$reports" ]]; then
    find "$reports" -maxdepth 1 -name 'TEST-*.xml' -exec cp -t "$out/reports" {} +
fi
(cd "$scratch/source" && sha256sum -c "$out/sources.sha256") >"$out/sources-check.log"
classes="$scratch/source/$module/target/test-classes/$package"
if [[ -d "$classes" ]]; then
    (cd "$classes" && find . -name "$suite*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
fi
exit "$status"
