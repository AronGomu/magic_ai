#!/usr/bin/env bash
set -euo pipefail

if (( $# != 2 )); then
    printf 'Usage: %s FRESH_OUTPUT xmage|forge\n' "$0" >&2
    exit 2
fi
case "$2" in
    xmage)
        module=Mage.Tests
        selection='MiracleTest#testMiracleWillWorkFromHand,GiftTest#testLongRiversPull,EyeOfOjerTaqTest#testEyeOfOjerTaq'
        ;;
    forge)
        module=forge-gui-desktop
        selection='FlatMonteCarloComboTest#cantripsAreToldApartFromLootingAndOtherSpells,FlatMonteCarloStrategyTest#drawSpellIsPreferredOverPassingWithManaToSpare+drawsIntoTheCounterspellInResponseToAThreat,FlatMonteCarloEnhancementTest#testHoldKindIsDecidedByWhatTheCardDoesNotByItsName'
        ;;
    *)
        printf 'Unknown engine %s\n' "$2" >&2
        exit 2
        ;;
esac

cd "$(git rev-parse --show-toplevel)"
shared=$(git rev-parse --path-format=absolute --git-common-dir)
deps="$(dirname "$shared")/.tmp"
out=$(realpath -m "$1")
engine=$2
mkdir "$out"
mkdir "$out/source" "$out/java-home" "$out/reports"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
printf '%s\n' "$pin" >"$out/revision"
git -C "$deps/references/$engine" archive "$pin" >"$out/source.tar"
sha256sum "$out/source.tar" >"$out/archive.sha256"
tar -xf "$out/source.tar" -C "$out/source"
cp -a --reflink=auto "$deps/m2" "$out/m2"
java -version >"$out/java-version.txt" 2>&1
"$maven" --version >"$out/maven-version.txt"

command=("$maven" -B -ntp -o "-Dmaven.repo.local=$out/m2" -pl "$module" -am
    "-Dtest=$selection" -Dsurefire.failIfNoSpecifiedTests=false -Djava.awt.headless=true
    "-Duser.home=$out/java-home" test)
printf '%q ' "${command[@]}" >"$out/command.txt"
printf '\n' >>"$out/command.txt"
lock="$shared/magic-ai-serial-build.lock"
exec 9>>"$lock"
flock -x 9
printf 'Acquired %s at %s\n' "$lock" "$(date -u +%FT%TZ)" >"$out/build-lock.log"
probe=0
flock -n "$lock" true || probe=$?
printf 'Concurrent acquisition exit %s\n' "$probe" >>"$out/build-lock.log"
test "$probe" -eq 1
status=0
(cd "$out/source" && "${command[@]}") >"$out/maven.log" 2>&1 || status=$?
printf '%s\n' "$status" >"$out/maven.exit"
flock -u 9
printf 'Released at %s\n' "$(date -u +%FT%TZ)" >>"$out/build-lock.log"

shopt -s nullglob
for report in "$out/source/$module/target/surefire-reports"/TEST-*.xml; do
    cp "$report" "$out/reports/"
done
python3 - "$out/source.tar" "$out/source" >"$out/source-check.json" <<'PY'
import hashlib
import json
from pathlib import Path
import sys
import tarfile

archive, tree = map(Path, sys.argv[1:])
changed = []
count = 0
with tarfile.open(archive) as snapshot:
    for entry in snapshot:
        if not entry.isfile():
            continue
        count += 1
        path = tree / entry.name
        with snapshot.extractfile(entry) as archived:
            expected = hashlib.file_digest(archived, "sha256").digest()
        if path.is_symlink() or not path.is_file():
            changed.append(entry.name)
            continue
        with path.open("rb") as current:
            if hashlib.file_digest(current, "sha256").digest() != expected:
                changed.append(entry.name)
print(json.dumps({"files": count, "changed": changed}, indent=2))
sys.exit(bool(changed))
PY
report_status=0
python3 - "$out/reports" "$selection" >"$out/results.json" <<'PY' || report_status=$?
import json
from pathlib import Path
import sys
import xml.etree.ElementTree as ET

reports, selection = sys.argv[1:]
expected = set()
for selected in selection.split(","):
    cls, methods = selected.split("#")
    expected.update((cls, method) for method in methods.split("+"))
results = []
for report in sorted(Path(reports).glob("TEST-*.xml")):
    for case in ET.parse(report).getroot().iter("testcase"):
        result = next(
            (tag for tag in ("failure", "error", "skipped") if case.find(tag) is not None),
            "passed",
        )
        results.append({
            "class": case.get("classname"),
            "method": case.get("name"),
            "result": result,
            "report": report.name,
        })
print(json.dumps(results, indent=2))
actual = {(case["class"].split(".")[-1], case["method"]) for case in results}
sys.exit(actual != expected or len(results) != len(expected)
         or any(case["result"] != "passed" for case in results))
PY
if (( status == 0 )); then status=$report_status; fi
exit "$status"
