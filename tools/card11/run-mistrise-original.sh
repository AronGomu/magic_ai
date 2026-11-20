#!/usr/bin/env bash
# Execute the pinned XMage original without adapters or source edits.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
out=$(realpath -m "${1:?provide a fresh output directory}")
common=$(git rev-parse --path-format=absolute --git-common-dir)
deps="$(dirname "$common")/.tmp"
reference="$deps/references/xmage"
test_class=org.mage.test.cards.single.tdm.MistriseVillageTest
test_file="Mage.Tests/src/test/java/${test_class//./\/}.java"
pin=$(python3 -c 'import json; print(json.load(open("data/reference-engines.json"))["xmage"]["revision"])')

mkdir "$out"
scratch=$(mktemp -d "$out/build-XXXXXX")
trap 'rm -rf -- "$scratch"' EXIT
mkdir "$scratch/source" "$scratch/java-home" "$scratch/java-tmp"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export MAVEN_OPTS='-Xmx4g -Djava.awt.headless=true'
export XDG_CACHE_HOME="$scratch/cache" XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data"

printf '%s\n' "$pin" >"$out/revision"
git -C "$reference" archive "$pin" >"$scratch/source.tar"
sha256sum <"$scratch/source.tar" | cut -d ' ' -f 1 >"$out/archive.sha256"
tar -xf "$scratch/source.tar" -C "$scratch/source"
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
git -C "$reference" show "$pin:$test_file" >"$out/MistriseVillageTest.java"
cmp "$out/MistriseVillageTest.java" "$scratch/source/$test_file"

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
java -version >"$out/java.version" 2>&1
"$maven" -version >"$out/maven.version" 2>&1
command=("$maven" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" -pl Mage.Tests -am
    "-Dtest=$test_class" -Dsurefire.failIfNoSpecifiedTests=false -Djava.awt.headless=true
    "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$scratch/java-tmp" test)
printf '%q ' "${command[@]}" >"$out/command.txt"
printf '\n' >>"$out/command.txt"

lock="$common/magic-ai-serial-build.lock"
exec 9>>"$lock"
flock -x 9
printf 'Acquired %s at %s\n' "$lock" "$(date -u +%FT%TZ)" >"$out/build-lock.log"
status=0
(cd "$scratch/source" && "${command[@]}") >"$out/maven.log" 2>&1 || status=$?
flock -u 9
printf 'Released at %s\n' "$(date -u +%FT%TZ)" >>"$out/build-lock.log"
printf '%s\n' "$status" >"$out/exit"

module="$scratch/source/Mage.Tests"
report="$module/target/surefire-reports/TEST-$test_class.xml"
if [[ -f "$report" ]]; then cp "$report" "$out/junit.xml"; fi
find "$module" -name magetest.log -type f -exec cp {} "$out/magetest.log" \;
cmp "$out/MistriseVillageTest.java" "$scratch/source/$test_file"
printf 'Test source equals the pinned Git blob before and after Maven.\n' >"$out/source-check.log"
(( status == 0 )) || exit "$status"
test -s "$out/magetest.log"

python3 - "$out/junit.xml" <<'PY' >"$out/results.json"
import json
import sys
import xml.etree.ElementTree as ET

expected = {
    "testCounter",
    "testCastCounterAfterCastingSpell",
    "testMultipleMistrise",
    "testMultipleMistriseNotConsecutive",
    "testCastingMultipleSpells",
}
suite = ET.parse(sys.argv[1]).getroot()
cases = suite.findall("testcase")
results = {
    case.attrib["name"]: next(
        (element.tag for element in case if element.tag in {"failure", "error", "skipped"}),
        "passed",
    )
    for case in cases
}
print(json.dumps(results, indent=2, sort_keys=True))
assert len(cases) == len(expected) and results == dict.fromkeys(expected, "passed"), results
PY
