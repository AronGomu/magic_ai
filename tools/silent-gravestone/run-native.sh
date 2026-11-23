#!/usr/bin/env bash
# Build and run unmodified pinned engines with only a ticket-local test adapter added.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
scope=tools/silent-gravestone
class=MagicAiSilentGravestoneTest
selectors=$class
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
            forge-gui/res/cardsfolder/s/silent_gravestone.txt
            forge-game/src/main/java/forge/game/{ability/effects/ChangeZoneAllEffect.java,spellability/TargetRestrictions.java,staticability/StaticAbilityCantTarget.java}
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        selectors+=',AmzuSwarmsHungerTest#test_GreatestManaValueAmongYourCardsOnly,KetramoseTheNewDawnTest#testExile'
        sources=(
            Mage.Sets/src/mage/cards/s/SilentGravestone.java
            Mage/src/main/java/mage/abilities/effects/common/{CantBeTargetedCardsGraveyardsEffect.java,ExileSourceEffect.java,ExileGraveyardAllPlayersEffect.java}
            Mage.Tests/src/test/java/org/mage/test/cards/single/{clu/AmzuSwarmsHungerTest.java,dft/KetramoseTheNewDawnTest.java}
        )
        ;;
    *) exit 2 ;;
esac
common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${GRAVESTONE_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out" "$out/projection" "$out/reports" "$out/diagnostics"
cp fixtures/silent-gravestone/windows.json "$out/input.json"
cp "$scope/$engine/$class.java" "$out/adapter.java"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- crates data fixtures/silent-gravestone "$scope" >"$out/project-source.status"
(cd "$out" && sha256sum input.json adapter.java) >"$out/inputs.sha256"
sha256sum "$scope/run-native.sh" >"$out/runner.sha256"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
printf '%s\n' "$selectors" >"$out/test-selectors"
status=0
git -C "$reference" grep -inE 'Silent[ _-]*Gravestone' "$pin" -- ':(glob)**/src/test/**' \
    >"$out/direct-originals.log" || status=$?
if (( status > 1 )); then exit "$status"; fi
status=0
git -C "$reference" grep -inE 'Ground Seal|GroundSeal|Relic of Progenitus|ExileGraveyardAllPlayers' \
    "$pin" -- ':(glob)**/src/test/**' >"$out/related-originals.log" || status=$?
if (( status > 1 )); then exit "$status"; fi

printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
scratch=$(mktemp -d "/var/tmp/gravestone-$engine.XXXXXX")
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
export XDG_RUNTIME_DIR="$scratch/rt" TMPDIR="$scratch/tmp"
export XDG_CACHE_HOME="$scratch/cache" XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data"
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
mkdir -m 700 "$XDG_RUNTIME_DIR" "$TMPDIR" "$scratch/source" "$scratch/java-home"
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
    patch="$out/graveyard-target-offers.patch"
    cp "$scope/xmage/graveyard-target-offers.patch" "$patch"
    sha256sum "$patch" >"$out/patch.sha256"
    (cd "$scratch/source" && git apply "$patch")
    sources+=(Mage/src/main/java/mage/{target/Target,abilities/effects/common/CantBeTargetedCardsGraveyardsEffect}.java)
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
        "-Dtest=$selectors" -Dsurefire.failIfNoSpecifiedTests=false -Djava.awt.headless=true \
        "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$TMPDIR" \
        "-Dmagicai.gravestone.input=$out/input.json" "-Dmagicai.gravestone.output=$out/projection" \
        "-Dmagicai.gravestone.diagnostics=$out/diagnostics" test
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
