#!/usr/bin/env bash
# Run the paired windows on the pinned, unmodified card implementations.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
class=MagicAiIntoTheFloodMawTest
original_class=
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai
        test_paths=(':(glob)**/src/test/**')
        selectors="$class"
        sources=(
            forge-gui/res/cardsfolder/{i/into_the_flood_maw,e/essence_warden,l/lightning_bolt,t/tormods_crypt,c/counterspell}.txt
            forge-gui/res/tokenscripts/u_1_1_fish.txt
            forge-game/src/main/java/forge/game/{GameActionUtil,ability/AbilityUtils,ability/effects/TokenEffect,cost/CostPromiseGift,zone/MagicStack}.java
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        test_paths=(':(glob)**/src/test/**' Mage.Tests)
        selectors="$class,GiftTest"
        original_class=org.mage.test.cards.abilities.keywords.GiftTest
        sources=(
            Mage.Sets/src/mage/cards/{i/IntoTheFloodMaw,e/EssenceWarden,l/LightningBolt,t/TormodsCrypt,c/Counterspell}.java
            Mage/src/main/java/mage/{abilities/keyword/GiftAbility,constants/GiftType,game/permanent/token/FishNoAbilityToken}.java
            Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/GiftTest.java
        )
        ;;
    *) exit 2 ;;
esac
common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${FLOOD_MAW_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- Cargo.toml Cargo.lock crates data \
    fixtures/into-the-flood-maw tools/into-the-flood-maw >"$out/project-source.status"
cp fixtures/into-the-flood-maw/windows.json "$out/input.json"
cp "tools/into-the-flood-maw/$engine/$class.java" "$out/adapter.java"
sha256sum "$0" >"$out/runner.sha256"
(cd "$out" && sha256sum input.json adapter.java) >"$out/inputs.sha256"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
printf '%s\n' "$selectors" >"$out/test-selectors"
status=0
git -C "$reference" grep -inE 'Into[ _]?the[ _]?Flood[ _]?Maw|\bGift(Test)?\b|TAPPED_FISH|u_1_1_fish' "$pin" -- "${test_paths[@]}" >"$out/originals.log" || status=$?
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
        "-Dtest=$selectors" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.into-the-flood-maw.input=$out/input.json" "-Dmagicai.into-the-flood-maw.output=$out/projection" test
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

python3 - "$out" "$package.$class" "$original_class" <<'PY'
import json
from pathlib import Path
import sys
from xml.etree import ElementTree

out = Path(sys.argv[1])
windows = json.loads((out / "input.json").read_text())
names = {f"{window['name']}-{seat}" for window in windows for seat in ("One", "Two")}
assert {file.stem for file in (out / "projection").glob("*.json")} == names
cases = [case for report in (out / "reports").glob("TEST-*.xml")
         for case in ElementTree.parse(report).iter("testcase")]
assert sum(case.get("classname") == sys.argv[2] for case in cases) == len(names)
if original := sys.argv[3]:
    assert sum(case.get("classname") == original for case in cases) == 16
assert all(not (case.findall("failure") or case.findall("error") or case.findall("skipped"))
           for case in cases)
PY
