#!/usr/bin/env bash
# Run Ethereal Forager's decision windows against isolated pinned native engines.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
class=MagicAiEtherealForagerTest
mode=${3:-pristine}
case "$engine:$mode" in
    forge:pristine|xmage:pristine|xmage:corrected) ;;
    *) printf 'Expected pristine mode, or corrected for XMage\n' >&2; exit 2 ;;
esac
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        selectors="$class"
        sources=(
            forge-gui/res/cardsfolder/e/ethereal_forager.txt
            forge-game/src/main/java/forge/game/{ability/effects/ChangeZoneEffect,combat/CombatUtil,cost/CostAdjustment}.java
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        selectors="$class,DelveTest,CommandersCastTest#test_ExileWithDelvePayAndReturn"
        sources=(
            Mage.Sets/src/mage/cards/e/EtherealForager.java
            Mage/src/main/java/mage/{abilities/keyword/DelveAbility,util/CardUtil}.java
            Mage.Tests/src/test/java/org/mage/test/cards/{abilities/keywords/DelveTest,continuous/CommandersCastTest}.java
        )
        ;;
    *) exit 2 ;;
esac
common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${FORAGER_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out"
cp fixtures/ethereal-forager/windows.json "$out/input.json"
cp "tools/ethereal-forager/$engine/$class.java" "$out/adapter.java"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- crates data fixtures/ethereal-forager \
    tools/ethereal-forager Cargo.toml Cargo.lock >"$out/project-source.status"
(cd "$out" && sha256sum input.json adapter.java) >"$out/inputs.sha256"
sha256sum "$0" >"$out/runner.sha256"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
printf '%s\n' "$selectors" >"$out/test-selectors"
status=0
git -C "$reference" grep -inE 'Ethereal[ _-]+Forager' "$pin" \
    -- ':(glob)**/src/test/**' >"$out/card-specific-originals.log" || status=$?
if (( status > 1 )); then exit "$status"; fi

printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
scratch=$(mktemp -d "${FORAGER_NATIVE_SCRATCH:-/tmp}/ethereal-forager-$engine.XXXXXX")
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
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
git -C "$reference" archive "$pin" | tee >(sha256sum >"$out/archive.sha256") | tar -xf - -C "$scratch/source"
(cd "$scratch/source" && sha256sum "${sources[@]}") >"$out/sources.sha256"
source_manifest="$out/sources.sha256"
if [[ $mode == corrected ]]; then
    cp tools/ethereal-forager/xmage/linked-delve-source.patch "$out/linked-delve-source.patch"
    sha256sum "$out/linked-delve-source.patch" >"$out/patch.sha256"
    (cd "$scratch/source" && git apply "$out/linked-delve-source.patch")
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
        "-Dtest=$selectors" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.forager.input=$out/input.json" "-Dmagicai.forager.output=$out/projection" test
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
assert originals == ({'DelveTest', 'CommandersCastTest'} if sys.argv[3] == 'xmage' else set())
assert all(not (case.findall('failure') or case.findall('error') or case.findall('skipped')) for case in cases)
PY
