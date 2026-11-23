#!/usr/bin/env bash
# Execute the same authored windows against isolated pinned references.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
class=MagicAiWailTest
mode=${3:-pristine}
case "$engine:$mode" in
    forge:pristine|xmage:pristine|forge:private-keep) ;;
    *) printf 'Expected pristine mode, or private-keep for Forge\n' >&2; exit 2 ;;
esac
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        cards=(forge-gui/res/cardsfolder/{w/wail_of_the_forgotten,l/lightning_bolt,g/grizzly_bears}.txt)
        tests=':(glob)**/src/test/**'
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        cards=(Mage.Sets/src/mage/cards/{w/WailOfTheForgotten,l/LightningBolt,g/GrizzlyBears}.java)
        tests=Mage.Tests
        original=StarvingRevenantTest
        ;;
    *) exit 2 ;;
esac
common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${WAIL_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
reference="$deps/references/$engine"
lock="$common/magic-ai-serial-build.lock"
mkdir "$out"
project=$(git rev-parse HEAD)
git rev-parse "$project" "$project^{tree}" >"$out/project.revision"
git status --porcelain --untracked-files=all -- Cargo.toml Cargo.lock crates data \
    fixtures/wail-of-the-forgotten tools/wail-of-the-forgotten >"$out/project-source.status"
test ! -s "$out/project-source.status"
git show "$project:fixtures/wail-of-the-forgotten/windows.json" >"$out/input.json"
git show "$project:tools/wail-of-the-forgotten/$engine/$class.java" >"$out/adapter.java"
(cd "$out" && sha256sum input.json adapter.java) >"$out/inputs.sha256"
git show "$project:tools/wail-of-the-forgotten/run-native.sh" | sha256sum >"$out/runner.sha256"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
status=0
git -C "$reference" grep -inE 'Wail[ _-]*of[ _-]*the[ _-]*Forgotten' "$pin" -- "$tests" >"$out/originals.log" || status=$?
if (( status > 1 )); then exit "$status"; fi
status=0
git -C "$reference" grep -inE 'DescendCondition|Descend (4|8)' "$pin" -- "$tests" >"$out/descend-originals.log" || status=$?
if (( status > 1 )); then exit "$status"; fi

exec 9>>"$lock"
flock -x 9
printf '%s\n' "$lock" >"$out/build-lock.log"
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
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export XDG_RUNTIME_DIR="$scratch/runtime"
export XDG_CACHE_HOME="$scratch/cache" XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data"
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
mkdir "$XDG_RUNTIME_DIR" "$out/projection" "$scratch/source" "$scratch/java-home" "$scratch/java-tmp"
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
git -C "$reference" archive "$pin" >"$scratch/source.tar"
sha256sum <"$scratch/source.tar" >"$out/archive.sha256"
tar -xf "$scratch/source.tar" -C "$scratch/source"
(cd "$scratch/source" && sha256sum "${cards[@]}") >"$out/cards.sha256"
source_manifest="$out/cards.sha256"
if [[ $mode == private-keep ]]; then
    python3 - "$scratch/source/${cards[0]}" <<'PY'
from pathlib import Path
import sys

path = Path(sys.argv[1])
source = path.read_bytes()
original = b"SVar:DBLook:DB$ Dig | DigNum$ 3 | ChangeValid$ Card | "
if source.count(original) != 1:
    raise ValueError("Expected one pinned dig effect")
path.write_bytes(source.replace(original, original + b"NoReveal$ True | "))
PY
    source_manifest="$out/corrected-cards.sha256"
    (cd "$scratch/source" && sha256sum "${cards[@]}") >"$source_manifest"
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
        "-Dtest=$class${original:+,$original}" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.wail.input=$out/input.json" "-Dmagicai.wail.output=$out/projection" test
) >"$out/adapter.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
report="$reports/TEST-$package.$class.xml"
if [[ "$engine" == forge && ! -f "$report" ]]; then report="$reports/TEST-TestSuite.xml"; fi
if [[ -f "$report" ]]; then cp "$report" "$out/adapter.xml"; fi
if [[ -n "${original:-}" ]]; then
    original_report="$reports/TEST-org.mage.test.cards.single.lci.$original.xml"
    if [[ -f "$original_report" ]]; then cp "$original_report" "$out/original.xml"; fi
fi
(cd "$scratch/source" && sha256sum -c "$source_manifest") >"$out/cards-check.log"
if (( status != 0 )); then exit "$status"; fi
test -s "$out/adapter.xml"
classes="$scratch/source/$module/target/test-classes/${package//./\/}"
(cd "$classes" && find . -name "$class*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
test -s "$out/classes.sha256"
