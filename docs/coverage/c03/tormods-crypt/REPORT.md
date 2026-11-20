# Tormod's Crypt validation

The controlled turn registry includes the printed Tormod's Crypt. The evidence
covers its artifact cast and its player-targeted activated ability in prepared
games. Whole-card qualification and A01 campaign acceptance remain open.
[Selected card ticket](../../../../tickets/parallel-implementation/selected/card-1573f7f9-672c-421a-b1ac-3d0d8aea59ca.md)

## Oracle and rules

The frozen face is a colorless Artifact with mana cost `{0}`, mana value zero,
and one activated clause. The keyword, alternate face, and semantic
object inventories are empty. The artifact cast uses normal main-phase timing and the
stack under CR 301.1. A noncreature Crypt can pay its tap cost on the turn it
enters under CR 302.6. [Frozen C03 row](../backlog.json)

The controller can activate Crypt whenever they have priority. Announcement
chooses a player, including the activator or a player with an empty graveyard,
before paying the tap and sacrifice costs. The sacrifice sends the card to
its owner's graveyard or through an applicable replacement. The resulting
stack ability exists independently of its source. These checks use CR
113.7a, 117.1b, 601.2c, 601.2h, 602.2, 614.6, and 701.21a.

Resolution rechecks the player under CR 608.2b and 702.11c. If the target is
legal, it uses the contents of that player's graveyard at resolution. The
cards move to exile together through the shared zone lifecycle, which renews
their identities and refreshes continuous state. A self-target can include
the Crypt that paid the cost. The clause creates no cards or tokens. Its
only generated object is the activated ability on the stack. See CR 400.3,
400.7, 404.1, 406.2, and 701.13a.
[Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Compared states and decisions

Each of the six authored windows ran in both seats in Rust, Forge, and XMage.
All 24 seat-specific native comparisons match the role-relative Rust
checkpoints for legal targets, the selected player, mana paid, the source's
sacrifice destination, and graveyard and exile contents immediately after
activation and resolution. The native adapters also observed one actual tap
event for Crypt, a separate stack ability, and renewed identities for the
applicable zone changes. Forge uses zones to observe the hand-to-stack move,
where it preserves its internal timestamp.
[Authored windows](../../../../fixtures/tormods-crypt/windows.json) · [Comparison](comparison.json)

| Window | Observed outcome |
| --- | --- |
| Opponent | Both cards in the opponent's graveyard move to exile. The activator's graveyard keeps Crypt and its other card. |
| Self | Both Crypt and the activator's other graveyard card move to exile. The opponent's graveyard keeps its cards. |
| Empty | The opponent is a legal target and resolution moves zero cards. |
| Hexproof before activation | Only the activator is a legal target. Rust rejects the opponent selection without spending the costs or changing either seat's frame. |
| Hexproof in response | Lazotep Plating resolves above Crypt. The original target is now illegal and the graveyard stays intact. The sacrifice stands. |
| Sacrifice replaced | Opposing Leyline of the Void exiles Crypt during activation. The self-targeted ability then exiles the activator's graveyard. |

Rust also ran off-turn bot activations in both seats. One response put
Lightning Bolt into the targeted graveyard before Crypt resolved, and Crypt
exiled it with the preexisting card. Stifle countered the independent ability
in the other response while the sacrificed Crypt stayed in the graveyard.
The human Session query checks actor and revision. Both observers agree on
public objects while their opponent's hand and both libraries stay private.
The 16 recordings verify every checkpoint through strict re-execution with
an empty random tape. Tampered observations and a forged illegal activation
fail verification. Core tests cover tapped sources, allocator rollback, and
both players having no legal target. The headless desktop form submits the
engine's player target in both seats.
[Session scenarios](../../../../crates/mtg-runner/src/session/tormods_crypt_tests.rs) · [Desktop form test](../../../../crates/mtg-desktop/tests/decision_forms.rs)

## Pinned upstream originals

The six unchanged XMage test classes below passed all ten methods. The two
originals that activate Crypt depend on companion cards absent from the
controlled registry. Their native results are recorded alongside the authored
three-engine comparison.

| Pinned original | Disposition |
| --- | --- |
| `GrinningTotemTest#testCardsGoToGraveyard2` | Printed Crypt activation on the other player's turn clears the Totem owner's graveyard. The Rust off-turn tests cover the activation and sacrifice. Exact Totem search, permission, and delayed movement still need the companion translation. |
| `FangRokusCompanionTest#test_NoReturnIfExiledInResponse` | Printed Crypt self-targets while Fang's return trigger waits and keeps Fang in exile. The authored self-target case covers the shared move. Exact Fang death and return behavior still needs the companion translation. |
| `DireBlunderbussTest` | Crypt is the artifact sacrificed to another card's trigger. That card's choice and combat effects remain companion work. |
| `RhinosRampageTest` | Crypt is a legal noncreature artifact target for the destroy effect after excess damage. The fight and excess-damage trigger remain companion work. |
| `ArachnePsionicWeaverTest` | Cast restrictions distinguish which player can cast Crypt. The authored cases confirm its ordinary zero-mana cast. Arachne's restriction remains companion work. |
| `LadyOctopusInspiredInventorTest` | Crypt is selected for a zero-mana artifact cast through another permanent's ability. That alternate permission remains companion work. |
| Forge `FlatMonteCarloComboTest` and `FlatMonteCarloGraveyardLandsTest` | Crypt appears in deck setup. The authored Forge cases exercise the printed clause directly. |

## Validation and retained attempts

The headless Rust sweep passed 394 tests across the core, runner, replay,
registration, Bauble, and decision-form suites. Formatting and Clippy with
warnings denied passed. The C03 generator verified 846 files and its 13 tests
passed. The selected card ticket and A01 generated dependency block matched
their pinned base bytes. The receipt binds the source trees, toolchains, test
binaries, rules, Oracle record, native source archives, and compiled adapters.
[Receipt](receipt.json) · [Raw evidence](raw.tar.gz)

- The first focused Rust build used the wrong observation field name. The
  second used the public targeting restriction field and passed both tests.
- The first Forge run compared the timestamp of Crypt in hand and on the
  stack. The final adapter checks that move through native zones and retains
  timestamp checks for battlefield departure and graveyard exile.
- XMage first needed the stack target accessed through the underlying ability.
  Its second run passed ten cases and left the two scripted Plating responses
  unused. The final adapter waits only on the casting player and observes the
  response on the stack before comparing the final zones.
- C03 verification initially found the earlier A01 registry audit missing
  from this checkout. Verification passed after copying the existing ignored
  artifact byte for byte into the isolated checkout.

## Reproduce

The tests use in-process decisions and an isolated short temporary directory.
The egui form harness uses in-memory AccessKit events. Native tests use headless
AWT with isolated Maven caches and Java directories. Rust and native builds
take the same Git-common serial BUILD lock. These tests require no host
display, desktop session bus, or global input.

```bash
run=$(mktemp -d /tmp/crypt-evidence.XXXXXX)
common=$(git rev-parse --path-format=absolute --git-common-dir)
lock="$common/magic-ai-serial-build.lock"
mkdir "$run/recordings" "$run/rust"
export CRYPT_RECORDINGS="$run/recordings" CRYPT_PROJECTIONS="$run/rust"
export TMPDIR="$run" CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR

flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib tormods_crypt
flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-desktop --features gui-tests --test decision_forms
tools/tormods-crypt/run-native.sh forge "$run/forge"
tools/tormods-crypt/run-native.sh xmage "$run/xmage"
python3 tools/tormods-crypt/compare.py fixtures/tormods-crypt/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
```

## Remaining gates

- The card and mechanic owners still need reviewed evidence for overlapping
  sacrifice replacements, dynamic source control and type changes, copied
  abilities, and continuous and trigger interactions across the selected pool.
- The card owner and P03 still need both live worker-to-desktop seat orders.
  The offscreen form and headless Session cover their own decision boundaries.
- Independent integration review, the exact companion translations above,
  and broader R01 discrepancies remain open. Deck owners and A01 still need
  reviewed admission, representative full matches and sideboarding, and
  paired-seat, worker-count, and resumed campaign equivalence.
