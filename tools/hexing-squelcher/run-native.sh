#!/usr/bin/env bash
# Run the paired windows against the pinned card definitions and native engines.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
class=MagicAiHexingSquelcherTest
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        tests=':(glob)**/src/test/**'
        original=StoriedCardsTest#thorinGrantsWardOnlyWithAnEnduringStory+wardIsLostIfTheStaticConditionWereUnmet
        sources=(
            forge-gui/res/cardsfolder/h/hexing_squelcher.txt
            forge-gui-desktop/src/test/java/forge/ai/ability/StoriedCardsTest.java
            forge-game/src/main/java/forge/game/{ability/effects/CounterEffect,card/CardFactoryUtil,keyword/Ward,trigger/TriggerBecomesTarget}.java
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        tests=Mage.Tests
        original=WardTest
        sources=(
            Mage.Sets/src/mage/cards/h/HexingSquelcher.java
            Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/WardTest.java
            Mage/src/main/java/mage/abilities/{keyword/WardAbility,common/CantBeCounteredSourceAbility,effects/common/CantBeCounteredControlledEffect,effects/common/CounterUnlessPaysEffect,effects/common/continuous/GainAbilityControlledEffect}.java
        )
        ;;
    *) exit 2 ;;
esac
common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${HEXING_SQUELCHER_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
cp fixtures/hexing-squelcher/windows.json "$out/input.json"
cp "tools/hexing-squelcher/$engine/$class.java" "$out/adapter.java"
sha256sum "$0" >"$out/runner.sha256"
(cd "$out" && sha256sum input.json adapter.java) >"$out/inputs.sha256"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
status=0
git -C "$reference" grep -inE 'Hexing[ _-]?Squelcher' "$pin" -- "$tests" >"$out/originals.log" || status=$?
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

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
status=0
(
    cd "$scratch/source"
    "$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am \
        "-Dtest=$class,$original" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.hexing-squelcher.input=$out/input.json" "-Dmagicai.hexing-squelcher.output=$out/projection" test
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
authored = [case for case in cases if case.get('classname') == sys.argv[2]]
assert len(authored) == len(names)
original = [case for case in cases if case not in authored]
if sys.argv[3] == 'forge':
    assert {case.get('name') for case in original} == {
        'thorinGrantsWardOnlyWithAnEnduringStory', 'wardIsLostIfTheStaticConditionWereUnmet'
    }
else:
    assert len(original) == 6 and all(case.get('classname').endswith('.WardTest') for case in original)
assert all(not (case.findall('failure') or case.findall('error') or case.findall('skipped')) for case in cases)
PY
