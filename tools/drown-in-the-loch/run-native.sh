#!/usr/bin/env bash
# Compare unchanged printed cards in isolated archives of the pinned engines.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
scope=tools/drown-in-the-loch
fixture=fixtures/drown-in-the-loch/windows.json
class=MagicAiDrownInTheLochTest
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        original='SpellAbilityPickerSimulationTest#testModalSpellNoTargetsForAnyModes'
        inputs=(
            forge-gui/res/cardsfolder/{d/drown_in_the_loch,d/delver_of_secrets_insectile_aberration,e/engineered_explosives,h/hexing_squelcher,t/tormods_crypt}.txt
            forge-game/src/main/java/forge/game/spellability/SpellAbility.java
            forge-gui-desktop/src/test/java/forge/ai/simulation/SpellAbilityPickerSimulationTest.java
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        original='NightSideCMCTest#insectileAbberationEngeeredExplosivesSunburstIs1Test'
        inputs=(
            Mage.Sets/src/mage/cards/{d/DrownInTheLoch,d/DelverOfSecrets,e/EngineeredExplosives,h/HexingSquelcher,t/TormodsCrypt}.java
            Mage.Tests/src/test/java/org/mage/test/cards/single/soi/NightSideCMCTest.java
        )
        ;;
    *) printf 'Usage: %s forge|xmage FRESH_OUTPUT\n' "$0" >&2; exit 2 ;;
esac

common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${DROWN_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out" "$out/projection" "$out/reports"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- crates data "$fixture" "$scope/$engine" "$scope/run-native.sh" >"$out/project-source.status"
cp "$fixture" "$out/input.json"
cp "$scope/$engine/$class.java" "$out/adapter.java"
(cd "$out" && sha256sum input.json adapter.java) >"$out/inputs.sha256"
sha256sum "$scope/run-native.sh" >"$out/runner.sha256"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
printf '%s\n' "$class,$original" >"$out/test-selectors"
status=0
git -C "$reference" grep -inE 'Drown[ _-]*in[ _-]*the[ _-]*Loch' "$pin" -- ':(glob)**/src/test/**'     >"$out/originals.log" || status=$?
if (( status > 1 )); then exit "$status"; fi

printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
scratch=$(mktemp -d "/var/tmp/drown-$engine.XXXXXX")
cleanup() {
    local status=$?
    printf '%s\n' "$status" >"$out/exit"
    rm -rf -- "$scratch"
    flock -u 9
    date -u +Released:%FT%TZ >>"$out/build-lock.log"
}
trap cleanup EXIT

unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export XDG_RUNTIME_DIR="$scratch/rt" TMPDIR="$scratch/tmp"
export XDG_CACHE_HOME="$scratch/cache" XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data"
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
mkdir -m 700 "$XDG_RUNTIME_DIR" "$TMPDIR" "$scratch/source" "$scratch/java-home"
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
git -C "$reference" archive "$pin" >"$scratch/source.tar"
sha256sum <"$scratch/source.tar" >"$out/archive.sha256"
tar -xf "$scratch/source.tar" -C "$scratch/source"
(cd "$scratch/source" && sha256sum "${inputs[@]}") >"$out/sources.sha256"
adapter="$scratch/source/$module/src/test/java/${package//./\/}/$class.java"
test ! -e "$adapter"
install -D -m 644 "$out/adapter.java" "$adapter"

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
status=0
(
    cd "$scratch/source"
    "$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am         "-Dtest=$class,$original" -Dsurefire.failIfNoSpecifiedTests=false -Djava.awt.headless=true         "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$TMPDIR"         "-Dmagicai.drown.input=$out/input.json" "-Dmagicai.drown.output=$out/projection" test
) >"$out/adapter.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
find "$reports" -maxdepth 1 -name 'TEST-*.xml' -exec cp -t "$out/reports" {} + 2>/dev/null || true
(cd "$scratch/source" && sha256sum -c "$out/sources.sha256") >"$out/sources-check.log"
if (( status != 0 )); then exit "$status"; fi
classes="$scratch/source/$module/target/test-classes/${package//./\/}"
(cd "$classes" && find . -name "$class*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
test -s "$out/classes.sha256"
