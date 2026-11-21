# Prismari Charm validation

Prismari Charm is registered as a blue and red instant with cost `{U}{R}`
and mana value 2. All three printed modes use the ordinary modal announcement,
payment, and stack paths. Adding the card to the `d7a255fb` base raises
selected definition coverage from 88 to 89 of 745. It appears in 115 frozen
variants, and the closest still lack two definitions. Twenty-three of 1,595
variants have every main-deck and sideboard definition at both checkpoints.
[Frozen card ticket](../../../../tickets/parallel-implementation/selected/card-c3c25a2c-f71c-4cb7-9117-0bcda9248bfd.md) · [Identity and roster audit](identity-a01.json)

## Printed modes

| Clause | Verified implementation |
| --- | --- |
| Choose one | The caster announces one printed mode and only its targets before paying `{U}{R}`. Mode indices follow the frozen paragraph order. The menu requires enough legal targets for a targeted mode. |
| Surveil and draw | The caster privately sees up to two library cards, chooses which to bin, and orders the rest. The draw follows the surveil choice and uses the resulting library. The empty-library case attempts the draw and applies the ordinary loss rule. |
| Damage | Choose one or two distinct creatures, players, planeswalkers, or battles. All still-legal targets receive one damage in the same batch. If all become illegal, the spell leaves the stack without dealing damage. |
| Return to hand | Either player's nonland permanent can qualify. The effect rechecks live types and the announced battlefield identity, then moves it to its owner's hand. A change of control preserves the target identity. |

The card has one normal face and ordinary deck construction limits. Surveil
is the only keyword. The implementation reuses the surveil, draw, damage,
and zone-change handlers. Stack copies retain the selected mode and number of
targets. A copy effect that permits new targets can change any announced
damage target while maintaining distinct targets.

The relevant pinned rules include CR 115.3–4, 115.7d, 117.1a, 120.3–4,
121.1, 400.3, 400.7, 601.2b–h, 608.2b, 700.2, 701.25, 704.5b, and 707.10.
[Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Session and desktop

The authored Session windows run in both caster seats. They check mode and
target availability, payment, private surveil prompts, separate decisions
and observations, atomic rejection, and replay. Additional paired cases
exercise a pooled cast on the opponent's turn, graveyard replacement during
surveil, short and empty libraries, live type changes, owner/controller
separation, protection from blue, and copying the damage and
surveil modes. The generalist bot selects all three modes in staged casts and
keeps a library card available when the surveil mode must draw it.

The desktop test uses app-local AccessKit events to select a mode, check the
announcement controls at the target-count boundary, submit a staged
announcement, and make the private surveil choice. It runs in a fresh egui
harness in memory. Cargo and the reference builds use the Git-common
`magic-ai-serial-build.lock`. Test processes run with host display and
session endpoints unset. The reference adapters use isolated Java homes.
[Session tests](../../../../crates/mtg-runner/src/session/prismari_charm_tests.rs) · [Desktop test](../../../../crates/mtg-desktop/tests/prismari_charm_forms.rs) · [Test focus policy](../../../TEST_FOCUS_POLICY.md)

## Pinned comparisons

Forge and XMage each passed all 12 authored windows in both caster seats
with zero failures or skips. All 48 comparisons match the Rust projections.
They check available modes, target ranges and candidates, announced mode,
targets and mana, remaining targets before resolution, private surveil choices,
and the final life, damage, hand, library size, battlefield, graveyard and stack.
[Shared windows](../../../../fixtures/prismari-charm/windows.json) · [Comparison](comparison.json) · [Reference revisions](../../../../data/reference-engines.json)

| Windows | Comparison scope |
| --- | --- |
| Surveil | Keep one, keep both in reversed order, or put both in the graveyard. The draw follows the chosen order and partition. |
| Damage | Target one player, two players, a player and a creature, or two creatures. Response windows remove one target or every target before resolution. |
| Return to hand | Return the caster's own creature or an opponent's artifact. A response window changes the creature's zone before resolution and leaves the other permanent on the battlefield. |

The initial XMage adapter compile used the wrong collection type for the
pinned top-of-library API. The corrected adapter reads the native ordered
set and delegates surveil moves and drawing to the original engine. The
archive retains the compiler failure and successful reports.

## Original native cases

The pinned test-source inventories found zero direct Prismari Charm cases.
The preserved XMage `SurveilTest` baseline passed seven cases at the same
reference revision. The authored Prismari windows mirror the choice shapes of
Curate's `Surveil2_YardYard`, `Surveil2_YardTop`, and `Surveil2_TopTop_otherorder`.
`Surveil2_TopYard` and `Surveil2_TopTop` remain evidence for the shared partition
and ordering behavior. `SurveilX_one_Yard` and `SurveilX_two_Yard` exercise
Desmond Miles's attack-triggered, variable surveil amount and remain
card-specific upstream evidence.
[Historical surveil baseline](../../../SCENARIOS.md#entry-triggers-and-surveil-recording-schema-22)

## Verification

Two Rust runs produced 24 byte-identical projections and 44 byte-identical
recordings. Each recording deserializes, verifies and replays with both
permitted observations at every checkpoint. The regressions passed 615
core, card, policy and replay tests, 90 runner library tests, 21 routing
tests, and 21 headless desktop form tests. Formatting and workspace Clippy
with warnings denied passed.

The S02 freeze verified, C03 reproduced 846 generated files, and 25
freeze and backlog tests passed. The selected card ticket and A01 generated
block match their base bytes. The two historical A01 gap audits also match
the preserved copies. The live coverage-index test still expects the base
count of 126 source-audited definitions. This branch has 127 and records the
new catalogue hash for parent integration.
[Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

## Qualification still open

- Review the card and its live decision path independently on the integrated
  source. The headless desktop test covers the app's decision forms. A live
  desktop session is a separate acceptance gate.
- Extend pinned comparisons to the Rust-only copy, counter-bearing permanent,
  live type and control, and replacement cases. The broader surveil event and
  additional-look interactions remain shared mechanics work.
- Reconcile the live registry count and hash with the other roster branches.
  Production deck admission and A01 paired full matches, sideboarding,
  worker-count and resume equivalence remain open.

## Reproduce

Use a clean checkout with the pinned Forge and XMage clones, Maven toolchain,
and offline Maven cache under the project root's `.tmp`. Set
`PRISMARI_REFERENCE_DEPS` to use a different dependency directory.

```bash
run=$(mktemp -d /tmp/prismari-charm.XXXXXX)
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
PRISMARI_CHARM_PROJECTIONS="$run/rust" PRISMARI_CHARM_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -p mtg-runner --lib prismari_charm
flock -x "$lock" cargo test --locked --offline -p mtg-desktop --features gui-tests --test prismari_charm_forms
tools/prismari-charm/run-native.sh forge "$run/forge"
tools/prismari-charm/run-native.sh xmage "$run/xmage"
python3 tools/prismari-charm/compare.py fixtures/prismari-charm/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
```
