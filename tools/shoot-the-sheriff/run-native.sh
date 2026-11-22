#!/usr/bin/env bash
# Run paired headless comparisons against the unmodified pinned reference engines.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
class=MagicAiShootTheSheriffTest
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        selectors=$class
        sources=(
            forge-gui/res/cardsfolder/{c/cateran_persuader,c/child_of_night,d/darksteel_gargoyle,d/dauthi_voidwalker,f/fathom_fleet_firebrand,g/grizzly_bears,m/mishras_bauble,n/nameless_inversion,n/novice_occultist,r/royal_assassin,s/shoot_the_sheriff,s/swords_to_plowshares,u/unable_to_scream,u/universal_automaton,w/wings_of_velis_vel,w/witch_of_the_moors}.txt
            forge-core/src/main/java/forge/card/CardType.java
            forge-game/src/main/java/forge/game/{Game,GameAction,ability/effects/DestroyEffect,spellability/SpellAbility,spellability/TargetRestrictions,zone/MagicStack}.java
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        selectors="$class,ShiftingWoodlandTest#test_Copy_StopOnLTB+test_Copy_StopOnLTB_DeathTrigger"
        sources=(
            Mage.Sets/src/mage/cards/{c/CateranPersuader,c/ChildOfNight,d/DarksteelGargoyle,d/DauthiVoidwalker,f/FathomFleetFirebrand,g/GrizzlyBears,m/MishrasBauble,n/NamelessInversion,n/NoviceOccultist,r/RoyalAssassin,s/ShootTheSheriff,s/ShiftingWoodland,s/SwordsToPlowshares,u/UnableToScream,u/UniversalAutomaton,w/WingsOfVelisVel,w/WitchOfTheMoors}.java
            Mage/src/main/java/mage/{MageObject,MageObjectImpl,abilities/effects/common/DestroyTargetEffect,filter/predicate/mageobject/OutlawPredicate}.java
            Mage.Tests/src/test/java/org/mage/test/cards/single/mh3/ShiftingWoodlandTest.java
        )
        ;;
    *) printf 'Usage: %s forge|xmage FRESH_OUTPUT\n' "$0" >&2; exit 2 ;;
esac

common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${SHERIFF_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out" "$out/projection" "$out/reports"
cp fixtures/shoot-the-sheriff/windows.json "$out/input.json"
cp "tools/shoot-the-sheriff/$engine/$class.java" "$out/adapter.java"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- crates data fixtures/shoot-the-sheriff tools/shoot-the-sheriff +    Cargo.toml Cargo.lock >"$out/project-source.status"
(cd "$out" && sha256sum input.json adapter.java) >"$out/inputs.sha256"
sha256sum "$0" >"$out/runner.sha256"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
printf '%s\n' "$selectors" >"$out/test-selectors"
pattern='Shoot the Sheriff|ShootTheSheriff|shoot_the_sheriff'
status=0
git -C "$reference" grep -inE "$pattern" "$pin" -- ':(glob)**/src/test/**' >"$out/originals.log" || status=$?
[[ "$status" = 0 || "$status" = 1 ]]
if [[ "$engine" = forge ]]; then
    git -C "$reference" grep -inE "$pattern" "$pin" -- ':(glob)**/*.dck' >"$out/original-decks.log"
fi

printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
scratch=$(mktemp -d "$(dirname "$out")/sheriff-$engine.XXXXXX")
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
export XDG_RUNTIME_DIR="$scratch/runtime" MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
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

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
status=0
(
    cd "$scratch/source"
    "$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am \
        "-Dtest=$selectors" -Dsurefire.failIfNoSpecifiedTests=false -Djava.awt.headless=true \
        "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.sheriff.input=$out/input.json" "-Dmagicai.sheriff.output=$out/projection" test
) >"$out/adapter.log" 2>&1 || status=$?
if [[ -d "$scratch/source/$module/target" ]]; then
    find "$scratch/source/$module/target" -type f -path '*/surefire-reports/TEST-*.xml' \
        -exec cp -t "$out/reports" {} +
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

out, adapter, engine = Path(sys.argv[1]), *sys.argv[2:]
names = {f"{row['name']}-{seat}" for row in json.loads((out / 'input.json').read_text())
         for seat in ('One', 'Two')}
assert {file.stem for file in (out / 'projection').glob('*.json')} == names
cases = [case for report in (out / 'reports').glob('TEST-*.xml')
         for case in ElementTree.parse(report).iter('testcase')]
assert sum(case.get('classname') == adapter for case in cases) == len(names)
originals = {case.get('name') for case in cases if case.get('classname') != adapter}
assert originals == (set() if engine == 'forge' else {
    'test_Copy_StopOnLTB', 'test_Copy_StopOnLTB_DeathTrigger',
}), originals
assert all(not (case.findall('failure') or case.findall('error') or case.findall('skipped')) for case in cases)
PY
