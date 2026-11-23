#!/usr/bin/env bash
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
engine=${1:?use forge or xmage}
out=$(realpath -m "${2:?provide a fresh evidence directory}")
class=MagicAiAgentNamedSearchTest
case "$engine" in
    xmage)
        module=Mage.Tests
        package=org/mage/test/magicai
        sources=(Mage.Sets/src/mage/cards/{o/OppositionAgent.java,s/SurgicalExtraction.java})
        ;;
    forge)
        module=forge-gui-desktop
        package=forge/ai/simulation
        sources=(forge-gui/res/cardsfolder/{o/opposition_agent.txt,s/surgical_extraction.txt})
        ;;
    *) exit 2 ;;
esac
common=$(git rev-parse --path-format=absolute --git-common-dir)
deps=${MAGIC_AI_REFERENCE_DEPS:-$(dirname "$common")/.tmp}
pin=$(python3 -c 'import json,sys; print(json.load(open("data/reference-engines.json"))[sys.argv[1]]["revision"])' "$engine")
mkdir "$out" "$out/reports"
git rev-parse HEAD >"$out/project.revision"
printf '%s\n' "$pin" >"$out/reference.revision"
cp "tools/opposition-agent/$engine/$class.java" "$out/adapter.java"
sha256sum "$out/adapter.java" >"$out/adapter.sha256"
exec 9>>"$common/magic-ai-serial-build.lock"
flock -x 9
scratch=$(mktemp -d /var/tmp/magic-ai-named-agent.XXXXXX)
cleanup() {
    status=$?
    printf '%s\n' "$status" >"$out/exit"
    rm -rf -- "$scratch"
}
trap cleanup EXIT
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export XDG_RUNTIME_DIR="$scratch/runtime" TMPDIR="$scratch/tmp"
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"
mkdir -m 700 "$XDG_RUNTIME_DIR" "$TMPDIR" "$scratch/source" "$scratch/java-home"
git -C "$deps/references/$engine" archive "$pin" >"$scratch/source.tar"
sha256sum <"$scratch/source.tar" >"$out/archive.sha256"
tar -xf "$scratch/source.tar" -C "$scratch/source"
cp -a --reflink=auto "$deps/m2" "$scratch/m2"
(cd "$scratch/source" && sha256sum "${sources[@]}") >"$out/sources.sha256"
install -D -m 644 "$out/adapter.java" "$scratch/source/$module/src/test/java/$package/$class.java"
status=0
(cd "$scratch/source" &&
    "$deps/toolchains/apache-maven-3.9.11/bin/mvn" -B -ntp -o "-Dmaven.repo.local=$scratch/m2" \
        -pl "$module" -am "-Dtest=$class" -Dsurefire.failIfNoSpecifiedTests=false \
        -Djava.awt.headless=true "-Duser.home=$scratch/java-home" "-Djava.io.tmpdir=$TMPDIR" test
) >"$out/test.log" 2>&1 || status=$?
reports="$scratch/source/$module/target/surefire-reports"
if [[ -d "$reports" ]]; then
    find "$reports" -maxdepth 1 -name "TEST-*$class.xml" -exec cp -t "$out/reports" {} +
fi
(cd "$scratch/source" && sha256sum -c "$out/sources.sha256") >"$out/sources-check.log"
exit "$status"
