#!/usr/bin/env bash
set -euo pipefail
root=$(git rev-parse --show-toplevel)
cd "$root"
shared=$(git rev-parse --path-format=absolute --git-common-dir)
local_root=$(dirname "$shared")
deps="$local_root/.tmp"
pin=$(jq -er .forge.revision data/reference-engines.json)
ref="$deps/references/forge"
module=forge-gui-desktop
package=forge.ai.simulation
probe_dir="$root/tools/f01-probes/forge"
baseline=MagicAiF01AllocationBoundaryTest
validated=MagicAiF01ValidatedAllocationTest
out=$(mktemp -d "$local_root/artifacts/f01-validated-allocation-XXXXXX")
echo "$out"

exec 9>>"$shared/magic-ai-serial-build.lock"
flock -x 9
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"

scratch=$(mktemp -d "$out/build-XXXXXX")
trap 'rm -rf -- "$scratch"' EXIT
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
for attempt in pinned patched; do
    source_tree="$scratch/$attempt"
    mkdir -p "$source_tree" "$scratch/$attempt-home"
    git -C "$ref" archive "$pin" | tar -x -C "$source_tree"
    if [[ "$attempt" == patched ]]; then
        name=$validated
        git -C "$source_tree" apply --check "$probe_dir/native-attacker-damage-split.patch"
        git -C "$source_tree" apply "$probe_dir/native-attacker-damage-split.patch"
    else
        name=$baseline
    fi
    cp "$probe_dir/$name.java" "$source_tree/$module/src/test/java/${package//./\/}/"
    (
        cd "$source_tree"
        "$deps/toolchains/apache-maven-3.9.11/bin/mvn" -B -ntp -o -Dmaven.repo.local="$scratch/m2" \
            -pl "$module" -am -Dtest="$package.$name" -Dsurefire.failIfNoSpecifiedTests=false \
            -Djava.awt.headless=true -Duser.home="$scratch/$attempt-home" test
    ) >"$out/$attempt.log" 2>&1
    cp "$source_tree/$module/target/surefire-reports/TEST-$package.$name.xml" "$out/$attempt.xml"
done
python3 - "$out" <<'PY'
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

output = Path(sys.argv[1])
for attempt, expected in (("pinned", 3), ("patched", 6)):
    suite = ET.parse(output / f"{attempt}.xml").getroot()
    counts = [int(suite.attrib[key]) for key in ("tests", "failures", "errors", "skipped")]
    if counts != [expected, 0, 0, 0]:
        raise SystemExit(f"{attempt}: unexpected Surefire counts {counts}")
    print(f"{attempt}: {expected} native checks passed")
PY
