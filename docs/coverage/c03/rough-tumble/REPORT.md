# Rough // Tumble

Rough // Tumble adds one playable definition to the controlled registry at
`44f8a100`. The A01 source audit rises from 90 to 91 of 745 selected
identities. The card appears in 63 frozen sideboards. Fifteen of those
variants have one other definition gap. The count of variants with complete
main-deck and sideboard definitions stays at 23 of 1,595.
[Frozen identity and A01 audit](identity-a01.json) · [C03 card ticket](../../../../tickets/parallel-implementation/selected/card-5e2bf834-7f92-4da5-beac-0dad817dc233.md)

## Frozen definition and casting

| Half | Mana cost and type | Frozen Oracle text |
| --- | --- | --- |
| Rough | `{1}{R}`, sorcery | Rough deals 2 damage to each creature without flying. |
| Tumble | `{5}{R}`, sorcery | Tumble deals 6 damage to each creature with flying. |

The hand, library, graveyard and exile contain one red sorcery card with both
names and mana value 8. Name choices use either individual name. The
announcement offers one half before funding, and the stack carries only the
selected name, characteristics and mana value of 2 or 6. A physical card
leaving the stack regains the combined characteristics on a fresh object.
The two half definitions are reserved for the stack. The card has an
ordinary deck limit.
[Oracle faces and paragraph IDs](identity-a01.json) · [Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

CR 117.1a, 201.2a, 202.3d, 400.7, 601.2, and 709.2–4 cover timing,
names, mana value, announcement, and zone changes. CR 120.4 and 120.6,
608.2c, 608.2h, 608.2n, 702.9, and 704.3 cover the untargeted damage
batch, current flying status, and subsequent state-based actions.
CR 707.10, 707.12 and 709.3c distinguish copying a spell on the stack
from making a new half choice when casting a copy of the card.
[Split casting and characteristic binding](../../../../crates/mtg-core/src/game/split.rs) · [Damage resolution](../../../../crates/mtg-core/src/game/resolution.rs)

## Paired-seat checks

| Window | Compared checkpoints |
| --- | --- |
| Rough | One card in hand at mana value 8. Pay two mana and announce Rough, mana value 2. Eligible creatures on both sides take damage. A hexproof creature dies, protection from red prevents damage, flying creatures are skipped, and a reach creature takes damage. |
| Tumble | Pay six mana and announce Tumble, mana value 6. Flyers on both sides die or retain marked damage. Ground creatures and the reach creature are untouched. |
| Flying gained | Jump gives a ground creature flying while Rough is on the stack. Rough skips it and still damages the other eligible creatures. |
| Flying lost | Ovinize removes flying while Tumble is on the stack. Tumble skips that creature and still damages the remaining flyer. |
| Simultaneous deaths | Rough kills three creatures in one batch. Zulaport Cutthroat sees itself and the other creature its controller lost. Both triggers appear before either life change. |
| Counter | Counterspell removes Tumble before its effect. The combined card returns to its owner's graveyard at mana value 8. |
| No matching creatures | Tumble resolves without a target or a matching creature. Rest in Peace sends the combined card to exile at mana value 8. |

Pinned Forge and XMage each agree with Rust in all 14 seat projections,
for 28 agreements. The adapters obtain hand and stack characteristics,
payment, damage and departure from the native engines. Forge uses its
phase setup hooks and native cast and resolution routines. XMage uses
the scripted priority API. Neither upstream inventory contains a direct
Rough // Tumble rules test. The XMage inventory has a deck-list reference.
[Shared windows](../../../../fixtures/rough-tumble/windows.json) · [Comparison](comparison.json) · [Reference engine pins](../../../../data/reference-engines.json)

XMage also passes five unchanged upstream cases. These are
`SplitCardCmcTest` in hand and on stack, the Soulfire Grand Master
return-to-hand case in `SplitCardsTest`, and the left and right
half cost-reduction cases in `CastSplitCardsWithCostModificationTest`.
They supply reference evidence for adjacent split-card rules. The Rust
windows exercise the same characteristic boundaries, a half-specific name
tax, and departure to graveyard or exile. Soulfire Grand Master's lifelink
and return-to-hand effects and the original targeted split halves still
need Rust reproduction.
[Native selector and source hashes](receipt.json) · [Build and test logs](raw.tar.gz)

The additional Session recordings exercise both generalist half choices,
half-specific Disruptor Flute taxes, free casting of a physical card under
Dauthi Voidwalker's permission, a free choice of half for a card copy, and
Twincast carrying forward the chosen Tumble characteristics. Repairs to
failed trial runs are retained in the archive. The first XMage adapter used
Java syntax above its Java 8 test target. The next compared an ordered
list of card types and encountered duplicate sorcery entries outside the
stack. The final adapter compares type membership and keeps both engines'
identity and mana value assertions.
[Rust Session tests](../../../../crates/mtg-runner/src/session/rough_tumble_tests.rs) · [Validation receipt](receipt.json)

## Headless verification

Cargo and Maven builds used the shared Git-common
`magic-ai-serial-build.lock`. Host display and session endpoints were
unset. Desktop form choices were exercised with application-local AccessKit
events in an in-memory egui surface. The native builds used extracted pinned
sources, separate JVM homes and headless AWT. The two historical A01 gap
audits were checked against their existing digests. The selected-pool freeze
and all 846 generated C03 files verified. All 29 related Python tests passed.
[Test focus policy](../../../TEST_FOCUS_POLICY.md) · [Desktop decision test](../../../../crates/mtg-desktop/tests/decision_forms.rs) · [Validation receipt](receipt.json)

Two Rust runs produced byte-identical projections and 24 replay recordings.
Across the regression runs, 620 core, cards, policy and replay tests passed,
along with 96 runner library tests, eight focused runner integration tests,
and 21 desktop form tests. Formatting and workspace Clippy passed.
The full headless workspace run stopped at the historical Bowmasters
catalogue hash assertion. The same assertion failed in a separate build
from unmodified `44f8a100`. The archive preserves both results.
[Build and test archive](raw.tar.gz)

## Remaining qualification gates

- Card-specific comparison still needs compound damage replacement and
  prevention, simultaneous mixed-controller trigger ordering, and broader
  external casting permissions and copy interactions. The preserved original
  cases above identify the remaining native-to-Rust integration work.
- P03 live desktop acceptance, independent whole-card review, production
  deck admission and full-roster paired-seat campaigns with worker-count
  and resume trace equivalence remain open.
  [A01 campaign acceptance](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Use the pinned engine clones, offline Maven cache and Maven toolchain
under the main checkout's `.tmp`. Set `ROUGH_TUMBLE_REFERENCE_DEPS` if
the dependencies are elsewhere.

```bash
run=$(mktemp -d /tmp/rough-tumble.XXXXXX)
mkdir "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
ROUGH_TUMBLE_PROJECTIONS="$run/rust" ROUGH_TUMBLE_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib rough_tumble
tools/rough-tumble/run-native.sh forge "$run/forge"
tools/rough-tumble/run-native.sh xmage "$run/xmage"
python3 tools/rough-tumble/compare.py fixtures/rough-tumble/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
```
