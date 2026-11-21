#!/usr/bin/env bash
# Run authored windows and named upstream originals from the pinned archives.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
class=MagicAiPithingNeedleTest
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        test_path=':(glob)**/src/test/**'
        original='SpellAbilityPickerSimulationTest#testPithingNeedlePreventsAbilitiesFromBeingChosen'
        sources=(
            forge-gui/res/cardsfolder/{p/pithing_needle,k/karakas,t/torpor_orb,b/boseiju_who_endures,l/lotus_petal,b/blood_moon,w/wasteland,d/disenchant,m/meditate,t/tamiyo_inquisitive_student_tamiyo_seasoned_scholar}.txt
            forge-game/src/main/java/forge/game/staticability/StaticAbilityCantBeCast.java
            forge-gui-desktop/src/test/java/forge/ai/{AiReportScenarioTest,simulation/SpellAbilityPickerSimulationTest}.java
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        test_path=Mage.Tests
        original='BloodMoonTest#testBloodMoonBeforePithingNeedle+testBloodMoonAfterPithingNeedle,RoomCardTest#testPithingNeedleActivatedAbility,PithingNeedleTest,PlayerLeftGameRange1Test#TestPithingNeedle'
        sources=(
            Mage.Sets/src/mage/cards/{p/PithingNeedle,k/Karakas,t/TorporOrb,b/BoseijuWhoEndures,l/LotusPetal,b/BloodMoon,w/Wasteland,d/Disenchant,m/Meditate,t/TamiyoInquisitiveStudent}.java
            Mage/src/main/java/mage/abilities/effects/common/ChooseACardNameEffect.java
            Mage.Tests/src/test/java/org/mage/test/{cards/abilities/enters/BloodMoonTest,cards/cost/splitcards/RoomCardTest,cards/single/e10/PithingNeedleTest,multiplayer/PlayerLeftGameRange1Test}.java
        )
        ;;
    *) exit 2 ;;
esac
common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${PITHING_NEEDLE_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- Cargo.toml Cargo.lock crates data     fixtures/pithing-needle tools/pithing-needle >"$out/project-source.status"
cp fixtures/pithing-needle/windows.json "$out/input.json"
cp "tools/pithing-needle/$engine/$class.java" "$out/adapter.java"
(cd "$out" && sha256sum input.json adapter.java) >"$out/inputs.sha256"
sha256sum "$0" >"$out/runner.sha256"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
git -C "$reference" grep -inE 'Pithing Needle|PithingNeedle' "$pin" -- "$test_path" >"$out/originals.log"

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

unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export XDG_CACHE_HOME="$scratch/cache" XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data"
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
mkdir "$out/projection" "$scratch/source" "$scratch/java-home" "$scratch/java-tmp"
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
reports="$scratch/source/$module/target/surefire-reports"
run_tests() {
    local label=$1 tests=$2 status=0
    shift 2
    rm -rf -- "$reports"
    (
        cd "$scratch/source"
        "$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am             "-Dtest=$tests" -Dsurefire.failIfNoSpecifiedTests=false             -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp"             "-Dmagicai.needle.input=$out/input.json" "-Dmagicai.needle.output=$out/projection" "$@" test
    ) >"$out/$label.log" 2>&1 || status=$?
    printf '%s\n' "$status" >"$out/$label.exit"
    if [[ -d "$reports" ]]; then
        mkdir "$out/$label-reports"
        find "$reports" -maxdepth 1 -name 'TEST-*.xml' -exec cp -t "$out/$label-reports" {} +
    fi
    return "$status"
}
result=0
run_tests adapter "$class" || result=$?
(cd "$scratch/source" && sha256sum -c "$out/sources.sha256") >"$out/sources-check.log"
if (( result != 0 )); then exit "$result"; fi

test -s "$(find "$out/adapter-reports" -name "TEST-*.$class.xml" -print -quit)"
classes="$scratch/source/$module/target/test-classes/${package//./\/}"
(cd "$classes" && find . -name "$class*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
test -s "$out/classes.sha256"
run_tests originals "$original" || result=$?
if [[ "$engine" == forge ]]; then
    for issue in 4261 5896 4300; do
        run_tests "original-$issue" AiReportScenarioTest "-Dforge.test.issue=$issue" || result=$?
    done
fi
exit "$result"
