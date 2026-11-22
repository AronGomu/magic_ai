#!/usr/bin/env bash
# Run printed cards with unmodified pinned engines in private headless JVMs.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
suite=MagicAiDarkMatterManipulatorTest
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        selectors="$suite,PerfPatchRulesTest#restInPeace_exilesInsteadOfGraveyard_andStopsWhenGone"
        originals=1
        sources=(
            forge-gui/res/cardsfolder/{d/dark_matter_manipulator,d/dauthi_voidwalker,t/tormods_crypt,i/invoke_the_winds}.txt
            forge-game/src/main/java/forge/game/{ability/effects/MillEffect,staticability/StaticAbilityContinuous}.java
            forge-gui-desktop/src/test/java/forge/gamesimulationtests/util/PerfPatchRulesTest.java
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        selectors="$suite,DauthiVoidwalkerTest"
        originals=3
        sources=(
            Mage.Sets/src/mage/cards/{d/DarkMatterManipulator,d/DauthiVoidwalker,t/TormodsCrypt,i/InvokeTheWinds}.java
            Mage/src/main/java/mage/abilities/effects/common/{MillCardsControllerEffect,continuous/BoostSourceEffect}.java
            Mage.Tests/src/test/java/org/mage/test/cards/single/mh2/DauthiVoidwalkerTest.java
        )
        ;;
    *) printf 'Usage: %s forge|xmage FRESH_OUTPUT\n' "$0" >&2; exit 2 ;;
esac

scope=tools/dark-matter-manipulator
fixture=fixtures/dark-matter-manipulator/windows.json
common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${MANIPULATOR_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out" "$out/projection" "$out/reports"
cp "$fixture" "$out/input.json"
cp "$scope/$engine/$suite.java" "$out/adapter.java"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- crates data "$fixture" "$scope/run-native.sh" \
    "$scope/$engine" Cargo.toml Cargo.lock >"$out/project-source.status"
(cd "$out" && sha256sum input.json adapter.java) >"$out/inputs.sha256"
sha256sum "$scope/run-native.sh" >"$out/runner.sha256"
pin=$(jq -er --arg engine "$engine" '.[$engine].revision' data/reference-engines.json)
printf '%s\n' "$pin" >"$out/revision"
printf '%s\n' "$selectors" >"$out/test-selectors"
git -C "$reference" grep -inE 'Dark Matter Manipulator|DarkMatterManipulator|dark_matter_manipulator' "$pin" \
    -- ':(glob)**/src/test/**' >"$out/originals.log" || test "$?" -eq 1

printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
scratch=$(mktemp -d "$(dirname "$out")/manipulator-$engine.XXXXXX")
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
export XDG_RUNTIME_DIR="$scratch/runtime" TMPDIR="$scratch/tmp"
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
mkdir "$scratch/source" "$scratch/java-home" "$TMPDIR"
mkdir -m 700 "$XDG_RUNTIME_DIR"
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
test_args=(
    -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am
    "-Dtest=$selectors" -Dsurefire.failIfNoSpecifiedTests=false -Djava.awt.headless=true
    "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$TMPDIR"
    "-Dmagicai.manipulator.input=$out/input.json" "-Dmagicai.manipulator.output=$out/projection" test
)
printf '%q ' "$maven" "${test_args[@]}" >"$out/build.command"
printf '\n' >>"$out/build.command"
status=0
(cd "$scratch/source" && "$maven" "${test_args[@]}") >"$out/adapter.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
if [[ -d "$reports" ]]; then
    find "$reports" -maxdepth 1 -name 'TEST-*.xml' -exec cp -t "$out/reports" {} +
fi
(cd "$scratch/source" && sha256sum -c "$out/sources.sha256") >"$out/sources-check.log"
if (( status != 0 )); then exit "$status"; fi
classes="$scratch/source/$module/target/test-classes/${package//./\/}"
(cd "$classes" && find . -name "$suite*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
test -s "$out/classes.sha256"

python3 - "$out" "$package.$suite" "$originals" <<'PY'
import json
from pathlib import Path
import sys
from xml.etree import ElementTree

out, adapter, expected_originals = Path(sys.argv[1]), sys.argv[2], int(sys.argv[3])
names = {f"{row['name']}-{seat}" for row in json.loads((out / 'input.json').read_text())
         for seat in ('One', 'Two')}
assert {file.stem for file in (out / 'projection').glob('*.json')} == names
cases = [case for report in (out / 'reports').glob('TEST-*.xml')
         for case in ElementTree.parse(report).iter('testcase')]
assert sum(case.get('classname') == adapter for case in cases) == len(names)
assert sum(case.get('classname') != adapter for case in cases) == expected_originals
assert all(not (case.findall('failure') or case.findall('error') or case.findall('skipped')) for case in cases)
PY
