#!/usr/bin/env bash
# Run the unchanged pinned rules engines with private, headless test adapters.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
scope=tools/snapcaster-mage
fixture=fixtures/snapcaster-mage/windows.json
suite=MagicAiSnapcasterMageTest
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        selectors="$suite,MagicStackIllegalTargetTest#cabalTherapyFlashbackGoesBackToTheGraveyard"
        sources=(
            forge-gui/res/cardsfolder/s/snapcaster_mage.txt
            forge-game/src/main/java/forge/game/{GameActionUtil,zone/MagicStack,spellability/SpellAbilityRestriction,ability/effects/PumpEffect}.java
            forge-gui-desktop/src/test/java/forge/ai/MagicStackIllegalTargetTest.java
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        selectors="$suite,FlashbackTest,KickerWithFlashbackTest,CastSplitCardsWithFlashbackTest,SpectacleTest,TragicSlipTest,ModalDoubleFacedCardsTest,SeeTheTruthTest"
        sources=(
            Mage.Sets/src/mage/cards/s/SnapcasterMage.java
            Mage/src/main/java/mage/abilities/{keyword/FlashbackAbility,effects/common/continuous/GainFlashbackTargetEffect}.java
            Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/{FlashbackTest,KickerWithFlashbackTest,SpectacleTest,SpliceOnArcaneTest}.java
            Mage.Tests/src/test/java/org/mage/test/cards/{conditional/TragicSlipTest,cost/modaldoublefaced/ModalDoubleFacedCardsTest,single/m21/SeeTheTruthTest,split/CastSplitCardsWithFlashbackTest}.java
        )
        ;;
    *) printf 'Usage: %s forge|xmage FRESH_OUTPUT\n' "$0" >&2; exit 2 ;;
esac

common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${SNAPCASTER_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out" "$out/projection" "$out/reports" "$out/candidate-probes"
cp "$fixture" "$out/input.json"
cp "$scope/$engine/$suite.java" "$out/adapter.java"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- Cargo.toml Cargo.lock crates data "$fixture" "$scope/run-native.sh" "$scope/$engine" \
    >"$out/project-source.status"
(cd "$out" && sha256sum input.json adapter.java) >"$out/inputs.sha256"
sha256sum "$scope/run-native.sh" >"$out/runner.sha256"
pin=$(jq -er --arg engine "$engine" '.[$engine].revision' data/reference-engines.json)
printf '%s\n' "$pin" >"$out/revision"
printf '%s\n' "$selectors" >"$out/test-selectors"
git -C "$reference" grep -inE "Snapcaster Mage|SnapcasterMage|snapcaster_mage|class (KickerWith|CastSplitCardsWith)?FlashbackTest" "$pin" \
    -- ':(glob)**/src/test/**' >"$out/originals.log" || test "$?" -eq 1

printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
scratch=$(mktemp -d "/var/tmp/snapcaster-$engine.XXXXXX")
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
export XDG_RUNTIME_DIR="$scratch/runtime" TMPDIR="$scratch/tmp"
export XDG_CACHE_HOME="$scratch/cache" XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data"
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
mkdir -m 700 "$XDG_RUNTIME_DIR" "$TMPDIR" "$scratch/source" "$scratch/java-home"
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
git -C "$reference" archive "$pin" >"$scratch/source.tar"
sha256sum <"$scratch/source.tar" >"$out/archive.sha256"
tar -xf "$scratch/source.tar" -C "$scratch/source"
(cd "$scratch/source" && sha256sum "${sources[@]}") >"$out/sources.sha256"
adapter="$scratch/source/$module/src/test/java/${package//./\/}/$suite.java"
test ! -e "$adapter"
install -D -m 644 "$out/adapter.java" "$adapter"

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
args=(
    -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am
    "-Dtest=$selectors" -Dsurefire.failIfNoSpecifiedTests=false -Djava.awt.headless=true
    "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$TMPDIR"
    "-Dmagicai.snapcaster.input=$out/input.json" "-Dmagicai.snapcaster.output=$out/projection" test
)
printf '%q ' "$maven" "${args[@]}" >"$out/build.command"
printf '\n' >>"$out/build.command"
status=0
(cd "$scratch/source" && "$maven" "${args[@]}") >"$out/adapter.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
if [[ -d "$reports" ]]; then
    find "$reports" -maxdepth 1 -name 'TEST-*.xml' -exec cp -t "$out/reports" {} +
fi
(cd "$scratch/source" && sha256sum -c "$out/sources.sha256") >"$out/sources-check.log"
if (( status != 0 )); then exit "$status"; fi
classes="$scratch/source/$module/target/test-classes/${package//./\/}"
(cd "$classes" && find . -name "$suite*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
test -s "$out/classes.sha256"
