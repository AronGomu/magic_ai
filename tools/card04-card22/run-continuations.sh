#!/usr/bin/env bash
set -euo pipefail

if (( $# < 2 )); then
    printf 'Usage: %s FRESH_OUTPUT forge|xmage [forge|xmage]\n' "$0" >&2
    exit 2
fi
cd "$(git rev-parse --show-toplevel)"
shared=$(git rev-parse --path-format=absolute --git-common-dir)
deps="$(dirname "$shared")/.tmp"
output=$(realpath -m "$1")
shift
mkdir "$output"

unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
exec 9>>"$shared/magic-ai-serial-build.lock"
flock -x 9
printf 'Acquired %s at %s\n' "$shared/magic-ai-serial-build.lock" "$(date -u +%FT%TZ)" >"$output/build-lock.log"
probe=0
flock -n "$shared/magic-ai-serial-build.lock" true || probe=$?
printf 'Concurrent acquisition exit %s\n' "$probe" >>"$output/build-lock.log"
test "$probe" -eq 1
java -version >"$output/java-version.txt" 2>&1
maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
"$maven" --version >"$output/maven-version.txt"
cp fixtures/card04-card22/short-and-replaced-draws.json "$output/input.json"
sha256sum "$output/input.json" >"$output/input.sha256"

test_class=MagicAiCantripContinuationsTest
for engine; do
    case "$engine" in
        forge) module=forge-gui-desktop; package=forge.ai.simulation ;;
        xmage) module=Mage.Tests; package=org.mage.test.magicai ;;
        *) printf 'Unknown engine %s\n' "$engine" >&2; exit 2 ;;
    esac
    run="$output/$engine"
    source_tree="$run/source"
    mkdir -p "$source_tree" "$run/traces" "$run/java-home"
    cp -a --reflink=auto "$deps/m2" "$run/m2"
    pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
    printf '%s\n' "$pin" >"$run/revision"
    git -C "$deps/references/$engine" archive --format=tar "$pin" >"$run/source.tar"
    sha256sum "$run/source.tar" >"$run/archive.sha256"
    tar -xf "$run/source.tar" -C "$source_tree"

    adapter="$module/src/test/java/${package//./\/}/$test_class.java"
    helper="$module/src/test/java/magicai/cantrip/CantripFixture.java"
    for target in "$adapter" "$helper"; do
        test ! -e "$source_tree/$target"
        mkdir -p "$(dirname "$source_tree/$target")"
    done
    cp "tools/card04-card22/$engine/$test_class.java" "$source_tree/$adapter"
    cp tools/card04-card22/shared/CantripFixture.java "$source_tree/$helper"
    (cd "$source_tree" && sha256sum "$adapter" "$helper") >"$run/adapters.sha256"

    status=0
    (
        cd "$source_tree"
        "$maven" -B -ntp -o "-Dmaven.repo.local=$run/m2" \
            -pl "$module" -am "-Dtest=$package.$test_class" -Dsurefire.failIfNoSpecifiedTests=false \
            -Djava.awt.headless=true "-Duser.home=$run/java-home" \
            "-Dmagicai.cantrip.input=$output/input.json" "-Dmagicai.cantrip.output=$run/traces" test
    ) >"$run/maven.log" 2>&1 || status=$?
    printf '%s\n' "$status" >"$run/maven.exit"
    report="$source_tree/$module/target/surefire-reports/TEST-$package.$test_class.xml"
    if [[ -f "$report" ]]; then cp "$report" "$run/junit.xml"; fi

    python3 - "$run/source.tar" "$source_tree" >"$run/source-check.json" <<'PY'
import hashlib
import json
from pathlib import Path
import sys
import tarfile

archive, source = map(Path, sys.argv[1:])
changed = []
checked = 0
with tarfile.open(archive) as snapshot:
    for entry in snapshot:
        if entry.isfile():
            checked += 1
            with snapshot.extractfile(entry) as original:
                digest = hashlib.file_digest(original, "sha256").digest()
            try:
                with (source / entry.name).open("rb") as current:
                    current_digest = hashlib.file_digest(current, "sha256").digest()
            except FileNotFoundError:
                current_digest = None
            if current_digest != digest:
                changed.append(entry.name)
print(json.dumps({"files": checked, "changed": changed}, indent=2))
sys.exit(bool(changed))
PY
    (cd "$source_tree" && sha256sum --check "$run/adapters.sha256") >"$run/adapters-check.log"
    if (( status != 0 )); then exit "$status"; fi
    test -f "$run/junit.xml"
done
flock -u 9
printf 'Released at %s\n' "$(date -u +%FT%TZ)" >>"$output/build-lock.log"
