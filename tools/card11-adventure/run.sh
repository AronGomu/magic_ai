#!/usr/bin/env bash
# Headless CARD11 evidence runs against the pinned engines.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide rust, forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
case "$engine" in
    rust) ;;
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        card_sources=(forge-gui/res/cardsfolder/{f/foulmire_knight_profane_insight,f/force_of_negation,i/island,p/ponder,s/swamp}.txt)
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        card_sources=(Mage.Sets/src/mage/cards/{f/FoulmireKnight,f/ForceOfNegation,p/Ponder}.java
            Mage/src/main/java/mage/cards/basiclands/{Island,Swamp}.java)
        ;;
    *) printf 'Expected rust, forge or xmage\n' >&2; exit 2 ;;
esac

common=$(git rev-parse --path-format=absolute --git-common-dir)
deps="${CARD11_ADVENTURE_REFERENCE_DEPS:-$(dirname "$common")/.tmp}"
mkdir "$out"
cp fixtures/card11-adventure/windows.json "$out/input.json"
git rev-parse HEAD >"$out/project.revision"
git status --porcelain --untracked-files=no >"$out/project.status"
git status --porcelain --untracked-files=all -- Cargo.toml Cargo.lock crates data fixtures \
    tools/card11-adventure/forge tools/card11-adventure/xmage >"$out/project-source.status"
test ! -s "$out/project-source.status"
sha256sum <"$0" >"$out/runner.sha256"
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
    export CARD11_ADVENTURE_RECORDINGS="$out/recordings" CARD11_ADVENTURE_STEPS="$out/steps"
    mkdir "$CARGO_HOME" "$CARD11_ADVENTURE_RECORDINGS" "$CARD11_ADVENTURE_STEPS"
    cp -a --reflink=auto "$registry" "$CARGO_HOME/registry"
    rustc -vV >"$out/rustc.version"
    cargo -V >"$out/cargo.version"
    cargo fmt --all -- --check >"$out/fmt.log" 2>&1
    cargo test --locked --offline -j 1 -p mtg-core -p mtg-cards -p mtg-policy -p mtg-replay >"$out/rules-tests.log" 2>&1
    cargo test --locked --offline -j 1 -p mtg-runner --lib --test negation --test m02_session \
        --test m09_permanent_copy --test m09_stack_copy --test dauthi -- \
        --skip dauthi_catalogue_delta_is_three_and_old_definitions_are_byte_equivalent \
        >"$out/runner-tests.log" 2>&1
    cargo clippy --locked --offline -j 1 --workspace --all-targets --features mtg-desktop/gui -- \
        -D warnings >"$out/clippy.log" 2>&1
    cargo build --locked --offline -j 1 -p mtg-runner --example verify_card11_adventure >"$out/build.log" 2>&1
    verifier="$CARGO_TARGET_DIR/debug/examples/verify_card11_adventure"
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
test_class=MagicAiNegationAdventureTest
adapter="$scratch/source/$module/src/test/java/${package//./\/}/$test_class.java"
test ! -e "$adapter"
install -D -m 644 "tools/card11-adventure/$engine/$test_class.java" "$adapter"
sha256sum <"$adapter" >"$out/adapter.sha256"

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
maven_test() {
    (cd "$scratch/source" && "$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am \
        "-Dtest=$1" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.card11.adventure.input=$out/input.json" \
        "-Dmagicai.card11.adventure.output=$out/projection" test)
}
status=0
maven_test "$package.$test_class" >"$out/adapter.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
report="$reports/TEST-$package.$test_class.xml"
if [[ "$engine" == forge && ! -f "$report" ]]; then report="$reports/TEST-TestSuite.xml"; fi
if [[ -f "$report" ]]; then cp "$report" "$out/junit.xml"; fi
if (( status != 0 )); then exit "$status"; fi
test -s "$out/junit.xml"
(cd "$scratch/source" && sha256sum -c "$out/card-sources.sha256") >"$out/card-sources-check.log"
class_dir="$scratch/source/$module/target/test-classes/${package//./\/}"
(cd "$class_dir" && find . -name "$test_class*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
test -s "$out/classes.sha256"

if [[ "$engine" == xmage ]]; then
    original=org.mage.test.cards.cost.adventure.AdventureCardsTest
    methods=testCastTreatsToShareAndCuriousPair+testCantCastTreatsToShareTwice+testCastTreatsToShareAndCounter+testCastTreatsToShareAndCopy+testCastOpponentsHandTreatsToShare
    (cd "$scratch/source" && sha256sum "$module/src/test/java/${original//./\/}.java") >"$out/original.sha256"
    maven_test "$original#$methods" >"$out/original.log" 2>&1
    cp "$reports/TEST-$original.xml" "$out/original.xml"
    (cd "$scratch/source" && sha256sum -c "$out/original.sha256") >"$out/original-check.log"
fi
test -s "$out/adapter.log"
