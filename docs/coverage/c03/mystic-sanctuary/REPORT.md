# Mystic Sanctuary

Mystic Sanctuary supplies the final controlled definition for one frozen
Izzet Delver variant with a single main-deck copy. From `1de1d411`, selected
definition coverage rises from 105 to 106 of 745 identities. The count of
variants with their full main-deck and sideboard definitions rises from 116
to 117 of 1,595. All 29 frozen variants using Sanctuary have it in the main
deck. One variant uses two copies.
[Identity and roster audit](identity-a01.json)

## Rules and implementation

The controlled registry binds the frozen `Land — Island` to Oracle ID
`17b60106-a4c7-410a-8ac3-ec8e74e29a7c`. The Island subtype supplies its blue
mana ability. Sanctuary remains a nonbasic land and can be found by ordinary
Island searches such as Flooded Strand.
[Frozen Oracle row](../../../../tickets/parallel-implementation/selected/card-17b60106-a4c7-410a-8ac3-ec8e74e29a7c.md) ·
[Controlled land definitions](../../../../crates/mtg-cards/src/graveyard_lands_family.rs)

The shared battlefield-entry planner checks whether the projected entrant
has its printed abilities. It counts the projected controller's other Islands
already on the battlefield, using current control and land subtypes. With
fewer than three, Sanctuary supplies an enter-tapped replacement. Other
replacements can make it enter tapped even when the count is sufficient.
Effects that set its basic land type can remove its printed abilities before
the entry. Entry detection uses the committed tapped status and controller.
[Entry replacements](../../../../crates/mtg-core/src/game/entries/replacements.rs) ·
[Entry triggers](../../../../crates/mtg-core/src/game/entries.rs)

On an untapped entry with its printed trigger, the ability's controller must
choose a target instant or sorcery card in their graveyard as the ability
goes on the stack. If none is legal, the ability is removed. The engine
rechecks the target at resolution. A legal target opens a separate yes-or-no
choice. Accepting moves the same physical card to the top of its owner's
library under a fresh object ID using shared zone routing.
[Targeted trigger scheduling](../../../../crates/mtg-core/src/game/triggers.rs) ·
[Target legality](../../../../crates/mtg-core/src/game.rs) ·
[Resolution](../../../../crates/mtg-core/src/game/resolution.rs) ·
[Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Verification and scope

All 28 shared checkpoint comparisons match the pinned Forge and XMage
releases. The native windows cover two, three and four other Islands, ordinary
land play, Flooded Strand on the opponent's turn, an external tapped replacement,
an empty target set, accept and decline, and a target exiled in response.
Each window runs in both seats. The comparison checks tapped status, target
candidates, announced target, resolution choice, graveyard and exile state,
and the resulting library top. Rust verifies the top with an actual next
draw. Additional Rust fixtures test current control and type changes,
printed ability removal, simultaneous entrants, blue mana, both observers,
bot choices and atomic rejection of illegal or stale submissions.
The Rust Root Maze case uses a test-only definition of its printed
artifact and land entry replacements.
[Shared windows](../../../../fixtures/mystic-sanctuary/windows.json) ·
[Paired Session tests](../../../../crates/mtg-runner/src/session/mystic_sanctuary_tests.rs) ·
[Comparison](comparison.json) ·
[Pinned reference releases](../../../../data/reference-engines.json)

With three other Islands and Root Maze present, Forge and XMage both offer an
ordering choice listing Mystic Sanctuary and Root Maze. Rust applies Root Maze
directly. The adapters select Root Maze when offered. All three engines put
Sanctuary onto the battlefield tapped without a trigger. The ordering choice
remains an R01 decision difference. The source inventory found no
Sanctuary-named original tests in either pinned suite.
[Replacement-order observations](native-replacement-order.json)

Twenty-six Rust Session recordings replay in both seat views across 528
checkpoints. A second run produced identical recordings and projections. The
runner CLI also verified the 12 recordings that use the standard controlled
catalogue. The historical P02B catalogue hashes, 228 frozen source bindings,
94 archived runtime sources and all 846 generated C03 files verified.
[Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

The desktop harness uses an in-memory egui context and app-local AccessKit
actions. It submits a required trigger target before testing both
resolution answers in both seats. All 32 offscreen form tests passed. Tests run
without host display and session endpoints, with the exclusive Git-common
`magic-ai-serial-build.lock`.
[Offscreen forms](../../../../crates/mtg-desktop/tests/decision_forms.rs) ·
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

Formatting, Clippy and 38 Python checks passed. The core, card, policy, replay
and runner unit suites passed. The additional workspace integration sweep
stopped to release the serialized build slot for the requested pinned and
offscreen checks, with 871 completed checks across the workspace run. Its
partial log is in the evidence archive.

Independent C03 review, the remaining upstream applicability review, and
live desktop acceptance remain open. The Rust layer and simultaneous-entry
checks extend beyond the shared native windows. Production admission requires
reviewed deck plans, and A01 campaign acceptance still requires paired
full-roster matches, worker-count parity, and resume equivalence.
[C03 card acceptance](../../../../tickets/parallel-implementation/selected/card-17b60106-a4c7-410a-8ac3-ec8e74e29a7c.md) ·
[A01 campaign acceptance](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce the paired comparison

The native runner uses pinned source archives and offline dependencies from the
main checkout's `.tmp` directory. Set `SANCTUARY_REFERENCE_DEPS` to use a
different dependency location.
[Native runner](../../../../tools/mystic-sanctuary/run-native.sh)

```bash
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/sanctuary.XXXXXX")
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_TARGET_DIR="$run/target" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
SANCTUARY_PROJECTIONS="$run/rust" SANCTUARY_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib mystic_sanctuary
flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-desktop --features gui-tests --test decision_forms mystic_sanctuary
tools/mystic-sanctuary/run-native.sh forge "$run/forge"
tools/mystic-sanctuary/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/mystic-sanctuary/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/mystic-sanctuary/audit.py "$run/identity-a01.json"
```
