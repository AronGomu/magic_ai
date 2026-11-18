#!/usr/bin/env bash
# Use a clean pinned archive and isolated Maven cache, home, and traces.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
shared=$(git rev-parse --path-format=absolute --git-common-dir)
deps="$(dirname "$shared")/.tmp"
out=$(realpath -m "${1:?provide a fresh output directory}")
mkdir "$out" "$out/traces"
exec 9>>"$shared/magic-ai-serial-build.lock"
flock -x 9
if flock -n "$shared/magic-ai-serial-build.lock" true; then
    echo "Shared BUILD lock is not exclusive" >&2
    exit 1
fi
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
pin=$(python3 -c 'import json; print(json.load(open("data/reference-engines.json"))["xmage"]["revision"])')
printf '%s\n' "$pin" >"$out/revision"
mkdir "$out/source" "$out/java-home"
git -C "$deps/references/xmage" archive "$pin" >"$out/source.tar"
sha256sum "$out/source.tar" >"$out/archive.sha256"
tar -xf "$out/source.tar" -C "$out/source"
cp -a --reflink=auto "$deps/m2" "$out/m2"
cp fixtures/card08-card18/interaction.json "$out/input.json"
adapter=MagicAiChannelerBaubleTest
package=org.mage.test.magicai
original=org.mage.test.cards.abilities.keywords.DeliriumTest
testdir="$out/source/Mage.Tests/src/test/java/${package//./\/}"
mkdir -p "$testdir"
test ! -e "$testdir/$adapter.java"
cp "tools/card08-card18/$adapter.java" "$testdir/"
sha256sum "$out/input.json" "$testdir/$adapter.java" >"$out/inputs.sha256"
status=0
(
    cd "$out/source"
    "$deps/toolchains/apache-maven-3.9.11/bin/mvn" -B -ntp -o "-Dmaven.repo.local=$out/m2" \
        -pl Mage.Tests -am "-Dtest=$package.$adapter,$original" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$out/java-home" \
        "-Dmagicai.channeler.bauble.input=$out/input.json" \
        "-Dmagicai.channeler.bauble.output=$out/traces" test
) >"$out/maven.log" 2>&1 || status=$?
python3 - "$out/source.tar" "$out/source" >"$out/source-check.log" <<'PYVERIFY'
import hashlib
from pathlib import Path
import sys
import tarfile

root = Path(sys.argv[2])
with tarfile.open(sys.argv[1]) as archive:
    count = 0
    for member in archive:
        if not member.isfile():
            continue
        with archive.extractfile(member) as expected, (root / member.name).open("rb") as actual:
            if hashlib.file_digest(expected, "sha256").digest() != hashlib.file_digest(actual, "sha256").digest():
                raise SystemExit(f"Changed upstream file: {member.name}")
        count += 1
print(f"{count} archived regular files match")
PYVERIFY
report="$out/source/Mage.Tests/target/surefire-reports/TEST-$package.$adapter.xml"
if [[ -f "$report" ]]; then
    cp "$report" "$out/test-results.xml"
fi
if (( status != 0 )); then exit "$status"; fi
test -f "$out/test-results.xml"
cp "$out/source/Mage.Tests/target/surefire-reports/TEST-$original.xml" "$out/delirium-original-results.xml"
