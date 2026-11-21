# Pyroclasm validation

The controlled turn registry includes Pyroclasm under Oracle ID
`e4bcd4ea-e7cd-4471-8f3b-18bb51d3d70c`. It uses the ordinary fixed-cost
sorcery cast and Fire Magic's shared simultaneous creature damage.
[C03 card owner](../../../../tickets/parallel-implementation/selected/card-e4bcd4ea-e7cd-4471-8f3b-18bb51d3d70c.md)

## Printed characteristics and rules

The captured Oracle object and frozen pool agree on one red Sorcery face,
printed cost `{1}{R}`, mana value 2, and the instruction to deal 2 damage to
each creature. The face has no keywords, additional face, deck-limit
exception, or dependent objects.

The ordinary hand cast requires priority during the caster's main phase
with an empty stack. The shared staged path locks the total before mana
activation and payment. Pyroclasm has no targets or mode decision. On
resolution it deals 2 damage in one batch to the current battlefield
creatures across both seats. Replacement and prevention apply before the
state-based actions for lethal damage. The spell creates no tokens or
other objects. Twincast independently creates an unpaid spell copy.
CR 115.1a, 120.4–6, 202.3, 307.1–2, 601.2f–h, 603.3b, 603.10a, 608.2h,
704.3, 704.5g, and 707.10.
[Frozen pool](../../../../data/selected-pool/frozen/pool.json) · [Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Headless Session and native checkpoints

Each authored window uses Island and Mountain to fund the cast and runs
with the caster in both seats. All 20 Forge and XMage comparisons
match Rust on mana value, targets, payment count, life, zones, and
marked damage. The copy window also compares control and the board
between the two resolutions.
[Comparison](comparison.json)

| Window | Observed result |
| --- | --- |
| Mixed | Grizzly Bears and hexproof Invisible Stalker die. Centaur Courser and indestructible Darksteel Myr keep 2 damage. Protection from red prevents the damage to Burrenton Forge-Tender. Torpor Orb stays on the battlefield. |
| Simultaneous | Both Grizzly Bears and Zulaport Cutthroat die. Zulaport sees itself and the other creature controlled by its player, putting two triggers on the stack. Life totals change from 20–20 to 18–22 when the triggers resolve. |
| Twincast | The opponent controls the targetless copy. Its resolution kills Grizzly Bears and marks Craw Wurm and Darksteel Myr for 2. The original kills Craw Wurm and leaves the Myr with 4 damage. |
| Empty | Pyroclasm resolves with no creatures and life stays at 20–20. |
| Exile | Rest in Peace sends both Grizzly Bears and Pyroclasm to exile. Craw Wurm retains 2 damage. |

[Authored windows](../../../../fixtures/pyroclasm/windows.json) · [Session checks](../../../../crates/mtg-runner/src/session/pyroclasm_tests.rs)

The Session checks reject off-turn casts, casts with a nonempty stack,
casts in combat, insufficient mana, two blue mana, targeted
announcements, and queries from the wrong actor or a stale revision.
Hidden opponent hand objects and absent object IDs yield the same error.
A separate window exercises the ordinary bot's red-first staged payment
in postcombat main. The Rust-only replacement window pauses both
controllers' damage while one controller orders a redirect and allocates
a shared shield. The invalid allocation leaves all three creatures
unmarked. The legal allocation leaves 2 damage on the caster's Wurm
and 3 on the opponent's Wurm. The prepared recordings replay with an
empty random tape and check both permitted observations at every step.

## Registry coverage

Pyroclasm occurs in 65 frozen variants. The source audit rose from 82 to
83 of 745 frozen playable identities and from 16 to 17 of 1,595 variants
with complete registry definitions. Izzet Delver variant
`458c9f9e7712e9f7a70f4008d0c1599f861aac1e03e6933753bcda4c9cf9e46c` runs two
sideboard copies and gained its last definition. Variant
`0ee82af5786cdc1f7a8dbb4cf7fa574c1ec1fb0de2b929ea84a558bf9a43e20a` runs one
copy in the sideboard and still lacks Volatile Stormdrake. The source
inventory measures registry membership. Admission and full match
qualification have their own gates.
[A01 checkpoint](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Pinned upstream originals

The native inventory covers every Pyroclasm mention in Forge's test sources
and XMage's `Mage.Tests` at the revisions in `data/reference-engines.json`.
The runner executes the identified original methods unchanged alongside the
authored cases. Both Forge originals and all eleven XMage originals passed.
The following rows delimit the Rust evidence for each interaction.

| Pinned original | Rust evidence and remaining work |
| --- | --- |
| Forge `GameEventForwarderTest.aCreatureLeavesWithTheDamageThatKilledIt` | The simultaneous window verifies both public observations after damage and state-based actions. Forge's transport batching is engine-specific. |
| Forge `GameSimulationTest.testCantBePrevented` | The damage journal tests prevention and redirection. The Leyline of Punishment interaction with the two creature replacement effects still needs a Rust translation. |
| XMage `BestowTest.testBestowSBATiming` | The Zulaport window checks simultaneous lethal damage. Bestow falling off during repeated state-based actions still needs a Rust translation. |
| XMage `PrototypeTest.testEssenceOfWild` | The mixed window checks damage against current toughness. The prototype and copy-as-entering interaction still needs a Rust translation. |
| XMage `ElvishArchdruidTest.testBoostWithUndying` | The simultaneous window checks lethal damage and the resulting death triggers. Loss of an anthem between state-based action passes still needs a Rust translation. |
| XMage `PreventDamageToTargetTest.testDamagePreventedBothTargets` | Mixed and damage-journal windows check recipient-specific prevention. Redeem's two targets across seats still need an exact Rust translation. |
| XMage `TheRedTerrorTest.testTriggerPyroclasm` | The damage journal checks the batch and the Zulaport window checks death triggers. The Red Terror's count of damage-trigger events still needs a Rust translation. |
| XMage `ValgavothTerrorEaterTest.testAfterLegerdemainOthersA`, `testAfterLegerdemainOthersB`, and `testAfterLegerdemainOthersDonate` | The exile window checks replacement of the spell and lethal creatures. Valgavoth's controller-sensitive replacements after exchanges still need Rust translations. |
| XMage `EmrakulTheWorldAnewTest.test_Protection_Spells` and `MirrorGolemTest.test_ProtectionSorcery` | The mixed window checks protection from red and targetless casting. Spell-wide and spell-type protection with those cards still need Rust translations. |
| XMage `ImodaneThePyrohammerTest.pyroclasmDoesNotTriggerImodane` | The authored projections and rejected Rust actions verify the absence of targets. Imodane's exact trigger still needs a Rust translation. |

## Verification and preservation

Two Rust runs reproduced 14 recordings and 10 projections byte for byte.
The standalone runner verified all eight recordings that use the stock
registry. The Session tests verified the six recordings that use
companion or replacement fixtures. Another 621 tests passed across
rules, cards, policy, replay, Fire Magic, and the runner decision
contract. Formatting and Clippy with warnings denied passed for the
affected Rust packages.

The S02 freeze verified, all 846 C03 publication files reproduced, and
all 17 C03 and coverage-index tests passed. The prior A01 checkpoints
and generated dependency block were preserved.

The raw archive retains the early Rust fixture failures and XMage's
first two attempts. The Rust harness needed the trigger-order decision,
the replacement prompt's recipient filter, and the ordinary bot's
red-first funding order. The XMage adapter needed Java 8-compatible
declarations and the opponent's explicit Zulaport trigger order.
[Receipt](receipt.json) · [Raw archive](raw.tar.gz)

All builds used the Git-common `magic-ai-serial-build.lock`. Rust used
in-process Session inputs and CLI replay. The native runs used headless
AWT, isolated source archives and profiles, and no host display or
session sockets. No run changed host focus, workspace, or input.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

## Remaining qualification

Independent C03 card and mechanic review, exact Rust translations of
applicable upstream interactions, and parity for the Rust-only timing,
bot, and shared-shield windows remain open. P03 still requires actual
live human/worker sessions. Deck owners still need production admission,
and A01 still requires paired full matches, sideboarding, worker-count
parity, and resumed campaign equivalence.

## Reproduce

Run from a clean checkout with the pinned reference clones, offline Maven
cache, and Maven toolchain. Set `PYROCLASM_REFERENCE_DEPS` when they live
outside the primary checkout's `.tmp`.

```bash
run=$(mktemp -d /tmp/pyroclasm-evidence.XXXXXX)
common=$(git rev-parse --path-format=absolute --git-common-dir)
lock="$common/magic-ai-serial-build.lock"
mkdir "$run/rust" "$run/recordings"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export CARGO_TARGET_DIR="$run/target"
export PYROCLASM_PROJECTIONS="$run/rust" PYROCLASM_RECORDINGS="$run/recordings"
flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib session::q02_counter_tests::pyroclasm
tools/pyroclasm/run-native.sh forge "$run/forge"
tools/pyroclasm/run-native.sh xmage "$run/xmage"
python3 tools/pyroclasm/compare.py fixtures/pyroclasm/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
```
