#!/usr/bin/env bash
# Execute the paired windows and pinned originals in disposable reference trees.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
class=MagicAiBloodMoonTest
mode=${3:-pristine}
case "$engine:$mode" in
    forge:pristine|xmage:pristine|xmage:corrected) ;;
    *) exit 2 ;;
esac
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        selectors="$class,PerfPatchRulesTest#bloodMoon_landTypeChangeRemovesIntrinsicAbilitiesAndRestores+urborg_addsSwampToAllLands_andBloodMoonTimestampInteraction"
        sources=(
            forge-gui/res/cardsfolder/{b/blood_moon,d/disenchant,m/mystic_sanctuary,s/sink_into_stupor_soporific_springs,s/steam_vents,t/tropical_island,w/wasteland}.txt
            forge-gui-desktop/src/test/java/forge/gamesimulationtests/util/PerfPatchRulesTest.java
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        selectors="$class,BloodMoonTest"
        sources=(
            Mage.Sets/src/mage/cards/{b/BloodMoon,d/Disenchant,m/MysticSanctuary,s/SinkIntoStupor,s/SteamVents,t/TropicalIsland,w/Wasteland}.java
            Mage/src/main/java/mage/abilities/effects/common/continuous/NonbasicLandsAreMountainsEffect.java
            Mage.Tests/src/test/java/org/mage/test/cards/abilities/enters/BloodMoonTest.java
        )
        ;;
    *) printf 'Usage: %s forge|xmage FRESH_OUTPUT\n' "$0" >&2; exit 2 ;;
esac

common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${MOON_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out" "$out/projection" "$out/reports"
cp fixtures/blood-moon/windows.json "$out/input.json"
cp "tools/blood-moon/$engine/$class.java" "$out/adapter.java"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- crates data fixtures/blood-moon tools/blood-moon Cargo.toml Cargo.lock >"$out/project-source.status"
(cd "$out" && sha256sum input.json adapter.java) >"$out/inputs.sha256"
sha256sum "$0" >"$out/runner.sha256"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
printf '%s\n' "$selectors" >"$out/test-selectors"
git -C "$reference" grep -inE 'Blood[ _-]?Moon' "$pin" -- ':(glob)**/src/test/**' >"$out/originals.log"

printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
scratch=$(mktemp -d "${MOON_NATIVE_SCRATCH:-/tmp}/moon-$engine.XXXXXX")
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
mkdir "$scratch/source" "$scratch/java-home" "$scratch/java-tmp" "$XDG_RUNTIME_DIR"
chmod 700 "$XDG_RUNTIME_DIR"
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
git -C "$reference" archive "$pin" >"$scratch/source.tar"
sha256sum <"$scratch/source.tar" >"$out/archive.sha256"
tar -xf "$scratch/source.tar" -C "$scratch/source"
(cd "$scratch/source" && sha256sum "${sources[@]}") >"$out/sources.sha256"
adapter="$scratch/source/$module/src/test/java/${package//./\/}/$class.java"
test ! -e "$adapter"
install -D -m 644 "$out/adapter.java" "$adapter"
source_manifest="$out/sources.sha256"
if [[ "$mode" == corrected ]]; then
    cp tools/blood-moon/xmage/{prospective-land-entry,current-land-entry-expectations}.patch "$out/"
    sha256sum "$out"/{prospective-land-entry,current-land-entry-expectations}.patch >"$out/patch.sha256"
    (cd "$scratch/source" && git apply "$out"/{prospective-land-entry,current-land-entry-expectations}.patch)
    sources+=(Mage/src/main/java/mage/{abilities/effects/EntersBattlefieldEffect,game/GameImpl}.java)
    source_manifest="$out/corrected-sources.sha256"
    (cd "$scratch/source" && sha256sum "${sources[@]}") >"$source_manifest"
fi

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
status=0
(
    cd "$scratch/source"
    "$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am \
        "-Dtest=$selectors" -Dsurefire.failIfNoSpecifiedTests=false -Djava.awt.headless=true \
        "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.blood-moon.input=$out/input.json" "-Dmagicai.blood-moon.output=$out/projection" test
) >"$out/adapter.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
if [[ -d "$reports" ]]; then
    find "$reports" -maxdepth 1 -name 'TEST-*.xml' -exec cp -t "$out/reports" {} +
fi
(cd "$scratch/source" && sha256sum -c "$source_manifest") >"$out/sources-check.log"
if (( status != 0 )); then exit "$status"; fi

python3 - "$out" "$package.$class" "$engine" <<'PY'
import json
from pathlib import Path
import sys
from xml.etree import ElementTree

out, adapter, engine = Path(sys.argv[1]), *sys.argv[2:]
names = {f"{row['name']}-{seat}" for row in json.loads((out / 'input.json').read_text())
         for seat in ('One', 'Two')}
assert {file.stem for file in (out / 'projection').glob('*.json')} == names
cases = [case for report in (out / 'reports').glob('TEST-*.xml')
         for case in ElementTree.parse(report).iter('testcase')]
assert sum(case.get('classname') == adapter for case in cases) == len(names)
originals = [case for case in cases if case.get('classname') != adapter]
assert len(originals) == {'forge': 2, 'xmage': 10}[engine]
assert all(not (case.findall('failure') or case.findall('error')) for case in cases)
skipped = [case.get('name') for case in cases if case.findall('skipped')]
assert skipped == ([] if engine == 'forge' else ['testBloodMoonMadblindMountain'])
PY
