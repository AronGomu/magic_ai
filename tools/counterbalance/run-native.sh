#!/usr/bin/env bash
# Run pinned native tests on the printed cards with no display or window input.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
class=MagicAiCounterbalanceTest
mode=${3:-pristine}
case "$mode" in
    pristine|corrected) ;;
    *) exit 2 ;;
esac
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        test_path=':(glob)**/src/test/**'
        selectors="$class,FlatMonteCarloComboCatalogTest#aLockInViewIsAThreatSmallerThanAWin,TutorPlanTest#theWinningComboIsFetchedBeforeTheLock"
        sources=(
            forge-gui/res/cardsfolder/{c/counterbalance,l/lightning_bolt,l/lotus_petal,m/meltdown,r/rough_tumble,v/veil_of_summer}.txt
            forge-game/src/main/java/forge/game/{trigger/WrappedAbility,ability/effects/DigEffect,ability/effects/CounterEffect}.java
            forge-gui-desktop/src/test/java/forge/ai/{FlatMonteCarloComboCatalogTest,simulation/TutorPlanTest}.java
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        test_path=Mage.Tests
        selectors="$class,CounterbalanceTest,SplitCardCmcTest"
        sources=(
            Mage.Sets/src/mage/cards/{c/Counterbalance,l/LightningBolt,l/LotusPetal,m/Meltdown,r/RoughTumble,v/VeilOfSummer}.java
            Mage/src/main/java/mage/{abilities/TriggeredAbilityImpl,abilities/common/SpellCastOpponentTriggeredAbility,game/stack/Spell,game/stack/SpellStack}.java
            Mage.Tests/src/test/java/org/mage/test/cards/{abilities/oneshot/counterspell/CounterbalanceTest,cost/splitcards/SplitCardCmcTest}.java
        )
        ;;
    *) exit 2 ;;
esac
common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${COUNTERBALANCE_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- Cargo.toml Cargo.lock crates data \
    fixtures/counterbalance tools/counterbalance >"$out/project-source.status"
cp fixtures/counterbalance/windows.json "$out/input.json"
cp "tools/counterbalance/$engine/$class.java" "$out/adapter.java"
sha256sum "$0" >"$out/runner.sha256"
(cd "$out" && sha256sum input.json adapter.java) >"$out/inputs.sha256"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
printf '%s\n' "$selectors" >"$out/test-selectors"
status=0
git -C "$reference" grep -inE 'Counterbalance' \
    "$pin" -- "$test_path" >"$out/originals.log" || status=$?
if (( status > 1 )); then exit "$status"; fi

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
mkdir "$out/projection" "$out/reports" "$scratch/source" "$scratch/java-home" "$scratch/java-tmp"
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
    patch="$out/reveal-resolution.patch"
    cp "tools/counterbalance/$engine/reveal-resolution.patch" "$patch"
    sha256sum "$patch" >"$out/patch.sha256"
    (cd "$scratch/source" && git apply "$patch")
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
        "-Dmagicai.counterbalance.input=$out/input.json" "-Dmagicai.counterbalance.output=$out/projection" test
) >"$out/adapter.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
if [[ -d "$reports" ]]; then
    find "$reports" -maxdepth 1 -name 'TEST-*.xml' -exec cp -t "$out/reports" {} +
fi
(cd "$scratch/source" && sha256sum -c "$source_manifest") >"$out/sources-check.log"
if (( status != 0 )); then exit "$status"; fi
python3 - "$out/reports" "$package.$class" <<'PY'
from pathlib import Path
import sys
from xml.etree import ElementTree

reports = Path(sys.argv[1]).glob('TEST-*.xml')
assert any(case.get('classname') == sys.argv[2]
           for report in reports for case in ElementTree.parse(report).iter('testcase'))
PY
classes="$scratch/source/$module/target/test-classes/${package//./\/}"
(cd "$classes" && find . -name "$class*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
test -s "$out/classes.sha256"
