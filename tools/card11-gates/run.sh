#!/usr/bin/env bash
# Run one CARD11 stack gate suite and retain its headless evidence in a fresh directory.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide rust, xmage or forge}
out=$(realpath -m "${2:?provide a fresh output directory}")
case "$engine" in
    rust) ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        negation_source=Mage.Sets/src/mage/cards/f/ForceOfNegation.java
        card_sources=(Mage.Sets/src/mage/cards/{a/Abrade,c/ConsignToMemory,d/DragonsRageChanneler,g/GildedDrake,h/Hydroblast,l/LightningBolt,m/MishrasBauble,p/Ponder}.java)
        ;;
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        negation_source=forge-gui/res/cardsfolder/f/force_of_negation.txt
        card_sources=(forge-gui/res/cardsfolder/{a/abrade,c/consign_to_memory,d/dragons_rage_channeler,g/gilded_drake,h/hydroblast,l/lightning_bolt,m/mishras_bauble,p/ponder}.txt)
        ;;
    *) printf 'Expected rust, xmage or forge\n' >&2; exit 2 ;;
esac

shared=$(git rev-parse --path-format=absolute --git-common-dir)
deps="$(dirname "$shared")/.tmp"
mkdir "$out"
exec 9>>"$shared/magic-ai-serial-build.lock"
flock -x 9
date -u +Acquired:%FT%TZ >"$out/build-lock.log"
scratch=$(mktemp -d "$out/build-XXXXXX")
cleanup() {
    rm -rf -- "$scratch"
    flock -u 9
    date -u +Released:%FT%TZ >>"$out/build-lock.log"
}
trap cleanup EXIT
if flock -n "$shared/magic-ai-serial-build.lock" true; then
    printf 'Shared BUILD lock is not exclusive\n' >&2
    exit 1
fi
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export XDG_CACHE_HOME="$scratch/cache" XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data"
cp fixtures/card11/negation-gates.json "$out/input.json"
git rev-parse HEAD >"$out/project.revision"

if [[ "$engine" == rust ]]; then
    registry="${CARGO_HOME:-$HOME/.cargo}/registry"
    export CARGO_HOME="$scratch/cargo" CARGO_TARGET_DIR="$scratch/target"
    export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
    export CARD11_GATE_RECORDINGS_DIR="$out/recordings" CARD11_GATE_STEPS_DIR="$out/steps"
    mkdir "$CARGO_HOME" "$CARD11_GATE_RECORDINGS_DIR" "$CARD11_GATE_STEPS_DIR"
    cp -a --reflink=auto "$registry" "$CARGO_HOME/registry"
    rustc -vV >"$out/rustc.version"
    cargo -V >"$out/cargo.version"
    sha256sum crates/mtg-runner/src/session/q02_{counter_tests,negation_gates}.rs \
        crates/mtg-runner/tests/support/card11_stack_lens.rs \
        crates/mtg-runner/examples/verify_card11_live_type.rs Cargo.lock >"$out/sources.sha256"
    cargo fmt --all -- --check >"$out/fmt.log" 2>&1
    cargo test --locked --offline -j 1 -p mtg-runner --lib --test negation --test flute >"$out/runner-tests.log" 2>&1
    cargo test --locked --offline -j 1 -p mtg-cards --test force_of_negation --test replicate >"$out/card-tests.log" 2>&1
    cargo test --locked --offline -j 1 -p mtg-replay --test m02_countering --test m06_consumers >"$out/replay-tests.log" 2>&1
    cargo build --locked --offline -j 1 -p mtg-runner --bin mtg-runner \
        --example verify_card11_live_type >"$out/build.log" 2>&1
    runner="$CARGO_TARGET_DIR/debug/mtg-runner"
    lens_verifier="$CARGO_TARGET_DIR/debug/examples/verify_card11_live_type"
    (cd "$CARGO_TARGET_DIR/debug" && sha256sum mtg-runner examples/verify_card11_live_type) >"$out/verifiers.sha256"
    for record in "$out/recordings/"*.json; do
        printf 'Verifying %s\n' "$(basename "$record")"
        case "$(basename "$record")" in
            card11-live-stack-type-*) "$lens_verifier" "$record" ;;
            *) "$runner" rules-verify "$record" ;;
        esac
    done >"$out/verify.log" 2>&1
    printf '0\n' >"$out/exit"
    exit 0
fi

export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
mkdir "$out/projection" "$scratch/source" "$scratch/java-home" "$scratch/java-tmp"
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
git -C "$deps/references/$engine" archive "$pin" >"$scratch/source.tar"
sha256sum <"$scratch/source.tar" | cut -d ' ' -f 1 >"$out/archive.sha256"
tar -xf "$scratch/source.tar" -C "$scratch/source"
(cd "$scratch/source" && sha256sum "$negation_source" "${card_sources[@]}") >"$out/card-sources.sha256"

test_class=MagicAiNegationGatesTest
adapter="$scratch/source/$module/src/test/java/${package//./\/}/$test_class.java"
test ! -e "$adapter"
install -D -m 644 "tools/card11-gates/$engine/$test_class.java" "$adapter"
sha256sum <"$adapter" | cut -d ' ' -f 1 >"$out/adapter.sha256"

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
status=0
(
    cd "$scratch/source"
    "$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am \
        "-Dtest=$package.$test_class" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.card11.gates.input=$out/input.json" "-Dmagicai.card11.gates.output=$out/projection" test
) >"$out/maven.log" 2>&1 || status=$?
printf '%s\n' "$status" >"$out/exit"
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
