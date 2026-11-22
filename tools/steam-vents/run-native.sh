#!/usr/bin/env bash
# Run shock land windows against pinned native engines using a headless test adapter.
set -euo pipefail
if (( $# < 2 || $# > 3 )); then
    printf 'Usage: %s forge|xmage FRESH_OUTPUT [steam-vents|watery-grave]\n' "$0" >&2
    exit 2
fi
cd "$(git rev-parse --show-toplevel)"
engine=$1
out=$(realpath -m "$2")
suite=${3:-steam-vents}
class=MagicAiSteamVentsTest
extra=()
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai
        selectors="$class,UntapStepCastTest,PerfPatchRulesTest#bloodMoon_landTypeChangeRemovesIntrinsicAbilitiesAndRestores,AiReportScenarioTest#aiBehavesAsReported"
        extra=(-Dforge.test.issue=4087)
        sources=(
            forge-gui/res/cardsfolder/{s/steam_vents,b/blood_moon,f/flooded_strand,b/bloodstained_mire,s/scalding_tarn}.txt
            forge-game/src/main/java/forge/game/{spellability/LandAbility,ability/effects/ChangeZoneEffect,cost/CostPayLife}.java
            forge-gui-desktop/src/test/java/forge/{ai/AiReportScenarioTest,gamesimulationtests/{priority/UntapStepCastTest,util/PerfPatchRulesTest}}.java
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        selectors="$class,BloodMoonTest#testBloodMoonDoesNotPreventETBReplacementEffects+testBloodMoonAfterSpreadingSea+testBloodMoonBeforeSpreadingSea,ManaUtilTest#testAutoPay,ValakutTheMoltenPinnacleTest#sixWithShocklandsAndValakutEnterWithScapeshiftDamageToPlayerB"
        sources=(
            Mage.Sets/src/mage/cards/{s/SteamVents,b/BloodMoon,f/FloodedStrand,b/BloodstainedMire,s/ScaldingTarn}.java
            Mage/src/main/java/mage/{abilities/effects/common/TapSourceUnlessPaysEffect,target/common/TargetCardInLibrary}.java
            Mage.Tests/src/test/java/org/mage/test/{cards/abilities/enters/{BloodMoonTest,ValakutTheMoltenPinnacleTest},utils/ManaUtilTest}.java
        )
        ;;
    *) printf 'Usage: %s forge|xmage FRESH_OUTPUT [steam-vents|watery-grave]\n' "$0" >&2; exit 2 ;;
esac
case "$suite" in
    steam-vents) original_pattern='Steam Vents|SteamVents|shock.?lands?' ;;
    watery-grave)
        original_pattern='Watery Grave|WateryGrave|shock.?lands?'
        case "$engine" in
            forge)
                selectors+=',FlatMonteCarloStandardScenarioTest#spiderManCopiesTheExcruciatorWhenARestlessReefIsThereToFinish+theAiDoesNotHardCastTheExcruciatorWithoutAFinisher'
                sources+=(
                    forge-gui/res/cardsfolder/{w/watery_grave,p/polluted_delta}.txt
                    forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloStandardScenarioTest.java
                )
                ;;
            xmage)
                selectors+=',ManaFlareTest#testWateryGrave'
                sources+=(
                    Mage.Sets/src/mage/cards/{w/WateryGrave,p/PollutedDelta}.java
                    Mage.Tests/src/test/java/org/mage/test/cards/mana/ManaFlareTest.java
                )
                ;;
        esac
        ;;
    *) printf 'Unknown shock land fixture: %s\n' "$suite" >&2; exit 2 ;;
esac
common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${VENTS_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out"
cp "fixtures/$suite/windows.json" "$out/input.json"
cp "tools/steam-vents/$engine/$class.java" "$out/adapter.java"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
(cd "$out" && sha256sum input.json adapter.java) >"$out/inputs.sha256"
sha256sum "$0" >"$out/runner.sha256"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
printf '%s\n' "$selectors" >"$out/test-selectors"
status=0
git -C "$reference" grep -inE "$original_pattern" "$pin" \
    -- ':(glob)**/src/test/**' >"$out/originals.log" || status=$?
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
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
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
        "-Dtest=$selectors" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "${extra[@]}" "-Dmagicai.vents.input=$out/input.json" "-Dmagicai.vents.output=$out/projection" test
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

python3 - "$out" "$package.$class" <<'PY'
import json
from pathlib import Path
import sys
from xml.etree import ElementTree

out = Path(sys.argv[1])
rows = json.loads((out / 'input.json').read_text())['windows']
names = {f"{row['name']}-{seat}" for row in rows for seat in ('One', 'Two')}
assert {file.stem for file in (out / 'projection').glob('*.json')} == names
cases = [case for report in (out / 'reports').glob('TEST-*.xml')
         for case in ElementTree.parse(report).iter('testcase')]
assert sum(case.get('classname') == sys.argv[2] for case in cases) == len(names)
assert all(not (case.findall('failure') or case.findall('error') or case.findall('skipped')) for case in cases)
PY
