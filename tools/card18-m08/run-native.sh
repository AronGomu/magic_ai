#!/usr/bin/env bash
set -euo pipefail

variant=pinned
if [[ ${1-} == --corrected ]]; then
    variant=corrected
    shift
fi
if (( $# < 2 )); then
    printf 'Usage: %s [--corrected] FRESH_OUTPUT forge|xmage [forge|xmage]\n' "$0" >&2
    exit 2
fi
for engine in "${@:2}"; do
    case "$engine" in
        forge|xmage) ;;
        *) printf 'Unknown engine %s\n' "$engine" >&2; exit 2 ;;
    esac
done

cd "$(git rev-parse --show-toplevel)"
shared=$(git rev-parse --path-format=absolute --git-common-dir)
deps="$(dirname "$shared")/.tmp"
out=$(realpath -m "$1")
shift
mkdir "$out"
printf '%s\n' "$variant" >"$out/variant"
cp fixtures/card18-m08/setup.json "$out/input.json"
if [[ $variant == corrected ]]; then
    cp fixtures/card04-card22/bauble-after-cantrips.json "$out/ordinary-input.json"
    cp -r fixtures/bauble "$out/bauble-input"
fi
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export MAVEN_OPTS="-Xmx4g -Djava.awt.headless=true"

maven="$deps/toolchains/apache-maven-3.9.11/bin/mvn"
lock="$shared/magic-ai-serial-build.lock"
exec 9>>"$lock"
flock -x 9
probe=0
flock -n "$lock" true || probe=$?
printf 'Lock %s\nConcurrent acquisition exit %s\n' "$lock" "$probe" >"$out/build-lock.log"
test "$probe" -eq 1
java -version >"$out/java-version.txt" 2>&1
"$maven" --version >"$out/maven-version.txt"

test_class=MagicAiBaubleScheduleTest
ordinary_class=MagicAiPrivateLibraryTest
bauble_class=MagicAiBaubleAdapterTest
result=0
for engine; do
    case "$engine" in
        xmage)
            module=Mage.Tests
            package=org.mage.test.magicai
            ordinary_adapter="tools/card04-card22/$ordinary_class.java"
            bauble_source=Mage.Sets/src/mage/cards/m/MishrasBauble.java
            ;;
        forge)
            module=forge-gui-desktop
            package=forge.ai.simulation
            ordinary_adapter="tools/card04-card22/forge/$ordinary_class.java"
            bauble_source=forge-gui/res/cardsfolder/m/mishras_bauble.txt
            ;;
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

    patched_file=
    adapters=("tools/card18-m08/$engine/$test_class.java")
    test_filter="$package.$test_class"
    regressions=()
    if [[ $variant == corrected ]]; then
        patch="$PWD/tools/card18-m08/$engine/next-turn-upkeep.patch"
        GIT_CEILING_DIRECTORIES="$run" git -C "$source" apply --check --whitespace=error-all "$patch"
        GIT_CEILING_DIRECTORIES="$run" git -C "$source" apply --whitespace=error-all "$patch"
        patched_file=$bauble_source
        sha256sum "$patch" >"$run/patch.sha256"
        (cd "$source" && sha256sum "$patched_file") >"$run/patched-source.sha256"

        adapters+=("$ordinary_adapter" "tools/adapters/$engine/$bauble_class.java")
        test_filter+=",$package.$ordinary_class,$package.$bauble_class"
        regressions=(
            -Dmagicai.privateLibrary.throughUpkeep=true
            "-Dmagicai.privateLibrary.input=$out/ordinary-input.json"
            "-Dmagicai.privateLibrary.output=$run/traces"
            "-Dmagicai.scenarios=$out/bauble-input"
            "-Dmagicai.output=$run/bauble-traces"
        )
    fi

    for adapter in "${adapters[@]}"; do
        target="$module/src/test/java/${package//./\/}/${adapter##*/}"
        test ! -e "$source/$target"
        install -D -m 644 "$adapter" "$source/$target"
        (cd "$source" && sha256sum "$target") >>"$run/adapter.sha256"
    done
    status=0
    (
        cd "$source"
        "$maven" -B -ntp -o "-Dmaven.repo.local=$run/m2" -pl "$module" -am \
            "-Dtest=$test_filter" -Dsurefire.failIfNoSpecifiedTests=false \
            -Djava.awt.headless=true "-Duser.home=$run/java-home" \
            "-Dmagicai.bauble.input=$out/input.json" "-Dmagicai.bauble.output=$run/traces" \
            "${regressions[@]}" test
    ) >"$run/maven.log" 2>&1 || status=$?
    printf '%s\n' "$status" >"$run/maven.exit"
    report_dir="$source/$module/target/surefire-reports"
    if [[ $engine == forge && $variant == corrected ]]; then
        # TestNG combines the Surefire report when several classes are selected.
        report_dir="$report_dir/junitreports"
    fi
    report_prefix="$report_dir/TEST-$package"
    report="$report_prefix.$test_class.xml"
    if [[ -f "$report" ]]; then cp "$report" "$run/junit.xml"; fi
    if [[ -n "$patched_file" ]]; then
        for name in "$ordinary_class" "$bauble_class"; do
            report="$report_prefix.$name.xml"
            if [[ -f "$report" ]]; then cp "$report" "$run/$name.xml"; fi
        done
        (cd "$source" && sha256sum --check "$run/patched-source.sha256") >"$run/patched-source-check.log"
    fi

    python3 - "$run/source.tar" "$source" "$patched_file" >"$run/source-check.json" <<'PY'
import hashlib
import json
from pathlib import Path
import sys
import tarfile

archive, tree = map(Path, sys.argv[1:3])
expected_changes = [sys.argv[3]] if sys.argv[3] else []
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
sys.exit(sorted(changed) != expected_changes)
PY
    (cd "$source" && sha256sum --check "$run/adapter.sha256") >"$run/adapter-check.log"
    if (( status == 0 )); then
        test -f "$run/junit.xml"
        for case_name in extra-upkeep skipped-upkeep extra-turn skipped-turn; do
            test -f "$run/traces/$case_name.json"
        done
        if [[ -n "$patched_file" ]]; then
            test -f "$run/$ordinary_class.xml"
            test -f "$run/$bauble_class.xml"
            test -f "$run/traces/keep.json"
            test -f "$run/traces/shuffle.json"
            for input in "$out/bauble-input/"*.json; do
                test -f "$run/bauble-traces/${input##*/}"
            done
        fi
    else
        result=$status
    fi
done
flock -u 9
exit "$result"
