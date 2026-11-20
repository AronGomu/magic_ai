#!/usr/bin/env bash
# Fresh headless builds for the CARD11 printed cost and exile windows.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide rust, forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
case "$engine" in
    rust) ;;
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        card_sources=(forge-gui/res/cardsfolder/{c/counterspell,d/dauthi_voidwalker,f/force_of_negation,l/lightning_bolt,p/ponder,r/rest_in_peace,s/stonebinders_familiar,t/thalia_guardian_of_thraben}.txt)
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        card_sources=(Mage.Sets/src/mage/cards/{c/Counterspell,d/DauthiVoidwalker,f/ForceOfNegation,l/LightningBolt,p/Ponder,r/RestInPeace,s/StonebindersFamiliar,t/ThaliaGuardianOfThraben}.java)
        ;;
    *) printf 'Expected rust, forge or xmage\n' >&2; exit 2 ;;
esac

common=$(git rev-parse --path-format=absolute --git-common-dir)
deps="${CARD11_COST_EXILE_REFERENCE_DEPS:-$(dirname "$common")/.tmp}"
mkdir "$out"
cp fixtures/card11-cost-exile/windows.json "$out/input.json"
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
if flock -n "$common/magic-ai-serial-build.lock" true; then
    printf 'Shared BUILD lock is not exclusive\n' >&2
    exit 1
fi
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export XDG_CACHE_HOME="$scratch/cache" XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data"

if [[ "$engine" == rust ]]; then
    registry="${CARGO_HOME:-$HOME/.cargo}/registry"
    export CARGO_HOME="$scratch/cargo" CARGO_TARGET_DIR="$scratch/target"
    export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
    export CARD11_COST_EXILE_RECORDINGS="$out/recordings" CARD11_COST_EXILE_STEPS="$out/steps"
    mkdir "$CARGO_HOME" "$CARD11_COST_EXILE_RECORDINGS" "$CARD11_COST_EXILE_STEPS"
    cp -a --reflink=auto "$registry" "$CARGO_HOME/registry"
    rustc -vV >"$out/rustc.version"
    cargo -V >"$out/cargo.version"
    cargo fmt --all -- --check >"$out/fmt.log" 2>&1
    cargo test --locked --offline -j 1 -p mtg-core --lib >"$out/core-tests.log" 2>&1
    cargo test --locked --offline -j 1 -p mtg-cards --test force_of_negation --test replicate >"$out/card-tests.log" 2>&1
    cargo test --locked --offline -j 1 -p mtg-replay --test m07_cost_modifiers --test m06_consumers >"$out/replay-tests.log" 2>&1
    cargo test --locked --offline -j 1 -p mtg-runner --lib --test negation --test m02_session >"$out/runner-tests.log" 2>&1
    cargo clippy --locked --offline -j 1 -p mtg-runner --lib --tests -- -D warnings >"$out/clippy.log" 2>&1
    cargo build --locked --offline -j 1 -p mtg-runner --example verify_card11_cost_exile >"$out/build.log" 2>&1
    verifier="$CARGO_TARGET_DIR/debug/examples/verify_card11_cost_exile"
    sha256sum <"$verifier" >"$out/verifier.sha256"
    for replay in "$out/recordings/"*.json; do
        "$verifier" "$replay"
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
test_class=MagicAiNegationCostExileTest
adapter="$scratch/source/$module/src/test/java/${package//./\/}/$test_class.java"
test ! -e "$adapter"
install -D -m 644 "tools/card11-cost-exile/$engine/$test_class.java" "$adapter"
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
        "-Dmagicai.card11.costexile.input=$out/input.json" \
        "-Dmagicai.card11.costexile.output=$out/projection" test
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
