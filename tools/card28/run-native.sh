#!/usr/bin/env bash
set -euo pipefail
if (( $# < 3 )); then
    printf 'Usage: %s RUST_RECORDINGS FRESH_OUTPUT xmage|forge [xmage|forge]\n' "$0" >&2
    exit 2
fi
inputs=$(realpath "$1")
out=$(realpath -m "$2")
shift 2
cd "$(git rev-parse --show-toplevel)"
shared=$(git rev-parse --path-format=absolute --git-common-dir)
deps="$(dirname "$shared")/.tmp"
mkdir "$out"
mkdir "$out/inputs"
cp "$inputs"/falls-{keep,mill,source-loss,consign}-One-human-play.json "$out/inputs"
exec 9>>"$shared/magic-ai-serial-build.lock"
flock -x 9
date -u +Acquired:%FT%TZ >"$out/build-lock.log"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
scratch=$(mktemp -d "$out/build-XXXXXX")
cleanup() {
    rm -rf -- "$scratch"
    flock -u 9
    date -u +Released:%FT%TZ >>"$out/build-lock.log"
}
trap cleanup EXIT
git rev-parse HEAD >"$out/project.revision"
java -version >"$out/java.version" 2>&1
maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
"$maven" -version >"$out/maven.version" 2>&1
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
status=0
for engine in "$@"; do
    case "$engine" in
        xmage) module=Mage.Tests; package=org.mage.test.magicai ;;
        forge) module=forge-gui-desktop; package=forge.ai.simulation ;;
        *) exit 2 ;;
    esac
    pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
    printf '%s\n' "$pin" >"$out/$engine.revision"
    tree="$scratch/$engine"
    mkdir "$tree" "$out/$engine" "$scratch/$engine-home"
    git -C "$deps/references/$engine" archive "$pin" >"$scratch/source.tar"
    sha256sum "$scratch/source.tar" >"$out/$engine-source.sha256"
    tar -xf "$scratch/source.tar" -C "$tree"
    rm "$scratch/source.tar"
    test_class=MagicAiFallsTest
    adapter="$tree/$module/src/test/java/${package//./\/}/$test_class.java"
    test ! -e "$adapter"
    mkdir -p "$(dirname "$adapter")"
    cp "tools/card28/$engine/$test_class.java" "$adapter"
    sha256sum "$adapter" "$out/inputs/"*.json >"$out/$engine-inputs.sha256"
    exit_code=0
    (
        cd "$tree"
        "$maven" -B -ntp -o -Dmaven.repo.local="$scratch/m2" -pl "$module" -am \
            -Dtest="$package.$test_class" -Dsurefire.failIfNoSpecifiedTests=false \
            -Djava.awt.headless=true -Duser.home="$scratch/$engine-home" \
            -Dmagicai.scenarios="$out/inputs" -Dmagicai.output="$out/$engine" test
    ) >"$out/$engine.log" 2>&1 || exit_code=$?
    printf '%s\n' "$exit_code" >"$out/$engine.exit"
    report="$tree/$module/target/surefire-reports/TEST-$package.$test_class.xml"
    if [[ -f "$report" ]]; then cp "$report" "$out/$engine.xml"; fi
    class="$tree/$module/target/test-classes/${package//./\/}"
    if [[ -d "$class" ]]; then
        find "$class" -name "$test_class*.class" -print0 | sort -z | xargs -0 -r sha256sum >"$out/$engine-classes.sha256"
    fi
    if (( exit_code != 0 )) || [[ ! -f "$out/$engine.xml" ]]; then status=1; fi
    rm -rf -- "$tree" "$scratch/$engine-home"
done
exit "$status"
