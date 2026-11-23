#!/usr/bin/env bash
# Run headless tests of the unchanged cards in disposable pinned source trees.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
scope=tools/flare-of-malice
fixture=fixtures/flare-of-malice/windows.json
class=MagicAiFlareOfMaliceTest
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        originals=AiSacrificeDecisionTest
        sources=(
            forge-gui/res/cardsfolder/f/flare_of_malice.txt
            forge-game/src/main/java/forge/game/{ability/effects/ChooseCardEffect,cost/CostSacrifice}.java
            forge-gui-desktop/src/test/java/forge/ai/sacrifice/AiSacrificeDecisionTest.java
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        originals='SacrificeTargetCostTest,AbilityPickerTest#test_RealGame_ActivatedAbilities_All'
        sources=(
            Mage.Sets/src/mage/cards/f/FlareOfMalice.java
            Mage/src/main/java/mage/{abilities/costs/common/SacrificeTargetCost,abilities/effects/common/SacrificeAllEffect,filter/predicate/permanent/MaxManaValueControlledCreatureOrPlaneswalkerPredicate}.java
            Mage.Tests/src/test/java/org/mage/test/{cards/cost/sacrifice/SacrificeTargetCostTest,serverside/AbilityPickerTest}.java
        )
        ;;
    *) printf 'Usage: %s forge|xmage FRESH_OUTPUT\n' "$0" >&2; exit 2 ;;
esac

common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${FLARE_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out" "$out/projection" "$out/reports"
cp "$fixture" "$out/input.json"
cp "$scope/$engine/$class.java" "$out/adapter.java"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain -- crates data "$fixture" "$scope" >"$out/project-source.status"
(cd "$out" && sha256sum input.json adapter.java) >"$out/inputs.sha256"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
printf '%s\n' "$class,$originals" >"$out/selectors"
status=0
git -C "$reference" grep -inE 'Flare[ _-]*of[ _-]*Malice' "$pin" -- ':(glob)**/src/test/**' \
    >"$out/direct-originals.log" || status=$?
if (( status > 1 )); then exit "$status"; fi

printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
scratch=$(mktemp -d "/var/tmp/flare-$engine.XXXXXX")
cleanup() {
    local status=$?
    printf '%s\n' "$status" >"$out/exit"
    rm -rf -- "$scratch"
    flock -u 9
    date -u +Released:%FT%TZ >>"$out/build-lock.log"
}
trap cleanup EXIT

unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
unset DESKTOP_STARTUP_ID XDG_ACTIVATION_TOKEN
export XDG_RUNTIME_DIR="$scratch/rt" TMPDIR="$scratch/tmp"
export XDG_CACHE_HOME="$scratch/cache" XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data"
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
mkdir -m 700 "$XDG_RUNTIME_DIR" "$TMPDIR" "$scratch/source" "$scratch/java-home"
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
git -C "$reference" archive "$pin" >"$scratch/source.tar"
sha256sum <"$scratch/source.tar" >"$out/archive.sha256"
tar -xf "$scratch/source.tar" -C "$scratch/source"
(cd "$scratch/source" && sha256sum "${sources[@]}") >"$out/sources.sha256"
adapter="$scratch/source/$module/src/test/java/${package//./\/}/$class.java"
test ! -e "$adapter"
install -D -m 644 "$out/adapter.java" "$adapter"

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
status=0
(
    cd "$scratch/source"
    "$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am \
        "-Dtest=$class,$originals" -Dsurefire.failIfNoSpecifiedTests=false -Djava.awt.headless=true \
        "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$TMPDIR" \
        "-Dmagicai.flare.input=$out/input.json" "-Dmagicai.flare.output=$out/projection" test
) >"$out/adapter.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
if [[ -d "$reports" ]]; then
    find "$reports" -maxdepth 1 -name 'TEST-*.xml' -exec cp -t "$out/reports" {} +
fi
(cd "$scratch/source" && sha256sum -c "$out/sources.sha256") >"$out/sources-check.log"
if (( status != 0 )); then exit "$status"; fi
classes="$scratch/source/$module/target/test-classes/${package//./\/}"
(cd "$classes" && find . -name "$class*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
test -s "$out/classes.sha256"
