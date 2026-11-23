#!/usr/bin/env bash
# Run the printed card in a fresh, pinned reference archive.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
class=MagicAiUrzasBaubleTest
suites=$class
mode=${3:-pristine}
case "$mode" in
    pristine|corrected) ;;
    *) exit 2 ;;
esac
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        card=forge-gui/res/cardsfolder/u/urzas_bauble.txt
        original=forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloVintageMetaTest.java
        suites="$class,FlatMonteCarloVintageMetaTest"
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        card=Mage.Sets/src/mage/cards/u/UrzasBauble.java
        original=
        ;;
    *) exit 2 ;;
esac

common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${URZAS_BAUBLE_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
lock="$common/magic-ai-serial-build.lock"
reference="$deps/references/$engine"
pin=$(jq -r --arg engine "$engine" '.[$engine].revision' data/reference-engines.json)
mkdir "$out" "$out/projection"
git rev-parse HEAD >"$out/project.revision"
printf '%s\n' "$pin" >"$out/revision"
adapter="tools/urzas-bauble/$engine/$class.java"
cp fixtures/urzas-bauble/windows.json "$out/input.json"
sha256sum "$0" "$adapter" fixtures/urzas-bauble/windows.json >"$out/inputs.sha256"
status=0
git -C "$reference" grep -inE "Urza.?s Bauble|UrzasBauble|urzas_bauble" "$pin" \
    -- ':(glob)**/src/test/**' >"$out/originals.log" || status=$?
if (( status > 1 )); then exit "$status"; fi

exec 9>>"$lock"
flock -x 9
date -u +Acquired:%FT%TZ >"$out/build-lock.log"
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
mkdir "$scratch/source" "$scratch/java-home" "$scratch/java-tmp"
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
git -C "$reference" archive "$pin" >"$scratch/source.tar"
sha256sum <"$scratch/source.tar" >"$out/archive.sha256"
tar -xf "$scratch/source.tar" -C "$scratch/source"
(cd "$scratch/source" && sha256sum "$card" ${original:+"$original"}) >"$out/native-inputs.sha256"
dest="$scratch/source/$module/src/test/java/${package//./\/}/$class.java"
test ! -e "$dest"
install -D -m 644 "$adapter" "$dest"
source_manifest="$out/native-inputs.sha256"
if [[ "$mode" == corrected ]]; then
    patch="$out/private-look.patch"
    cp "tools/urzas-bauble/$engine/private-look.patch" "$patch"
    sha256sum "$patch" >"$out/patch.sha256"
    (cd "$scratch/source" && git apply "$patch")
    source_manifest="$out/corrected-native-inputs.sha256"
    sources=("$card")
    if [[ -n "$original" ]]; then sources+=("$original"); fi
    if [[ "$engine" == forge ]]; then
        sources+=(forge-game/src/main/java/forge/game/ability/effects/RevealEffect.java)
    fi
    (cd "$scratch/source" && sha256sum "${sources[@]}") >"$source_manifest"
fi

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
status=0
(
    cd "$scratch/source"
    "$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am \
        "-Dtest=$suites" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.urzas.input=$out/input.json" "-Dmagicai.urzas.output=$out/projection" test
) >"$out/adapter.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
for report in "$reports"/TEST-*.xml; do
    [[ ! -f "$report" ]] || cp "$report" "$out/"
done
(cd "$scratch/source" && sha256sum -c "$source_manifest") >"$out/native-inputs-check.log"
classes="$scratch/source/$module/target/test-classes/${package//./\/}"
if [[ -d "$classes" ]]; then
    (cd "$classes" && find . -name "$class*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
fi
if (( status != 0 )); then exit "$status"; fi
test -s "$out/classes.sha256"
for window in opponent self empty; do
    for seat in One Two; do
        test -s "$out/projection/$window-$seat.json"
    done
done
