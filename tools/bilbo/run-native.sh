#!/usr/bin/env bash
# Run Bilbo's decision windows against isolated pinned native engines.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
class=MagicAiBilboTest
mode=${3:-pristine}
case "$engine:$mode" in
    forge:pristine|xmage:pristine|xmage:corrected) ;;
    *) exit 2 ;;
esac
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        selectors="$class"
        sources=(
            forge-gui/res/cardsfolder/b/bilbo_thief_in_the_night.txt
            forge-game/src/main/java/forge/game/{ability/effects/PlayEffect,card/CardFactoryUtil,cost/CostAdjustment}.java
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        selectors="$class,AdventureCardsTest,CostReduceTest"
        sources=(
            Mage.Sets/src/mage/cards/b/BilboThiefInTheNight.java
            Mage/src/main/java/mage/abilities/effects/common/{replacement/ThatSpellGraveyardExileReplacementEffect,ExileAdventureSpellEffect}.java
            Mage.Tests/src/test/java/org/mage/test/cards/cost/{adventure/AdventureCardsTest,modification/CostReduceTest}.java
        )
        ;;
    *) exit 2 ;;
esac
common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${BILBO_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out"
cp fixtures/bilbo/windows.json "$out/input.json"
cp "tools/bilbo/$engine/$class.java" "$out/adapter.java"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
(cd "$out" && sha256sum input.json adapter.java) >"$out/inputs.sha256"
sha256sum "$0" >"$out/runner.sha256"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
printf '%s\n' "$selectors" >"$out/test-selectors"
status=0
git -C "$reference" grep -inE 'Bilbo.{0,2}Thief.{0,2}in.{0,2}the.{0,2}Night' "$pin" \
    -- ':(glob)**/src/test/**' >"$out/card-specific-originals.log" || status=$?
if (( status > 1 )); then exit "$status"; fi

printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
scratch=$(mktemp -d "${BILBO_NATIVE_SCRATCH:-/dev/shm}/bilbo-$engine.XXXXXX")
cleanup() {
    local status=$?
    printf '%s\n' "$status" >"$out/exit"
    rm -rf -- "$scratch"
    flock -u 9
    date -u +Released:%FT%TZ >>"$out/build-lock.log"
}
trap cleanup EXIT
df -h "$scratch" "$out" >"$out/disk-before.log"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export XDG_CACHE_HOME="$scratch/cache" XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data"
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
mkdir "$out/projection" "$out/reports" "$scratch/source" "$scratch/java-home" "$scratch/java-tmp"
cp -a "$deps/m2" "$scratch/m2"
git -C "$reference" archive "$pin" | tee >(sha256sum >"$out/archive.sha256") | tar -xf - -C "$scratch/source"
(cd "$scratch/source" && sha256sum "${sources[@]}") >"$out/sources.sha256"
adapter="$scratch/source/$module/src/test/java/${package//./\/}/$class.java"
test ! -e "$adapter"
install -D -m 644 "$out/adapter.java" "$adapter"
source_manifest="$out/sources.sha256"
if [[ "$mode" == corrected ]]; then
    cp tools/bilbo/xmage/adventure-eligibility*.patch "$out/"
    sha256sum "$out"/adventure-eligibility*.patch >"$out/patches.sha256"
    (cd "$scratch/source" && git apply "$out"/adventure-eligibility*.patch)
    cp "$adapter" "$out/corrected-adapter.java"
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
        "-Dtest=$selectors" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.bilbo.input=$out/input.json" "-Dmagicai.bilbo.output=$out/projection" test
) >"$out/adapter.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
if [[ -d "$reports" ]]; then
    find "$reports" -maxdepth 1 -name 'TEST-*.xml' -exec cp -t "$out/reports" {} +
fi
(cd "$scratch/source" && sha256sum -c "$source_manifest") >"$out/sources-check.log"
if (( status != 0 )); then exit "$status"; fi
classes="$scratch/source/$module/target/test-classes/${package//./\/}"
(cd "$classes" && find . -name "$class*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
test -s "$out/classes.sha256"

python3 - "$out" "$package.$class" "$engine" <<'PY'
import json
from pathlib import Path
import sys
from xml.etree import ElementTree

out = Path(sys.argv[1])
names = {f"{row['name']}-{seat}" for row in json.loads((out / 'input.json').read_text())
         for seat in ('One', 'Two')}
assert {file.stem for file in (out / 'projection').glob('*.json')} == names
cases = [case for report in (out / 'reports').glob('TEST-*.xml')
         for case in ElementTree.parse(report).iter('testcase')]
assert sum(case.get('classname') == sys.argv[2] for case in cases) == len(names)
originals = {case.get('classname').split('.')[-1] for case in cases if case.get('classname') != sys.argv[2]}
assert originals == ({'AdventureCardsTest', 'CostReduceTest'} if sys.argv[3] == 'xmage' else set())
assert all(not (case.findall('failure') or case.findall('error') or case.findall('skipped')) for case in cases)
PY
