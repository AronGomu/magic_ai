#!/usr/bin/env bash
set -euo pipefail
if (( $# < 2 )); then
    printf 'Usage: %s FRESH_OUTPUT xmage|forge [xmage|forge]\n' "$0" >&2
    exit 2
fi
cd "$(git rev-parse --show-toplevel)"
shared=$(git rev-parse --path-format=absolute --git-common-dir)
deps="$(dirname "$shared")/.tmp"
out=$(realpath -m "${1:?provide a fresh output directory}")
mkdir "$out"
exec 9>>"$shared/magic-ai-serial-build.lock"
flock -x 9
printf "Acquired shared BUILD lock %s at %s\n" "$shared/magic-ai-serial-build.lock" "$(date -u +%FT%TZ)" >"$out/build-lock.log"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
scratch=$(mktemp -d "$out/build-XXXXXX")
trap 'rm -rf -- "$scratch"' EXIT
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
cp fixtures/m06-land-native/checkpoints.json "$out/input.json"
status_all=0
git rev-parse HEAD >"$out/project.revision"
java -version >"$out/java.version" 2>&1
"$deps/toolchains/apache-maven-3.9.11/bin/mvn" -version >"$out/maven.version" 2>&1
for engine in "${@:2}"; do
    case "$engine" in
        xmage) module=Mage.Tests; package=org.mage.test.magicai ;;
        forge) module=forge-gui-desktop; package=forge.ai.simulation ;;
        *) exit 2 ;;
    esac
    pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
    source_tree="$scratch/$engine"
    mkdir "$source_tree" "$out/$engine" "$scratch/$engine-home"
    git -C "$deps/references/$engine" archive "$pin" >"$scratch/$engine.tar"
    sha256sum "$scratch/$engine.tar" >"$out/$engine-source.sha256"
    tar -xf "$scratch/$engine.tar" -C "$source_tree"
    rm "$scratch/$engine.tar"
    test_class=MagicAiLandSubtypeSettingTest
    adapter="$source_tree/$module/src/test/java/${package//./\/}/$test_class.java"
    test ! -e "$adapter"
    mkdir -p "$(dirname "$adapter")"
    cp "tools/m06-land-native/$engine/$test_class.java" "$adapter"
    sha256sum "$adapter" "$out/input.json" >"$out/$engine-inputs.sha256"
    printf '%s\n' "$pin" >"$out/$engine.revision"
    status=0
    (
        cd "$source_tree"
        "$deps/toolchains/apache-maven-3.9.11/bin/mvn" -B -ntp -o -Dmaven.repo.local="$scratch/m2" \
            -pl "$module" -am -Dtest="$package.$test_class" -Dsurefire.failIfNoSpecifiedTests=false \
            -Djava.awt.headless=true -Duser.home="$scratch/$engine-home" \
            -Dmagicai.fixture="$out/input.json" -Dmagicai.output="$out/$engine" test
    ) >"$out/$engine.log" 2>&1 || status=$?
    report="$source_tree/$module/target/surefire-reports/TEST-$package.$test_class.xml"
    if [[ -f "$report" ]]; then
        cp "$report" "$out/$engine.xml"
    fi
    printf '%s\n' "$status" >"$out/$engine.exit"
    if (( status != 0 )) || [[ ! -f "$out/$engine.xml" ]]; then status_all=1; fi
done
flock -u 9
printf 'Released shared BUILD lock at %s\n' "$(date -u +%FT%TZ)" >>"$out/build-lock.log"
exit "$status_all"
