#!/usr/bin/env bash
# Run the printed card in a private, pinned Forge or XMage source archive.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
suite=MagicAiStrategicBetrayalTest
mode=${3:-pristine}
case "$engine:$mode" in
    forge:pristine|xmage:pristine|xmage:corrected) ;;
    *) exit 2 ;;
esac
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        sources=(
            forge-gui/res/cardsfolder/s/strategic_betrayal.txt
            forge-gui/res/cardsfolder/v/veil_of_summer.txt
            forge-game/src/main/java/forge/game/ability/effects/ChooseCardEffect.java
            forge-game/src/main/java/forge/game/ability/effects/ChangeZoneAllEffect.java
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        sources=(
            Mage.Sets/src/mage/cards/s/StrategicBetrayal.java
            Mage.Sets/src/mage/cards/m/MurktideRegent.java
            Mage/src/main/java/mage/abilities/AbilityImpl.java
            Mage.Sets/src/mage/cards/v/VeilOfSummer.java
            Mage/src/main/java/mage/target/common/TargetOpponent.java
            Mage/src/main/java/mage/target/common/TargetControlledCreaturePermanent.java
        )
        ;;
    *) printf 'Usage: %s forge|xmage FRESH_OUTPUT\n' "$0" >&2; exit 2 ;;
esac

scope=tools/strategic-betrayal
fixture=fixtures/strategic-betrayal/windows.json
common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${BETRAYAL_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out" "$out/projection" "$out/reports"
cp "$fixture" "$out/input.json"
cp "$scope/$engine/$suite.java" "$out/adapter.java"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- crates data "$fixture" "$scope" Cargo.toml Cargo.lock >"$out/project-source.status"
(cd "$out" && sha256sum input.json adapter.java) >"$out/inputs.sha256"
sha256sum "$scope/run-native.sh" >"$out/runner.sha256"
pin=$(jq -er --arg engine "$engine" '.[$engine].revision' data/reference-engines.json)
printf '%s\n' "$pin" >"$out/revision"
printf '%s\n' "$suite" >"$out/test-selector"
git -C "$reference" grep -inE 'Strategic Betrayal|StrategicBetrayal|strategic_betrayal' "$pin" \
    -- ':(glob)**/src/test/**' >"$out/originals.log" || test "$?" -eq 1

printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
scratch=$(mktemp -d "$(dirname "$out")/betrayal-$engine.XXXXXX")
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
source_manifest="$out/sources.sha256"
if [[ "$mode" == corrected ]]; then
    patch="$out/graveyard-departure-lookback.patch"
    cp "$scope/xmage/graveyard-departure-lookback.patch" "$patch"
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
        "-Dtest=$suite" -Dsurefire.failIfNoSpecifiedTests=false -Djava.awt.headless=true \
        "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.betrayal.input=$out/input.json" "-Dmagicai.betrayal.output=$out/projection" test
) >"$out/adapter.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
if [[ -d "$reports" ]]; then
    find "$reports" -maxdepth 1 -name 'TEST-*.xml' -exec cp -t "$out/reports" {} +
fi
(cd "$scratch/source" && sha256sum -c "$source_manifest") >"$out/sources-check.log"
if (( status != 0 )); then exit "$status"; fi
classes="$scratch/source/$module/target/test-classes/${package//./\/}"
(cd "$classes" && find . -name "$suite*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
test -s "$out/classes.sha256"

python3 - "$out" "$package.$suite" <<'PY'
import json
from pathlib import Path
import sys
from xml.etree import ElementTree

out, adapter = Path(sys.argv[1]), sys.argv[2]
names = {f"{row['name']}-{seat}" for row in json.loads((out / 'input.json').read_text())
         for seat in ('One', 'Two')}
assert {file.stem for file in (out / 'projection').glob('*.json')} == names
cases = [case for report in (out / 'reports').glob('TEST-*.xml')
         for case in ElementTree.parse(report).iter('testcase')]
assert len(cases) == len(names)
assert all(case.get('classname') == adapter for case in cases)
assert all(not (case.findall('failure') or case.findall('error') or case.findall('skipped')) for case in cases)
PY
