#!/usr/bin/env bash
set -euo pipefail
root=$(git rev-parse --show-toplevel)
cd "$root"
shared=$(git rev-parse --path-format=absolute --git-common-dir)
local_root=$(dirname "$shared")
deps="$local_root/.tmp"
baseline=${1:-"$local_root/artifacts/f01-ea233dec/measurement"}
baseline=$(realpath "$baseline")
out=$(mktemp -d "$local_root/artifacts/f01-cross-engine-XXXXXX")
echo "$out"

exec 9>>"$shared/magic-ai-serial-build.lock"
flock -x 9
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
scratch=$(mktemp -d "$out/build-XXXXXX")
trap 'rm -rf -- "$scratch"' EXIT
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
for engine in forge xmage; do
    if [[ "$engine" == forge ]]; then
        module=forge-gui-desktop
        package=forge.ai.simulation
    else
        module=Mage.Tests
        package=org.mage.test.magicai
    fi
    ref="$deps/references/$engine"
    pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
    test "$(git -C "$ref" rev-parse HEAD)" = "$pin"
    source_tree="$scratch/$engine"
    mkdir "$source_tree"
    git clone --quiet --local --no-checkout "$ref" "$source_tree"
    git -C "$source_tree" checkout --quiet --detach "$pin"
    name=MagicAiF01CombatBoundaryTest
    target="$source_tree/$module/src/test/java/${package//./\/}/$name.java"
    report="$source_tree/$module/target/surefire-reports/TEST-$package.$name.xml"
    test ! -e "$target"
    mkdir -p "$(dirname "$target")"
    cp "$root/tools/f01-probes/$engine/$name.java" "$target"
    (
        cd "$source_tree"
        "$deps/toolchains/apache-maven-3.9.11/bin/mvn" -B -ntp -o -Dmaven.repo.local="$scratch/m2" \
            -pl "$module" -am -Dtest="$package.$name" -Dsurefire.failIfNoSpecifiedTests=false \
            -Djava.awt.headless=true -Duser.home="$out/$engine-home" test >"$out/$engine.log" 2>&1
    )
    cp "$report" "$out/$engine.xml"
done
cmp "$baseline/receipt.json" docs/f01/measurement-receipt.json
python3 tools/run_complete_profile.py --verify --output "$baseline" | tee "$out/rust-audit.log"
python3 - "$baseline" "$out" <<'PYTHON' | tee "$out/boundary.log"
import json
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

baseline, output = map(Path, sys.argv[1:])
for engine in ("forge", "xmage"):
    suite = ET.parse(output / f"{engine}.xml").getroot()
    assert [int(suite.attrib[key]) for key in ("tests", "failures", "errors", "skipped")] == [1, 0, 0, 0]
    print(f"{engine}: 1 native boundary check passed")

record = json.loads((baseline / "process-0/game-0.json").read_bytes())
assignment = [{"source": 137, "damage": [{"recipient": {"Player": "Two"}, "amount": 3}]}]
assert record["case"]["decisions"][58:60] == [
    {"actor": "One", "action": {"AssignCombatDamage": {"assignments": assignment}}},
    {"actor": "Two", "action": {"AssignCombatDamage": {"assignments": []}}},
]
before, pending, applied = record["checkpoints"][58:61]
assert pending["turn_prompt"] == {"CombatDamage": {"actor": "Two", "sources": []}}
for checkpoint, life, queued in (
    (before, [17, 19], []),
    (pending, [17, 19], assignment),
    (applied, [17, 16], []),
):
    for observation in checkpoint["observations"]:
        assert observation["state"]["life"] == life
        assert observation["turn"]["combat"]["pending_damage"] == queued
print("Rust: decision 58 queues 3 damage; decision 59 accepts an empty opposing assignment and applies it")
PYTHON
flock -u 9
flock -n "$shared/magic-ai-serial-build.lock" true
