# Brotherhood's End validation

Brotherhood's End supplies the final controlled definition for one frozen
Izzet Delver variant with a single sideboard copy. From `4f667d9b`, the
registry rises from 106 to 107 of 745 selected identities. Variants with
complete main-deck and sideboard definitions rise from 117 to 118 of 1,595.
The frozen pool includes Brotherhood's End in 91 sideboards, 78 with one
copy and 13 with two. [Frozen card ticket](../../../../tickets/parallel-implementation/selected/card-fe7bf8ca-88ae-4c6d-8d71-ef170a87c0d0.md) · [Identity and roster audit](identity-a01.json)

## Printed modes

The single red sorcery face costs `{1}{R}{R}` and has mana value 3. The
caster announces one mode before paying. Both modes are available with an
empty battlefield and take zero targets. Ordinary sorcery timing applies.
The face has no keyword, additional cost, generated object, or deck-limit
exception.

- The damage mode selects current creatures and planeswalkers on both sides
  and deals 3 damage in one batch. A permanent with both types takes damage
  once and receives both results. The usual prevention, loyalty counters,
  lethal damage, and death triggers apply.
- The destruction mode uses the shared Meltdown selector and destruction
  event. It selects current artifacts with mana value at most 3 across
  both sides. It applies indestructible, regeneration and zone replacements
  through the existing destruction handler.

Applicable pinned rules include CR 115.1a, 120.3c and 120.3e, 120.4,
202.3a and 202.3e, 307.1, 601.2b and 601.2f–h, 608.2f and 608.2h,
614.1a, 700.2a and 700.2c, 701.7, 704.5g and 704.5i, and 707.10.
[Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Session and pinned comparisons

The prepared boards exercise ordinary Session queries and submissions in
both caster seats. Tests check that two Mountains and an Island fund the
staged cast, that pooled mana can fund either mode, and that the generalist
bot chooses both modes with staged funding. Illegal modes, targets,
payments, timing, stale revisions and hidden object queries are rejected
atomically. The Rust-only windows also animate a planeswalker in response,
verify an unrelated battle retains its defense, add and remove artifact type,
copy a mana-value-4 artifact with a mana-value-0 permanent, and destroy an
artifact token. [Session tests](../../../../crates/mtg-runner/src/session/brotherhoods_end_tests.rs)

| Paired window | Checked state |
| --- | --- |
| Mixed damage | Jace dies at zero loyalty. Chandra keeps one loyalty. Craw Wurm and indestructible Darksteel Myr keep 3 damage. Hexproof Invisible Stalker dies. Protection from red saves Burrenton Forge-Tender. Torpor Orb and player life are unaffected. |
| Simultaneous damage | Both Grizzly Bears and Zulaport Cutthroat die together. Two Zulaport triggers wait on the stack before resolving to life totals of 18–22. |
| Twincast | The opponent's copy retains the damage mode. Its resolution marks the Wurm and Myr and removes three loyalty from Chandra before the original resolves. |
| Mixed artifacts | Artifacts with mana values 0, 2 and 3 are destroyed on both sides. Guardian Automaton at 4, indestructible Darksteel Myr at 3, and nonartifacts remain. |
| Artifact replacement | Rest in Peace replaces the graveyard moves of both artifacts and the resolving spell. |
| Empty boards | Both modes can be announced and resolve with life and the battlefield unchanged. |

Forge and XMage each passed 14 paired runs with zero failures or skips.
All 28 shared projections match Rust on available modes, target counts,
announced mode, paid mana, stack size, zones, battlefield mana values,
loyalty, damage and life. The pinned test-source inventory found zero
Brotherhood's End mentions in either original suite. The first XMage
projection inspected a printed ability copy carrying a default mode
selection. The corrected adapter records available modes from the actual
casting chooser. All other checkpoints matched on the first run.
[Paired inputs](../../../../fixtures/brotherhoods-end/windows.json) · [Comparison](comparison.json) · [Reference pins](../../../../data/reference-engines.json)

## Replay and preservation

Two Rust runs produced 14 byte-identical projections and 30 byte-identical
recordings. Session verified both permitted observations at all 192
checkpoints and replay rejected a changed mode. The standalone runner
verified all 20 recordings made with the stock registry.

The S02 freeze verified, 846 C03 files reproduced exactly, and 94 archived
runtime sources matched their recorded hashes. Both historical A01 gap
audits, the generated A01 block, and the generated card owner verified
against their original bytes. The 29 Python checks passed.

Formatting and workspace Clippy with warnings denied passed. The 627 core,
card, policy and replay tests, 162 runner library tests, six modal regression
tests, and 34 offscreen form tests passed. The optional full-workspace
sweep recorded 551 passes, including the headless B01 worker case, before
stopping during a later desktop integration target.
[Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

## Qualification

Independent whole-card and mechanic review, broader upstream applicability
review, and a live P03 session remain open. The live-type, copied mana-value,
and bot windows have Rust evidence. The frozen variant still requires
production deck and sideboard admission. A01 still requires paired full
matches, sideboarding, worker-count parity, and resumed campaign equivalence.
[A01 acceptance](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

The runs use in-process Session input and app-local AccessKit events in an
in-memory desktop harness. Test processes run without host display or
session endpoints. The native builds use isolated Java homes and pinned
source archives. All Cargo and native commands serialize through the same
Git-common lock. [Test focus policy](../../../TEST_FOCUS_POLICY.md)

The native runner uses offline dependencies from the main checkout's
`.tmp`. Set `BROTHERHOODS_END_REFERENCE_DEPS` to override their location.

```bash
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/brotherhoods-end.XXXXXX")
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_TARGET_DIR="$run/target" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
BROTHERHOODS_END_PROJECTIONS="$run/rust" BROTHERHOODS_END_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -j 3 -p mtg-runner --lib brotherhoods_end
flock -x "$lock" cargo test --locked --offline -j 3 -p mtg-desktop --features gui-tests --test decision_forms
tools/brotherhoods-end/run-native.sh forge "$run/forge"
tools/brotherhoods-end/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/brotherhoods-end/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/brotherhoods-end/audit.py "$run/identity-a01.json"
```
