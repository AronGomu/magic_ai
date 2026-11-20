#!/usr/bin/env bash
set -euo pipefail

if (( $# < 2 )); then
    printf 'Usage: %s FRESH_OUTPUT forge|xmage [forge|xmage]\n' "$0" >&2
    exit 2
fi
cd "$(git rev-parse --show-toplevel)"
shared=$(git rev-parse --path-format=absolute --git-common-dir)
deps="$(dirname "$shared")/.tmp"
out=$(realpath -m "$1")
shift
mkdir "$out"
cp fixtures/card04-card22/bauble-after-cantrips.json "$out/input.json"
sha256sum "$out/input.json" >"$out/input.sha256"

unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
lock="$shared/magic-ai-serial-build.lock"
exec 9>>"$lock"
flock -x 9
printf 'Acquired %s at %s\n' "$lock" "$(date -u +%FT%TZ)" >"$out/build-lock.log"
probe=0
flock -n "$lock" true || probe=$?
printf 'Concurrent acquisition exit %s\n' "$probe" >>"$out/build-lock.log"
test "$probe" -eq 1
java -version >"$out/java-version.txt" 2>&1
"$maven" --version >"$out/maven-version.txt"

test_class=MagicAiPrivateLibraryTest
result=0
for engine; do
    case "$engine" in
        xmage) module=Mage.Tests; package=org.mage.test.magicai; adapter="tools/card04-card22/$test_class.java" ;;
        forge) module=forge-gui-desktop; package=forge.ai.simulation; adapter="tools/card04-card22/forge/$test_class.java" ;;
        *) printf 'Unknown engine %s\n' "$engine" >&2; exit 2 ;;
    esac
    run="$out/$engine"
    source="$run/source"
    mkdir -p "$source" "$run/traces" "$run/java-home"
    cp -a --reflink=auto "$deps/m2" "$run/m2"
    pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
    printf '%s\n' "$pin" >"$run/revision"
    git -C "$deps/references/$engine" archive "$pin" >"$run/source.tar"
    sha256sum "$run/source.tar" >"$run/archive.sha256"
    tar -xf "$run/source.tar" -C "$source"

    target="$module/src/test/java/${package//./\/}/$test_class.java"
    test ! -e "$source/$target"
    install -D -m 644 "$adapter" "$source/$target"
    (cd "$source" && sha256sum "$target") >"$run/adapter.sha256"
    status=0
    (
        cd "$source"
        "$maven" -B -ntp -o "-Dmaven.repo.local=$run/m2" -pl "$module" -am \
            "-Dtest=$package.$test_class" -Dsurefire.failIfNoSpecifiedTests=false \
            -Djava.awt.headless=true "-Duser.home=$run/java-home" \
            -Dmagicai.privateLibrary.throughUpkeep=true \
            "-Dmagicai.privateLibrary.input=$out/input.json" \
            "-Dmagicai.privateLibrary.output=$run/traces" test
    ) >"$run/maven.log" 2>&1 || status=$?
    printf '%s\n' "$status" >"$run/maven.exit"
    report="$source/$module/target/surefire-reports/TEST-$package.$test_class.xml"
    if [[ -f "$report" ]]; then cp "$report" "$run/junit.xml"; fi

    python3 - "$run/source.tar" "$source" >"$run/source-check.json" <<'PY'
import hashlib
import json
from pathlib import Path
import sys
import tarfile

archive, tree = map(Path, sys.argv[1:])
changed = []
count = 0
with tarfile.open(archive) as snapshot:
    for member in snapshot:
        if not member.isfile():
            continue
        count += 1
        path = tree / member.name
        with snapshot.extractfile(member) as archived:
            expected = hashlib.file_digest(archived, "sha256").digest()
        if not path.is_file():
            changed.append(member.name)
            continue
        with path.open("rb") as current:
            if hashlib.file_digest(current, "sha256").digest() != expected:
                changed.append(member.name)
print(json.dumps({"files": count, "changed": changed}, indent=2))
sys.exit(bool(changed))
PY
    (cd "$source" && sha256sum --check "$run/adapter.sha256") >"$run/adapter-check.log"
    if (( status == 0 )); then
        test -f "$run/junit.xml"
        test -f "$run/traces/keep.json"
        test -f "$run/traces/shuffle.json"
    else
        result=$status
    fi
done
flock -u 9
printf 'Released at %s\n' "$(date -u +%FT%TZ)" >>"$out/build-lock.log"
exit "$result"
