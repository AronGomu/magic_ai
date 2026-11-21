# Spell Pierce

Spell Pierce supplies the last definition for one frozen Izzet Delver variant
with one sideboard copy. From `871d34d1`, registry coverage rises from 103 to
104 of 745 selected identities. The count of variants with complete main and
sideboard definitions rises from 114 to 115 of 1,595. Spell Pierce appears in
81 frozen variants. Production admission for the newly complete variant
remains pending. [Oracle and roster audit](identity-a01.json)

## Rules and implementation

The controlled registry binds the frozen blue `{U}` instant under Oracle ID
`d64b0848-0193-4025-ba62-63ecd8fb9f50`. Its target uses the shared
noncreature-spell predicate, which reads the stack object's current types
during announcement, copy retargeting and resolution. Artifact spells and
spells controlled by either player can be legal targets. If its sole target
becomes a creature or leaves the stack, Spell Pierce goes to its owner's
graveyard without a payment choice.
[Frozen identity](../../../../tickets/parallel-implementation/selected/card-d64b0848-0193-4025-ba62-63ecd8fb9f50.md) ·
[Registry](../../../../crates/mtg-cards/src/interaction_family.rs) ·
[Targeting and resolution](../../../../crates/mtg-core/src/game.rs)

The targeted spell's controller receives the optional `{2}` choice through
shared resolution funding. Staged previews leave the game unchanged. In the
paired fixtures, confirming payment taps both chosen Islands and spends two mana.
Declining attempts the normal counter, which sends a real spell to its
owner's graveyard under ordinary zone rules. An uncounterable spell remains
a legal target and its controller can pay. It survives a declined payment.
Spell Pierce introduces no special zone replacement or automatic copy.
[Payment and counter operations](../../../../crates/mtg-core/src/game/resolution.rs) ·
[Pinned rules, CR 118.12a, 605.3a, 608.2b, 701.6 and 707.10c](../../../../data/rules/MagicCompRules-20261106.txt)

## Validation

All 20 paired comparisons against pinned Forge and XMage match Rust. Five
windows ran in both seat orders. They cover paying and declining with two
available mana, declining for Tormod's Crypt, and paying or declining after
Veil of Summer made the target uncounterable. The comparisons capture the
cast target and paid mana, the payer and amount, whether the target survives
the counter, tapped mana sources, and both final life totals and graveyards.
[Shared inputs](../../../../fixtures/spell-pierce/windows.json) ·
[Comparison](comparison.json) ·
[Reference pins](../../../../data/reference-engines.json)

Rust also tested stack type changes in both directions, rejected creature and
ability targets, retargeted a copy to its controller's own spell, and let a
copy fizzle after its target left. Ordinary Session tests checked the bot
casting and paying with two available lands, declining with one, private
hands and payer prompts, and atomic rejection of wrong-seat, stale,
underfunded and duplicate-source submissions. Two runs reproduced all ten
projections and twenty recordings across 208 checkpoints byte-for-byte.
[Session tests](../../../../crates/mtg-runner/src/session/spell_pierce_tests.rs) ·
[Validation receipt](receipt.json)

In-memory egui and AccessKit forms exercised both seat orders, announcement,
staged casting, the two-source funding threshold, confirmation and decline.
The tests created no host window or input and used no host desktop endpoint.
[Decision form test](../../../../crates/mtg-desktop/tests/decision_forms.rs) ·
[Focus policy](../../../TEST_FOCUS_POLICY.md)

The regression suites passed 626 core, registry, policy and replay tests,
202 runner tests, 58 desktop tests, and 50 Python checks. The desktop suite
marks eight subprocess fixtures for execution by their supervisor tests.
The historical P02B catalogue hashes, 228 frozen source inputs, 94 archived
runtime inputs and all 846 generated C03 files verified.
[Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

## Open qualification gates

- Independent C03 review and upstream applicability review remain open. The
  pinned inventory found Spell Pierce in Forge AI deck lists and one XMage
  Oathbreaker fixture, with no directly named card test. The paired adapters
  are authored cases. The Rust-only stack-type fixtures use a synthetic
  continuous effect and lack a pinned native counterpart.
- Live desktop acceptance remains open. The observed form flow used app-local
  AccessKit events on an in-memory surface.
- Production deck admission requires reviewed main-deck and sideboard plans.
  A01 still requires complete full-roster matches with paired seats, worker
  parity, equivalent resume traces, and the R01, R02 and B02 prerequisites.

[C03 acceptance](../../../../tickets/parallel-implementation/selected/card-d64b0848-0193-4025-ba62-63ecd8fb9f50.md) ·
[A01 campaign acceptance](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce the paired comparison

Native builds use isolated source archives and offline dependencies from the
main checkout's `.tmp`, or from `SPELL_PIERCE_REFERENCE_DEPS` when set.
Cargo and native builds use the same Git-common lock.
[Native runner](../../../../tools/spell-pierce/run-native.sh)

```bash
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/spell-pierce.XXXXXX")
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
SPELL_PIERCE_PROJECTIONS="$run/rust" SPELL_PIERCE_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib spell_pierce
tools/spell-pierce/run-native.sh forge "$run/forge"
tools/spell-pierce/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/spell-pierce/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/spell-pierce/audit.py "$run/identity-a01.json"
```
