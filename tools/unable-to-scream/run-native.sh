#!/usr/bin/env bash
# Build a pinned reference archive and run the Aura windows headlessly.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
class=MagicAiUnableToScreamTest
selection=$class
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        files=(forge-gui/res/cardsfolder/u/unable_to_scream.txt)
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        original=org.mage.test.cards.single.dsk.UnableToScreamTest
        files=(Mage.Sets/src/mage/cards/u/UnableToScream.java
               "Mage.Tests/src/test/java/${original//./\/}.java")
        selection="$class,UnableToScreamTest"
        ;;
    *) exit 2 ;;
esac
common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${UNABLE_TO_SCREAM_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
lock="$common/magic-ai-serial-build.lock"
reference="$deps/references/$engine"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
mkdir "$out"
git rev-parse HEAD >"$out/project.revision"
git status --porcelain --untracked-files=all -- Cargo.toml Cargo.lock crates data \
    fixtures/unable-to-scream tools/unable-to-scream >"$out/project-source.status"
test ! -s "$out/project-source.status"
printf '%s\n' "$pin" >"$out/revision"
cp fixtures/unable-to-scream/windows.json "$out/input.json"
sha256sum tools/unable-to-scream/run-native.sh "tools/unable-to-scream/$engine/$class.java" \
    "$out/input.json" >"$out/inputs.sha256"
status=0
git -C "$reference" grep -inE 'Unable[ _]to[ _]Scream|UnableToScream' "$pin" -- \
    ':(glob)**/src/test/**' >"$out/originals.log" || status=$?
if (( status > 1 )); then exit "$status"; fi

exec 9>>"$lock"
flock -x 9
printf 'Acquired %s at %s\n' "$lock" "$(date -u +%FT%TZ)" >"$out/build-lock.log"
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
mkdir "$out/projection" "$scratch/source" "$scratch/java-home" "$scratch/java-tmp"
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
git -C "$reference" archive "$pin" >"$scratch/source.tar"
sha256sum <"$scratch/source.tar" >"$out/archive.sha256"
tar -xf "$scratch/source.tar" -C "$scratch/source"
(cd "$scratch/source" && sha256sum "${files[@]}") >"$out/reference-files.sha256"
adapter="$scratch/source/$module/src/test/java/${package//./\/}/$class.java"
test ! -e "$adapter"
install -D -m 644 "tools/unable-to-scream/$engine/$class.java" "$adapter"

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
command=("$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am
    "-Dtest=$selection" -Dsurefire.failIfNoSpecifiedTests=false
    -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp"
    "-Dmagicai.unable-to-scream.input=$out/input.json" "-Dmagicai.unable-to-scream.output=$out/projection" test)
printf '%q ' "${command[@]}" >"$out/command.txt"
printf '\n' >>"$out/command.txt"
status=0
(cd "$scratch/source" && "${command[@]}") >"$out/native.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
report="$reports/TEST-$package.$class.xml"
if [[ "$engine" == forge && ! -f "$report" ]]; then report="$reports/TEST-TestSuite.xml"; fi
if [[ -f "$report" ]]; then cp "$report" "$out/adapter.xml"; fi
if [[ "$engine" == xmage && -f "$reports/TEST-$original.xml" ]]; then
    cp "$reports/TEST-$original.xml" "$out/original.xml"
fi
(cd "$scratch/source" && sha256sum -c "$out/reference-files.sha256") >"$out/reference-check.log"
if (( status != 0 )); then exit "$status"; fi
test -s "$out/adapter.xml"
if [[ "$engine" == xmage ]]; then test -s "$out/original.xml"; fi
classes="$scratch/source/$module/target/test-classes/${package//./\/}"
(cd "$classes" && find . -name "$class*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
test -s "$out/classes.sha256"
