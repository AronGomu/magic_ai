#!/usr/bin/env bash
# Run the printed Thirst and the applicable original tests in a pinned engine archive.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
suite=MagicAiBloodchiefsThirstTest
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        selectors="$suite,AiReportScenarioTest#aiBehavesAsReported"
        options=(-Dforge.test.issue=4443)
        sources=(
            forge-gui/res/cardsfolder/b/bloodchiefs_thirst.txt
            forge-game/src/main/java/forge/game/GameActionUtil.java
            forge-game/src/main/java/forge/game/ability/effects/DestroyEffect.java
            forge-gui-desktop/src/test/java/forge/ai/AiReportScenarioTest.java
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        selectors="$suite,KickerTest#test_ZCC_CopiedSpellMustKeepKickerStatus+test_FreeCast_Normal"
        options=()
        sources=(
            Mage.Sets/src/mage/cards/b/BloodchiefsThirst.java
            Mage/src/main/java/mage/abilities/keyword/KickerAbility.java
            Mage/src/main/java/mage/abilities/effects/common/DestroyTargetEffect.java
            Mage/src/main/java/mage/target/targetadjustment/ConditionalTargetAdjuster.java
            Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/KickerTest.java
        )
        ;;
    *) printf 'Usage: %s forge|xmage FRESH_OUTPUT\n' "$0" >&2; exit 2 ;;
esac

common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${THIRST_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out" "$out/projection" "$out/reports"
cp fixtures/bloodchiefs-thirst/windows.json "$out/input.json"
cp "tools/bloodchiefs-thirst/$engine/$suite.java" "$out/adapter.java"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- crates data fixtures/bloodchiefs-thirst tools/bloodchiefs-thirst Cargo.toml Cargo.lock >"$out/project-source.status"
(cd "$out" && sha256sum input.json adapter.java) >"$out/inputs.sha256"
sha256sum "$0" >"$out/runner.sha256"
pin=$(jq -er --arg engine "$engine" '.[$engine].revision' data/reference-engines.json)
printf '%s\n' "$pin" >"$out/revision"
printf '%s\n' "$selectors" "${options[@]}" >"$out/test-selectors"
git -C "$reference" grep -inE 'Bloodchief.s Thirst|BloodchiefsThirst|bloodchiefs_thirst' "$pin" -- ':(glob)**/src/test/**' >"$out/originals.log" || test "$?" -eq 1

printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
scratch=$(mktemp -d "$(dirname "$out")/thirst-$engine.XXXXXX")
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
(cd "$scratch/source" && sha256sum "${sources[@]}") >"$out/sources.sha256"
adapter="$scratch/source/$module/src/test/java/${package//./\/}/$suite.java"
test ! -e "$adapter"
install -D -m 644 "$out/adapter.java" "$adapter"

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
status=0
(
    cd "$scratch/source"
    "$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am \
        "-Dtest=$selectors" -Dsurefire.failIfNoSpecifiedTests=false -Djava.awt.headless=true \
        "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.thirst.input=$out/input.json" "-Dmagicai.thirst.output=$out/projection" \
        "${options[@]}" test
) >"$out/adapter.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
if [[ -d "$reports" ]]; then
    find "$reports" -maxdepth 1 -name 'TEST-*.xml' -exec cp -t "$out/reports" {} +
fi
(cd "$scratch/source" && sha256sum -c "$out/sources.sha256") >"$out/sources-check.log"
if (( status != 0 )); then exit "$status"; fi
classes="$scratch/source/$module/target/test-classes/${package//./\/}"
(cd "$classes" && find . -name "$suite*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
test -s "$out/classes.sha256"

python3 - "$out" "$package.$suite" "$engine" <<'PY'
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
originals = [(case.get('classname'), case.get('name')) for case in cases
             if case.get('classname') != adapter]
if engine == 'forge':
    (owner, test), = originals
    assert owner == 'forge.ai.AiReportScenarioTest' and test.startswith('aiBehavesAsReported[#4443 ')
else:
    assert sorted(originals) == [
        ('org.mage.test.cards.abilities.keywords.KickerTest', 'test_FreeCast_Normal'),
        ('org.mage.test.cards.abilities.keywords.KickerTest', 'test_ZCC_CopiedSpellMustKeepKickerStatus'),
    ], originals
assert all(not (case.findall('failure') or case.findall('error') or case.findall('skipped')) for case in cases)
PY
