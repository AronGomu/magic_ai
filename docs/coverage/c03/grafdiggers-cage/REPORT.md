# Grafdigger's Cage validation

The controlled turn catalogue includes Grafdigger's Cage as a colorless
artifact costing `{1}`, with mana value 1. The frozen identity
`753cb2b2-24ce-484f-a2d0-be6fd2c67ebd` has one face and two static clauses.
Modes, targets, additional costs, keywords, semantic object references and
deck-limit exceptions are inapplicable to the printed card.
[Selected ticket](../../../../tickets/parallel-implementation/selected/card-753cb2b2-24ce-484f-a2d0-be6fd2c67ebd.md) · [Frozen C03 row](../backlog.json)

## Rules and implementation

- **Creature-card entry.** Shared entry planning checks the current type of
  the card in its graveyard or library and the current abilities of
  battlefield sources. A blocked object keeps its identity and stays in
  its origin zone. This restriction applies before entry replacements and
  uses the same pre-event battlefield for all entries in a batch. A
  noncreature card can enter and become a creature through an entry
  replacement or a battlefield type effect. On a search-to-battlefield
  effect, any subsequent shuffle includes the card that stayed in the
  library. CR 101.2–3, 400.7, 611.3, 614.17, 701.23 and 701.24.
  [Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt) ·
  [Wizards' card ruling](https://magic.wizards.com/en/news/feature/modern-masters-2017-edition-release-notes-2017-03-03)
- **Spell casting.** The shared announcement check combines the actual
  origin zone with the available casting permission before mana or other
  costs. Cage applies to cast copies created in an affected zone. Copies put
  directly onto the stack bypass casting. Hand and exile remain available
  when ordinary permission applies. Playing a land is a special action and
  creature-card entry restrictions still apply. CR 113.6, 305.1, 601.3,
  608.2g, 707.10 and 707.12.
  [Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt)
- **Source changes.** The rules inspect current battlefield sources and
  their current abilities. Cage ceases to apply when removed or when its
  abilities are lost. The restrictions apply again when those abilities
  return.

## Rust decisions and replay

The paired-seat Session tests cast the printed artifact with staged mana,
resolve a direct stack copy, decline a forbidden graveyard card-copy cast
through the generalist bot, and cast an exile card copy. The two graveyard
copy windows per seat alternate Cage's controller. They test rejected
preview and payment, temporary ability loss and restoration, and Cage's
move to the graveyard. The library window uses the registered Misty
Rainforest and a bounded Dryad Arbor characteristic fixture. The search
choice remains private, the blocked creature land stays in the shuffled
library, and the second fetch moves a basic Forest. Both fetch costs are
paid. The core tests independently check the library cast predicate, mixed
entry batches, origin type effects, token creation and a Cage entering in
the same event as a creature.

The eight prepared Session recordings verify 188 checkpoints with both
observers. An audit of all 376 observer frames found no opponent-hand or
library identities in the visible object data. The tests reject wrong-seat,
stale, hidden and absent identity inputs where applicable. They also reject
a forged replay that replaces the bot's decline with a forbidden cast.
The initial and final state hashes and every decision are part of strict
verification.
[Core tests](../../../../crates/mtg-core/src/game/prohibitions/tests.rs) ·
[Session tests](../../../../crates/mtg-runner/src/session/grafdiggers_cage_tests.rs)

## Pinned native cases

| Original case | Disposition |
| --- | --- |
| XMage `GrafdiggersCageTest.testFlashback` | Unmodified case verifies that Cage stops Lingering Souls' paid flashback. |
| XMage `GrafdiggersCageTest.testBeingPutOnBattlefieldFromGraveyard` | Unmodified case verifies that Rise from the Grave resolves while its creature target stays in the graveyard. |
| XMage `GrafdiggersCageTest.testFlashbackNonPermanent` | Unmodified case verifies that Cage makes Cabal Therapy's sacrifice-cost flashback unavailable. |
| Forge `FlatMonteCarloGraveyardLandsTest.legacyLands` | Incidental one-copy deck fixture. Its callers test AI deck classification and card selection. Cage's rules are exercised in the authored adapter. |

The authored adapters use the pinned printed definitions and prepared
precombat main phases in both seats. Six projected comparisons match.
[Comparison](comparison.json)

| Window | Observed checkpoints |
| --- | --- |
| Casting and graveyard entry | Forge and XMage confirm Cabal Therapy's flashback and a Future Sight library cast are available before Cage. After the one-mana Cage resolves, Forge's cast transaction rejects both before payment and XMage's checked ability list omits both. Reanimate still targets Craw Wurm and costs the caster six life on resolution. Craw Wurm stays in its graveyard. |
| Library entry | Forge's native zone handler keeps Dryad Arbor in the library and moves a basic Forest. XMage and Rust make both selections through Misty Rainforest. All three agree on the creature's and basic land's observed destinations. Forge also allows Tormod's Crypt to enter from the graveyard, as the Rust shared entry test allows a noncreature artifact. |
| Fetch costs | Both Misty Rainforests are sacrificed, both searches resolve, and the fetch player's life reaches 18 in XMage and Rust. |

Forge's raw candidate list is an earlier stage than its announcement
gate. Its first probe reached that list and failed. The retry tests
the actual transaction and verifies that invalid attempts preserve the
library top card, untapped mana sources and the creature available for a
sacrifice. XMage's first authored attempt had an extra library card above
the intended Future Sight spell and used the wrong choice callback for
Misty. Its second attempt verified the casts and graveyard entry and
reached the first fetch checkpoint, then stopped on an extra skip command
before the second choice. The final native suites pass two Forge authored
tests, four XMage authored tests and the three original XMage tests.

## Validation and isolation

The scoped sweep passed 569 Rust tests across `mtg-core`, `mtg-cards`,
three Cage Session tests and six runner regression suites. Formatting and
Clippy with warnings denied passed. C03 reproduced all 846 generated files
and passed 13 tests. The initial C03 verifier in this checkout needed a
copy of the existing registry-gap audit from the primary checkout.
The generated A01 block and the selected Cage ticket match their base
bytes. The initial Rust compile exposed test callers that needed to unwrap
the optional entry result and use the renamed casting check. An interrupted
Rust attempt retained partial recordings. Final runs completed under the
same serial lock. [Raw evidence](raw.tar.gz) · [Receipt](receipt.json)

Tests use Session calls, Rust assertions and JVM callbacks. The test
processes unset the display, X authority, D-Bus session and runtime socket
variables. JVMs use headless AWT, isolated Java profiles and source archives
of the pinned Git revisions. Every Cargo and Maven build uses
`magic-ai-serial-build.lock` in the shared Git common directory. No desktop
workspace or input automation is involved.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

## Reproduce

Run from the repository root. The native harness locates the pinned Git
clones and Maven cache beside the primary checkout by default. Set
`GRAFDIGGERS_CAGE_REFERENCE_DEPS` to override that location.

```bash
run=$(mktemp -d /tmp/cage-validation.XXXXXX)
tar -xzf docs/coverage/c03/grafdiggers-cage/raw.tar.gz -C "$run" run-rust.sh
bash "$run/run-rust.sh" "$run/rust"
tools/grafdiggers-cage/run-native.sh forge "$run/forge"
tools/grafdiggers-cage/run-native.sh xmage "$run/xmage"
python3 tools/grafdiggers-cage/compare.py "$run/rust/recordings" \
  "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
```

## Remaining acceptance

- The controlled Rust catalogue has no Flashback, top-of-library spell
  permission, general graveyard reanimation or manifest mechanic. It
  exercises the positive-permission override with a graveyard copy, the
  library-origin predicate in core, and the entry prohibition through the
  shared planner and fetch route. Native companion runs have their own
  scope. The Dryad Arbor and copy producers in Rust are bounded fixtures.
- P03 still needs Cage-specific live worker-to-desktop evidence. The
  generalist evidence covers the forbidden copy decision in both seats.
- The A01 parent owns independent integration review, selected-deck
  admission, sideboarding, whole-match runs, worker parity and resumed
  campaigns. Whole-card and campaign qualification remain open.
