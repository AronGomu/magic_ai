#!/usr/bin/env bash
# Compare the printed Crypt on pinned sources with headless scripted input.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?provide forge or xmage}
out=$(realpath -m "${2:?provide a fresh output directory}")
case "$engine" in
    forge)
        module=forge-gui-desktop
        package=forge.ai.simulation
        card=forge-gui/res/cardsfolder/t/tormods_crypt.txt
        ;;
    xmage)
        module=Mage.Tests
        package=org.mage.test.magicai
        card=Mage.Sets/src/mage/cards/t/TormodsCrypt.java
        ;;
    *) exit 2 ;;
esac
common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${CRYPT_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
lock="$common/magic-ai-serial-build.lock"
mkdir "$out"
git rev-parse HEAD >"$out/project.revision"
git status --porcelain --untracked-files=all -- Cargo.toml Cargo.lock crates data fixtures/tormods-crypt tools/tormods-crypt >"$out/project-source.status"
test ! -s "$out/project-source.status"
cp fixtures/tormods-crypt/windows.json "$out/input.json"
class=MagicAiTormodsCryptTest
sha256sum "$0" "tools/tormods-crypt/$engine/$class.java" >"$out/inputs.sha256"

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
if flock -n "$lock" true; then
    printf 'Shared BUILD lock is not exclusive\n' >&2
    exit 1
fi
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export XDG_CACHE_HOME="$scratch/cache" XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data"
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
mkdir "$out/projection" "$scratch/source" "$scratch/java-home" "$scratch/java-tmp"
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
git -C "$deps/references/$engine" archive "$pin" >"$scratch/source.tar"
sha256sum <"$scratch/source.tar" >"$out/archive.sha256"
tar -xf "$scratch/source.tar" -C "$scratch/source"
(cd "$scratch/source" && sha256sum "$card") >"$out/card.sha256"
adapter="$scratch/source/$module/src/test/java/${package//./\/}/$class.java"
test ! -e "$adapter"
install -D -m 644 "tools/tormods-crypt/$engine/$class.java" "$adapter"

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
maven_test() (
    cd "$scratch/source"
    "$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl "$module" -am \
        "-Dtest=$1" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" \
        "-Dmagicai.crypt.input=$out/input.json" "-Dmagicai.crypt.output=$out/projection" test
)
reports="$scratch/source/$module/target/surefire-reports"
status=0
maven_test "$package.$class" >"$out/adapter.log" 2>&1 || status=$?
report="$reports/TEST-$package.$class.xml"
if [[ "$engine" == forge && ! -f "$report" ]]; then report="$reports/TEST-TestSuite.xml"; fi
if [[ -f "$report" ]]; then cp "$report" "$out/adapter.xml"; fi
if (( status != 0 )); then exit "$status"; fi
test -s "$out/adapter.xml"
(cd "$scratch/source" && sha256sum -c "$out/card.sha256") >"$out/card-check.log"
classes="$scratch/source/$module/target/test-classes/${package//./\/}"
(cd "$classes" && find . -name "$class*.class" -print0 | sort -z | xargs -0 -r sha256sum) >"$out/classes.sha256"
test -s "$out/classes.sha256"

if [[ "$engine" == xmage ]]; then
    originals=(
        org.mage.test.cards.single.lci.DireBlunderbussTest
        org.mage.test.cards.single.mir.GrinningTotemTest
        org.mage.test.cards.single.spm.ArachnePsionicWeaverTest
        org.mage.test.cards.single.spm.LadyOctopusInspiredInventorTest
        org.mage.test.cards.single.spm.RhinosRampageTest
        org.mage.test.cards.single.tle.FangRokusCompanionTest
    )
    selector=$(IFS=,; printf '%s' "${originals[*]}")
    maven_test "$selector" >"$out/originals.log" 2>&1 || status=$?
    printf '%s\n' "$status" >"$out/originals.exit"
    for original in "${originals[@]}"; do
        cp "$reports/TEST-$original.xml" "$out/"
    done
    exit "$status"
fi
