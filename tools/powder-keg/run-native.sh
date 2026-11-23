#!/usr/bin/env bash
# Run authored windows against an isolated archive of each pinned engine.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
scope=tools/powder-keg
class=MagicAiPowderKegTest
mode=${3:-decline}
case "$mode" in
    decline|accept-absent|corrected|combined) ;;
    *) printf 'Expected decline, accept-absent, corrected, or combined mode\n' >&2; exit 2 ;;
esac
originals=()
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        sources=(
            forge-gui/res/cardsfolder/p/powder_keg.txt
            forge-game/src/main/java/forge/game/{ability/effects/DestroyAllEffect.java,trigger/WrappedAbility.java,cost/CostSacrifice.java}
        )
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        originals=('NightSideCMCTest#insectileAbberationEngeeredExplosivesSunburstIs1Test' 'DauthiVoidwalkerTest#test_FromBattlefield')
        sources=(
            Mage.Sets/src/mage/cards/p/PowderKeg.java
            Mage/src/main/java/mage/abilities/{TriggeredAbilityImpl.java,costs/common/SacrificeSourceCost.java,effects/common/DestroyAllEffect.java}
            Mage/src/main/java/mage/abilities/effects/common/counter/AddCountersSourceEffect.java
            Mage/src/main/java/mage/filter/predicate/mageobject/ManaValueEqualToCountersSourceCountPredicate.java
            Mage.Tests/src/test/java/org/mage/test/cards/single/{soi/NightSideCMCTest.java,mh2/DauthiVoidwalkerTest.java}
        )
        ;;
    *) printf 'Usage: %s forge|xmage FRESH_OUTPUT\n' "$0" >&2; exit 2 ;;
esac
selectors=$(IFS=,; printf '%s' "$class${originals[*]:+,}${originals[*]}")
common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${KEG_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out" "$out/projection" "$out/reports"
cp fixtures/powder-keg/windows.json "$out/input.json"
cp "$scope/$engine/$class.java" "$out/adapter.java"
git rev-parse HEAD 'HEAD^{tree}' >"$out/project.revision"
git status --porcelain --untracked-files=all -- crates data fixtures/powder-keg "$scope" >"$out/project-source.status"
(cd "$out" && sha256sum input.json adapter.java) >"$out/inputs.sha256"
sha256sum "$scope/run-native.sh" >"$out/runner.sha256"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
printf '%s\n' "$selectors" >"$out/test-selectors"
status=0
git -C "$reference" grep -inE 'Powder[ _-]*Keg' "$pin" -- ':(glob)**/src/test/**' \
    >"$out/direct-originals.log" || status=$?
if (( status > 1 )); then exit "$status"; fi
status=0
git -C "$reference" grep -inE 'Engineered Explosives|Ratchet Bomb|Blast Zone|Dauthi Voidwalker|Null Rod|Eon Hub' \
    "$pin" -- ':(glob)**/src/test/**' >"$out/related-originals.log" || status=$?
if (( status > 1 )); then exit "$status"; fi

printf '%s\n' "$lock" >"$out/build-lock.log"
date -u +Queued:%FT%TZ >>"$out/build-lock.log"
exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >>"$out/build-lock.log"
scratch=$(mktemp -d "/var/tmp/keg-$engine.XXXXXX")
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
source_manifest="$out/sources.sha256"
if [[ $mode == corrected || $mode == combined ]]; then
    patch="$scope/$engine/absent-source-counter.patch"
    if [[ $mode == combined ]]; then
        patch="tools/r01-patches/$engine-optional-trigger-choices.patch"
        if [[ $engine == xmage ]]; then
            sources+=(Mage/src/main/java/mage/abilities/effects/common/MillThenPutInHandEffect.java)
        fi
    fi
    cp "$patch" "$out/absent-source-counter.patch"
    sha256sum "$out/absent-source-counter.patch" >"$out/patch.sha256"
    (cd "$scratch/source" && git apply "$out/absent-source-counter.patch")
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
        "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$TMPDIR" \
        "-Dmagicai.keg.input=$out/input.json" "-Dmagicai.keg.output=$out/projection" \
        "-Dmagicai.keg.mode=$mode" test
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
