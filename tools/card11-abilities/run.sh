#!/usr/bin/env bash
# Fresh, headless runs for the featured Force of Negation ability windows.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide rust, forge or xmage}
out=$(realpath -m "${2:?provide a new output directory}")
case "$engine" in
    rust) ;;
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        card_sources=(forge-gui/res/cardsfolder/{c/cori_steel_cutter,d/daze,f/force_of_negation,g/gilded_drake,l/lightning_bolt,m/mishras_bauble,s/stormchasers_talent}.txt)
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        card_sources=(Mage.Sets/src/mage/cards/{c/CoriSteelCutter,d/Daze,f/ForceOfNegation,g/GildedDrake,l/LightningBolt,m/MishrasBauble,s/StormchasersTalent}.java)
        ;;
    *) printf 'Expected rust, forge or xmage\n' >&2; exit 2 ;;
esac

common=$(git rev-parse --path-format=absolute --git-common-dir)
deps="${CARD11_ABILITY_REFERENCE_DEPS:-$(dirname "$common")/.tmp}"
mkdir "$out"
cp fixtures/card11-abilities/windows.json "$out/input.json"
git rev-parse HEAD >"$out/project.revision"
exec 9>>"$common/magic-ai-serial-build.lock"
flock -x 9
date -u +Acquired:%FT%TZ >"$out/build-lock.log"
scratch=$(mktemp -d "$out/build-XXXXXX")
cleanup() {
    status=$?
    printf '%s\n' "$status" >"$out/exit"
    rm -rf -- "$scratch"
    flock -u 9
    date -u +Released:%FT%TZ >>"$out/build-lock.log"
}
trap cleanup EXIT
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export XDG_CACHE_HOME="$scratch/cache" XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data"

if [[ "$engine" == rust ]]; then
    registry="${CARGO_HOME:-$HOME/.cargo}/registry"
    export CARGO_HOME="$scratch/cargo" CARGO_TARGET_DIR="$scratch/target"
    export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
    export CARD11_ABILITY_OUT="$out"
    mkdir "$CARGO_HOME" "$out/recordings" "$out/steps"
    cp -a --reflink=auto "$registry" "$CARGO_HOME/registry"
    rustc -vV >"$out/rustc.version"
    cargo -V >"$out/cargo.version"
    cargo fmt --all -- --check >"$out/fmt.log" 2>&1
    cargo test --locked --offline -j 1 -p mtg-runner --lib --test negation --test q02_cutter \
        --test q02_orb_talent >"$out/tests.log" 2>&1
    cargo build --locked --offline -j 1 -p mtg-runner --bin mtg-runner >"$out/build.log" 2>&1
    runner="$CARGO_TARGET_DIR/debug/mtg-runner"
    sha256sum <"$runner" >"$out/runner.sha256"
    for replay in "$out/recordings/"*.json; do
        printf '%s\n' "$(basename "$replay")"
        "$runner" rules-verify "$replay"
    done >"$out/verify.log" 2>&1
    exit 0
fi

export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
mkdir "$out/projection" "$scratch/source" "$scratch/java-home" "$scratch/java-tmp"
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
git -C "$deps/references/$engine" archive "$pin" >"$scratch/source.tar"
sha256sum <"$scratch/source.tar" >"$out/archive.sha256"
tar -xf "$scratch/source.tar" -C "$scratch/source"
(cd "$scratch/source" && sha256sum "${card_sources[@]}") >"$out/card-sources.sha256"
test_class=MagicAiNegationAbilitiesTest
adapter="$scratch/source/$module/src/test/java/${package//./\/}/$test_class.java"
test ! -e "$adapter"
install -D -m 644 "tools/card11-abilities/$engine/$test_class.java" "$adapter"
sha256sum <"$adapter" >"$out/adapter.sha256"

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
status=0
(
    cd "$scratch/source"
    "$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am \
        "-Dtest=$package.$test_class" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.card11.abilities.input=$out/input.json" \
        "-Dmagicai.card11.abilities.output=$out/projection" test
) >"$out/maven.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
report="$reports/TEST-$package.$test_class.xml"
if [[ "$engine" == forge && ! -f "$report" ]]; then report="$reports/TEST-TestSuite.xml"; fi
if [[ -f "$report" ]]; then cp "$report" "$out/junit.xml"; fi
class_dir="$scratch/source/$module/target/test-classes/${package//./\/}"
if [[ -d "$class_dir" ]]; then
    (cd "$class_dir" && find . -name "$test_class*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
fi
if (( status != 0 )); then exit "$status"; fi
test -s "$out/junit.xml"
test -s "$out/classes.sha256"
(cd "$scratch/source" && sha256sum -c "$out/card-sources.sha256") >"$out/card-sources-check.log"
