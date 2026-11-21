# Into the Flood Maw

Into the Flood Maw supplies the final controlled definition for one frozen
Izzet Delver variant with a sideboard copy. From `50309586`, registry coverage
rises from 104 to 105 of 745 selected identities. The count of variants with
complete main and sideboard definitions rises from 115 to 116 of 1,595.
Fifteen frozen variants use the spell, all in their sideboards. Production
admission remains pending.
[Identity and roster audit](identity-a01.json)

## Rules and implementation

The registry binds the frozen blue `{U}` instant under Oracle ID
`8cb36a67-9206-4665-a03f-64f52ba559c4`. Its generated Fish dependency is
`bdb03306-355c-41e5-96bc-f60483e59b2a`. The latter is printed as Fish in the
frozen token record. The rules name the in-game object Fish Token and its
creature subtype is Fish. It is a nonplayable definition.
The ticket-local audit binds the complete CR 702.174 section alongside the
frozen keyword row.
[Frozen spell](../../../../tickets/parallel-implementation/selected/card-8cb36a67-9206-4665-a03f-64f52ba559c4.md) ·
[Frozen token](../../../../tickets/parallel-implementation/selected/object-bdb03306-355c-41e5-96bc-f60483e59b2a.md) ·
[Controlled definitions](../../../../crates/mtg-cards/src/interaction_family.rs)

The caster chooses whether to promise the other seat a tapped Fish before
selecting a target. Declining restricts the target to an opposing creature.
Promising changes the target to an opposing nonland permanent. Both branches pay
the same printed blue mana cost through the shared casting workflow. Current
types, control and targeting restrictions govern announcement, copy
retargeting and the start of resolution. A creature land can be targeted only
when declining. The promise is public after casting and its recipient is a cost
choice. A stack copy inherits the recipient, while a copy of the card being
cast makes a fresh choice.
[Casting](../../../../crates/mtg-core/src/game/casting.rs) ·
[Targeting and resolution](../../../../crates/mtg-core/src/game.rs)

If the spell resolves with its gift promised, the recipient creates a tapped
1/1 blue Fish creature token before the return instruction. It uses shared
creation replacements and battlefield entry. The return uses the target's
owner and gives the object a fresh identity in hand. A countered spell or a
spell whose target is illegal at resolution creates no Fish. The controlled
implementation covers the printed instant and its tapped-token gift. Other
Gift payloads, permanent Gift triggers, and abilities that trigger when a
player gives a gift are separate mechanics.
[Pinned CR 111.2, 111.4, 601.2b–c, 608.2b, 702.174 and 707.10](../../../../data/rules/MagicCompRules-20261106.txt) ·
[Token entry](../../../../crates/mtg-core/src/game/entries.rs)

## Validation

All 24 comparisons against pinned Forge and XMage match Rust. The six shared
windows run in both seats and exercise declining for a creature, promising for an
artifact or creature, and making a Fish before returning Essence Warden.
Essence Warden observes the entry, waits until the spell finishes, then gains
its controller 1 life. A response that removes the target and a response that
counters the spell each prevent token creation. The comparison captures the
announced target, the gift choice and recipient, paid mana, token
characteristics, the target's destination and final life and graveyard
state in both seat orders. The pinned inventory includes XMage's keyword-level
`GiftTest`. All 16 of its original tests passed. Its other Gift payloads, permanent
triggers, convoke and rollback cases have their own applicability scope. The
Flood Maw comparisons use authored cases on the original engine card scripts.
[Shared input](../../../../fixtures/into-the-flood-maw/windows.json) ·
[Comparison](comparison.json) ·
[Reference pins](../../../../data/reference-engines.json)

Rust Session tests also cover the bot's ordinary staged announcement and
funding in both seats, private hands, and atomic rejection of stale, wrong-seat,
invalid-target, invalid-recipient and unfunded submissions. Additional paired
fixtures cover creature-land type changes, control changes and owner's hand,
recipient-owned token replacements, token cessation, copies with a new
controller and free casting of a card copy. A repeat produced byte-identical
projections and 28 recordings across 192 checkpoints. Replay verifies the
public announcement and both seat observations at each checkpoint. The CLI
also verified 16 recordings that use the standard controlled catalogue.
[Session tests](../../../../crates/mtg-runner/src/session/into_the_flood_maw_tests.rs)

The desktop form test uses an in-memory egui context and app-local AccessKit
actions in both seat orders. It selects Gift before choosing the target, clears
a previous target when changing the Gift choice, stages an Island and confirms
payment. All test processes use no host desktop endpoints. Native reference
tests run in headless JVMs with isolated homes. All native builds use the
exclusive Git-common `magic-ai-serial-build.lock`.
[Decision form test](../../../../crates/mtg-desktop/tests/decision_forms.rs) ·
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

Formatting and Clippy passed, along with 626 core, registry, policy and
replay tests, 211 runner tests, 59 desktop tests and 38 Python checks.
The desktop runner lists eight subprocess fixtures as ignored in direct
execution. The historical P02B catalogue hashes, 228 frozen source bindings,
94 archived runtime inputs and all 846 generated C03 files verified.
[Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

## Open qualification gates

Independent C03 review and full upstream applicability review remain open.
The authored Rust control, type-change, token replacement and copy fixtures
have no paired native case in this receipt. Live desktop acceptance also
remains open.

Production deck admission needs reviewed main-deck and sideboard plans.
A01 still needs full-roster matches with paired seats, worker-count parity,
equivalent resume traces and the R01, R02 and B02 prerequisites.
[C03 card acceptance](../../../../tickets/parallel-implementation/selected/card-8cb36a67-9206-4665-a03f-64f52ba559c4.md) ·
[A01 campaign acceptance](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce the paired comparison

Native builds use isolated source archives and offline dependencies from
the main checkout's `.tmp` or `FLOOD_MAW_REFERENCE_DEPS`. Run from the
repository root.
[Native runner](../../../../tools/into-the-flood-maw/run-native.sh)

```bash
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/flood-maw.XXXXXX")
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
FLOOD_MAW_PROJECTIONS="$run/rust" FLOOD_MAW_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib into_the_flood_maw
flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-desktop --features gui-tests --test decision_forms flood_maw
tools/into-the-flood-maw/run-native.sh forge "$run/forge"
tools/into-the-flood-maw/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/into-the-flood-maw/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/into-the-flood-maw/audit.py "$run/identity-a01.json"
```
