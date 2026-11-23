# Snapcaster Mage validation

Snapcaster Mage supplies the final definition for one frozen Dimir Tempo
variant from base `3c773af7`. It uses one sideboard copy. A second Dimir
Tempo variant uses one main-deck copy and still needs the separately
assigned Baleful Strix. The compiled catalogue moves from 343 to 344
definition-complete variants out of 1,595 and from 156 to 157 registered
identities out of 745. The complete variant passed headless development
preflight in both deck slots.
[Frozen owner ticket](../../../../tickets/parallel-implementation/selected/card-2bb2eda7-3b38-4c56-870f-c3218a1056f5.md) · [Compiled catalogue and exact variant IDs](identity-a01.json)

## Frozen clauses

| Clause | Engine and Session evidence |
| --- | --- |
| Flash on a blue {1}{U} 2/1 Human Wizard | The ordinary creature cast accepts priority on either turn and above another spell. Announcement, payment, and entry use distinct zone identities. |
| When this creature enters, target an instant or sorcery card in your graveyard | The shared entry pipeline queues the controller's mandatory target decision. Opponent cards, lands, creatures, hidden cards, and protected graveyard cards are excluded. The same predicate rechecks the target at resolution. The trigger can resolve after its source leaves the battlefield. |
| The target gains flashback at its mana cost until end of turn | The grant belongs to the graveyard object. The ordinary cast menus apply the spell's timing, prohibitions, mana payment, and supported additional costs. The tests cover X, hybrid mana, kicker, split halves, Damping Sphere, two distinct Cabal Therapy flashback costs, an unpayable missing mana cost, and rejection of Force of Will's pitch cost. |
| A spell cast with flashback is exiled whenever it leaves the stack | The existing flashback replacement is attached to the new stack identity. Resolving, countering, and returning a flashback spell to its owner's hand all use the shared zone path. Unused grants disappear during cleanup, and the grant on a graveyard object disappears when it moves. |

The frozen row has one normal face and no deck-limit exception, token,
or other semantic object dependency. The trigger uses existing entry
suppression and trigger ordering, including the normal state-based and
priority boundaries. This task exercises a single Snapcaster trigger in
each window. Multi-trigger ordering and copied triggers use shared
machinery and need their applicable consumer comparisons.
[Frozen identity, Oracle and rules hashes](identity-a01.json) · [Paired Session cases](../../../../crates/mtg-runner/src/session/snapcaster_mage_tests.rs)

## Pinned native comparisons

Forge and XMage each matched all 22 authored comparisons across both
seats. Forge passed one unchanged upstream test and XMage passed 87.
The authored windows compare accepted trigger targets, the selected
graveyard card, whether a cast is offered, paid mana and printed mana
value, life, and graveyard and exile destinations. Both seats exercise
an opponent-turn instant, a countered cast, a spell returned to hand,
a graveyard target exiled in response, cleanup expiry, sorcery timing,
Grafdigger's Cage, Silent Gravestone, Doorkeeper Thrull, an empty target
set, and a cost increase. The native zone assertions use each engine's
identity model. Forge maintains the card timestamp through movement to
the stack while using a distinct card instance. XMage increments its
zone change counter on the move.
[Authored inputs](../../../../fixtures/snapcaster-mage/windows.json) · [Comparison](comparison.json) · [Native logs and reports](raw.tar.gz)

Both native adapters retain the preliminary results that differ from the
checked decision. XMage initially enumerates the spells protected by
Silent Gravestone. Native target submission rejects both candidates in
each seat. Forge initially offers the spell under Grafdigger's Cage.
Its cast transaction rejects the announcement before payment and leaves
the card in its graveyard with the same identity.
[Native decision probes](comparison.json)

### Upstream original disposition

