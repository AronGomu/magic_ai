#!/usr/bin/env bash
# Run paired headless comparisons with pinned reference engines.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
class=MagicAiBarrowgoyfTest
mode=${3:-pristine}
case "$mode" in
    pristine|corrected|combined) ;;
    *) printf 'Expected pristine, corrected, or combined mode\n' >&2; exit 2 ;;
esac
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        selectors="$class,GameCopierOrphanEffectTest"
        sources=(
            forge-gui/res/cardsfolder/{b/barrowgoyf,b/brainstorm,d/dauthi_voidwalker,d/delver_of_secrets_insectile_aberration,g/grizzly_bears,l/lotus_petal,p/ponder,s/swords_to_plowshares}.txt
            forge-game/src/main/java/forge/game/{ability/effects/MillEffect,combat/Combat,trigger/WrappedAbility}.java
            forge-gui-desktop/src/test/java/forge/ai/simulation/GameCopierOrphanEffectTest.java
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        selectors="$class,BarrowgoyfTest"
        sources=(
            Mage.Sets/src/mage/cards/{b/Barrowgoyf,b/Brainstorm,d/DauthiVoidwalker,d/DelverOfSecrets,g/GrizzlyBears,l/LotusPetal,p/Ponder,s/SwordsToPlowshares}.java
            Mage.Sets/src/mage/cards/{b/BaneslayerAngel,b/Bitterblossom,i/InvasionOfZendikar}.java
            Mage/src/main/java/mage/{abilities/TriggeredAbilityImpl,abilities/effects/common/MillThenPutInHandEffect,abilities/common/DealsCombatDamageToAPlayerTriggeredAbility,players/PlayerImpl}.java
            Mage.Tests/src/test/java/org/mage/test/cards/single/m3c/BarrowgoyfTest.java
        )
        ;;
    *) printf 'Usage: %s forge|xmage FRESH_OUTPUT\n' "$0" >&2; exit 2 ;;
esac

common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${BARROWGOYF_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out" "$out/projection" "$out/reports"
cp fixtures/barrowgoyf/windows.json "$out/input.json"
cp "tools/barrowgoyf/$engine/$class.java" "$out/adapter.java"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- crates data fixtures/barrowgoyf tools/barrowgoyf Cargo.toml Cargo.lock >"$out/project-source.status"
(cd "$out" && sha256sum input.json adapter.java) >"$out/inputs.sha256"
sha256sum "$0" >"$out/runner.sha256"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
printf '%s\n' "$selectors" >"$out/test-selectors"
git -C "$reference" grep -inEi 'Barrowgoyf' "$pin" -- ':(glob)**/src/test/**' >"$out/originals.log"

printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
scratch=$(mktemp -d "$(dirname "$out")/barrowgoyf-$engine.XXXXXX")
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
source_manifest="$out/sources.sha256"
if [[ $mode == corrected || $mode == combined ]]; then
    patch="tools/barrowgoyf/$engine/optional-mill.patch"
    if [[ $mode == combined ]]; then
        patch="tools/r01-patches/$engine-optional-trigger-choices.patch"
        if [[ $engine == xmage ]]; then
            sources+=(Mage/src/main/java/mage/abilities/effects/common/counter/AddCountersSourceEffect.java)
        fi
    fi
    cp "$patch" "$out/optional-mill.patch"
    sha256sum "$out/optional-mill.patch" >"$out/patch.sha256"
    (cd "$scratch/source" && git apply "$out/optional-mill.patch")
    source_manifest="$out/corrected-sources.sha256"
    (cd "$scratch/source" && sha256sum "${sources[@]}") >"$source_manifest"
fi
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
        "-Dmagicai.barrowgoyf.input=$out/input.json" "-Dmagicai.barrowgoyf.output=$out/projection" \
        "-Dmagicai.barrowgoyf.mode=${mode/combined/corrected}" test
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

out, adapter, engine = Path(sys.argv[1]), *sys.argv[2:]
names = {f"{row['name']}-{seat}" for row in json.loads((out / 'input.json').read_text())
         for seat in ('One', 'Two')}
assert {file.stem for file in (out / 'projection').glob('*.json')} == names
cases = [case for report in (out / 'reports').glob('TEST-*.xml')
         for case in ElementTree.parse(report).iter('testcase')]
assert sum(case.get('classname') == adapter for case in cases) == len(names)
originals = {case.get('name') for case in cases if case.get('classname') != adapter}
assert originals == (
    {'aStaticEffectWhoseSourceIsNoLongerInAZoneDoesNotBreakTheCopy',
     'anEffectOfAnOldCopyOfACardIsUndoneOnTheCardInTheCopy',
     'aBarrowgoyfThatIsStillInPlayIsCopiedWithItsPower',
     'aSourceThatIsStillInPlayHasItsEffectAppliedOnceInTheCopy'} if engine == 'forge'
    else {'test_Simple', 'test_Simple_NoMill', 'test_Simple_NoReturn', 'test_Simple_CantReturn'}
), originals
assert all(not (case.findall('failure') or case.findall('error') or case.findall('skipped')) for case in cases)
PY