| Native source | Applicability and Rust evidence |
| --- | --- |
| XMage `FlashbackTest` with Fracturing Gust, Ancestral Vision, and Force of Will | Rust exercises the hybrid cost and indestructible protection with registered permanents, the missing-cost interaction with an opt-in Ancestral Vision definition, and the exact pitch-cost rejection with the stock Force of Will definition. The original Gust permanents remain consumer work. |
| XMage `FlashbackTest` with Blaze and Repeal | Meltdown exercises the shared X announcement, payment, mana value and exile. Blaze's damage target and Repeal's X-dependent target eligibility need their card-specific translations. |
| XMage `FlashbackTest` with Unified Front, Altar's Reap, Icefall Regent, and Whispers of the Muse | Separate cases establish normal payment, announced X, optional kicker, a cost increase, and exile in place of hand return. The exact converge, required creature sacrifice, target-specific tax, and buyback consumers remain open. |
| XMage `KickerWithFlashbackTest` and `SpectacleTest.SnapcasterMageWithSpectacle` | Stock Bloodchief's Thirst covers the additional kicker path. Force of Will covers the rule excluding a second alternative cost. The original consumer spells remain distinct. |
| XMage `CastSplitCardsWithFlashbackTest` and `FlashbackTest.test_SplitCards_EachPartMustGainFlashback` | Rough // Tumble exercises separate half costs and an ordinary selection and cast. The original targeted and fused split spells, and the original returning-card trajectory, remain consumer work. |
| XMage `ModalDoubleFacedCardsTest.test_PlayFromNonHand_GraveyardByFlashback` | The shared casting origin permits a spell. The separate land-play path requires a land-play permission. The exact Emeria's Call and land-face test needs that card's definition. |
| XMage `TragicSlipTest.testPlayedWithFlashbackAgain` and `SeeTheTruthTest.castFromGraveyard` | Source removal and ordinary graveyard casting are exercised. The original morbid and nonhand-resolution effects remain consumer work. |
| XMage `SpliceOnArcaneTest` and Forge's Monte Carlo deck inventories | The pinned splice reference is a comment in an ignored test whose setup lacks Snapcaster Mage. The Forge occurrences are decklist inputs. They supply no direct original behavior assertions for this card. |
| Other selected native methods | The unchanged XMage suites also exercise printed flashback and other consumers. Forge's Cabal Therapy case checks a rejected illegal flashback announcement. These are shared regression evidence. |

[Native selectors and complete method inventory](comparison.json) · [Pinned source hashes and JUnit reports](raw.tar.gz)

## Replay and isolation

The ordinary human target and payment decisions, bot choice, wrong actors
and revisions, illegal targets, and invalid payments run through Session.
Both permitted observers see the public grant and the same public zone
identities. Only the decision actor receives the prompt and replay action.
Two Rust runs produced 40 byte-identical recordings. Both stock readers
verified 38 recordings across 398 checkpoints. The desktop reader checked
796 permitted views. Both readers rejected a modified trigger target and
an opponent hand leak in both seats. The two Ancestral Vision recordings
verified with the opt-in companion catalogue and triggered the expected
catalogue mismatch in the stock readers.

The desktop form uses in-memory egui and application-local AccessKit.
Stock replay readers and development preflight run headlessly. The pinned
native tests use headless JVMs with private runtime directories. Every build
uses the Git-common `magic-ai-serial-build.lock`.
[Replay summary](replays.json) · [Validation receipt](receipt.json) · [Focus policy](../../../TEST_FOCUS_POLICY.md)

The regression runs passed 798 workspace library tests, 80 desktop form and
replay tests, 273 card, policy and replay tests, 32 runner integration tests,
the Session atomicity test, and 35 Python coverage tests. The workspace
library run retained eight existing ignored cases. Formatting and all-target,
all-feature Clippy passed. The preservation checks verified 846 generated
C03 files and 94 archived source bindings. Frozen inputs, generated owner
tickets, earlier evidence, and A01's generated dependencies match the base.
[Checks and retained attempts](receipt.json)

## Remaining qualification

- C03 whole-card and integration review remain open. The native originals
  above identify consumer-specific translations still due. The ordinary
  flashback route uses the mana-cost payment, with Cabal Therapy's own
  alternative available independently. Choosing granted flashback during
  another effect's already-offered cast window, such as Chandra's graveyard
  cast prompt, remains a separate permission interaction.
- P03 live human acceptance remains open. The automated evidence exercises
  an offscreen desktop form, the Session host and the stock replay readers.
- A01 and B02 still require production deck admission and complete paired
  campaigns with sideboarding, worker-count parity and resume equivalence.
[Generated C03 owner ticket](../../../../tickets/parallel-implementation/selected/card-2bb2eda7-3b38-4c56-870f-c3218a1056f5.md) · [A01 gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Use the project and engine revisions in the receipt. The native runner reads
the primary checkout's pinned engine trees, Maven cache and Maven toolchain.
The historical Python guard reads the retained `artifacts/` and
`.tmp/references/xmage` inputs. A linked worktree can use read-only references
to the primary checkout's copies.

```bash
run=$(mktemp -d /var/tmp/snapcaster-validation.XXXXXX)
tools/snapcaster-mage/run-rust.sh "$run/rust"
tools/snapcaster-mage/run-native.sh forge "$run/forge"
tools/snapcaster-mage/run-native.sh xmage "$run/xmage"
python3 tools/snapcaster-mage/validate.py compare \
  "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
