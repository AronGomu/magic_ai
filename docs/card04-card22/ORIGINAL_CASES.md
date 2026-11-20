# Brainstorm and Ponder original-case review

The Q01 inventory contains 15 Brainstorm entries and five Ponder entries across
17 distinct test files. This review follows helper calls, aliases and parameterized
rows to determine what each candidate checks. Seven methods passed unchanged
against pinned upstream engines. Two Forge next-play assertions also passed
through Rust's Generalist. Exact Rust original credit is zero. The three direct
rules originals still depend on unsupported companion behavior.
[Q01 card inventory](../coverage/q01/CARDS.md) · [Source and execution receipt](originals-receipt.json)

## Direct rules originals

### Brainstorm and Thunderous Wrath

XMage's `MiracleTest#testMiracleWillWorkFromHand` gives A an Island, Mountain
and Brainstorm. It disables initial shuffling and adds Plains, Forest and
Thunderous Wrath in that order. XMage prepends these library entries, so Wrath
is the first draw. A casts Brainstorm on turn-one upkeep. XMage reveals Wrath
during the draws, returns Forest and then Plains one at a time, and puts
Brainstorm in the graveyard. Plains is above Forest after the returns. The
Miracle ability enters the stack after Brainstorm finishes. A casts Wrath at
B from hand for its Miracle cost, and B loses five life. The native stop is
turn-one draw, which XMage logs as skipped.
[Original method](https://github.com/magefree/mage/blob/688ee53a9a2dc4646bf0588cd900f2ab91ca45e8/Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/MiracleTest.java#L63-L89)

The original requires one Brainstorm and one Wrath in A's graveyard, zero
Wraths and zero total cards in A's hand, and life totals A 20 and B 15. Its
applicability comes from the first Brainstorm draw offering a choice before the
next draw, with the cast deferred until the mandatory put-backs finish. Rust
has the individual draws, hand-to-top choice and post-resolution trigger
queue. This original requires first successful draw tracking across the turn,
an optional reveal of the new hand object, a linked trigger that retains that
object's identity and visibility, and permission to cast it from hand during
the trigger's resolution for {R}. The current draw watcher scopes its history
to the draw step and checks battlefield sources. The card-copy and Siege cast
permissions serve different objects. The real {4}{R}{R} Thunderous Wrath
definition and Miracle path remain open.
[Pinned rules 121.2, 117.5, 603.11 and 702.94](../../data/rules/MagicCompRules-20261106.txt) · [Rust draw routing](../../crates/mtg-core/src/game/draws.rs) · [Native game log](originals-raw/xmage-magetest.log.gz)

### Ponder and Long River's Pull

XMage's `GiftTest#testLongRiversPull` gives A three Islands, Ponder and Long
River's Pull. On turn-one precombat main A casts Ponder, then responds to their
own spell with the {U}{U} Pull. The script supplies acceptance of the Gift,
B as recipient, and Ponder as the spell target. XMage logs the announcement
callbacks in the order acceptance, Ponder target, then B as recipient. On
resolution B draws one card before Pull counters Ponder. The log places both
spells in A's graveyard and shows no Ponder resolution. The original checks
A has zero cards in hand and two cards in graveyard, and B has one card in
hand at turn-one postcombat main. The native log records the gift draw without
identifying B's hidden card.
[Original method](https://github.com/magefree/mage/blob/688ee53a9a2dc4646bf0588cd900f2ab91ca45e8/Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/GiftTest.java#L225-L244)

Ponder supplies the real noncreature target and must never open its order or
shuffle decision. The missing dependency is the printed Pull with Gift as an
optional additional cost. The cast must retain the choice of an opponent
without targeting that player. Announcing the choice changes the legal spell
targets from creature spells to all spells. Resolution must route the
recipient's draw through the ordinary draw-event path before countering the
spell. Existing counterspells cover the counter and zone move. They cannot
establish the conditional target and draw sequence of this method.
[Pinned rules 601.2b–c and 702.174](../../data/rules/MagicCompRules-20261106.txt) · [Rust cast decisions](../../crates/mtg-core/src/game/casting.rs) · [Native game log](originals-raw/xmage-magetest.log.gz)

Gift a card also occurs in the frozen playable pool on Dawn's Truce. Its
recipient choice and draw ordering can use the same rules implementation.
Long River's Pull additionally needs the alternate target domain, while
Dawn's Truce uses the promise to grant indestructible. The selected-card
ticket remains the owner of Dawn's Truce qualification.
[Dawn's Truce ticket](../../tickets/parallel-implementation/selected/card-37c06f89-db36-4937-9404-2b07cd22e1a6.md)

### Ponder and Eye of Ojer Taq

Q01 lists this file without a method because the test refers to Ponder through a
field. `EyeOfOjerTaqTest#testEyeOfOjerTaq` crafts with Lightning Bolt and
Shock from the graveyard on turn one. The original requires that the
`Cast Ponder` action be absent at turn-one postcombat main. A has six
Forests and no blue source after Craft. The test later uses Apex Observatory
on turn-three precombat main and casts one Shock without paying. It requires
the second Shock to be unavailable there. The final assertions require B
at 18 life, one exiled Lightning Bolt, one exiled Shock, one Shock in A's
graveyard and one Apex Observatory on A's battlefield.
[Original method](https://github.com/magefree/mage/blob/688ee53a9a2dc4646bf0588cd900f2ab91ca45e8/Mage.Tests/src/test/java/org/mage/test/cards/single/lcc/EyeOfOjerTaqTest.java#L54-L85)

This case exercises Ponder's cast availability within the original board
sequence. The turn-one probe happens before the turn-three activation and
cannot establish that the Instant permission rejects a Sorcery while active.
Exact translation needs Craft's {6} and exile costs, linked material identities
across the transformed entry, the entered-tapped type choice, and a
one-use free-cast permission restricted to the chosen type. Rust's bounded
back-face entry, exile permissions and ordinary Ponder legality checks cover
parts of that sequence. They cannot reproduce the linked Craft activation and
grant. The raw XMage log shows the Craft and free Shock activity. The two
negative playability assertions are bound by the original source and its
passing report.
[Pinned rules 702.167 and 118.9](../../data/rules/MagicCompRules-20261106.txt) · [Rust casting permissions](../../crates/mtg-core/src/game/permissions.rs) · [Native game log](originals-raw/xmage-magetest.log.gz)

## Forge policy originals

Both `FlatMonteCarloStrategyTest` methods shown below assert the host card of
the AI's next play. Both print `Brainstorm` in the unchanged Forge run. The
Rust tests retain the original card counts, ordered library inputs and
turn-one windows. Air Elemental and Serra Angel use test-local definitions
bound to their printed costs, types, stats and keywords. The original pays
for Serra Angel in Forge. Rust pays for it using five Plains and explicitly
passes priority to the Generalist. At end step the Rust setup reaches the
window through passes and no attackers. Forge sets the phase in its test
harness and calls its own AI directly. Rust validates and applies the
Generalist's action, paying {U} with one Island and putting Brainstorm on the
stack. Forge returns a choice for its assertion. The evidence ends at the
next play in Forge and the completed cast in Rust.
[Strategy source and helpers](https://github.com/Card-Forge/forge/blob/75a77f431f84c32dda05c43a44980acbaef872f0/forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloStrategyTest.java) · [Rust behavioral ports](../../crates/mtg-runner/tests/cantrip_original_policy.rs)

| Original method | Decision position | Observed result |
| --- | --- | --- |
| `drawSpellIsPreferredOverPassingWithManaToSpare` | Opponent's end step, four open Islands and Brainstorm in hand. AI library repeats Island then Air Elemental ten times. | Forge selected Brainstorm. The Generalist cast Brainstorm onto the empty stack. |
| `drawsIntoTheCounterspellInResponseToAThreat` | Opponent's first main phase with their paid Serra Angel on the stack, five open Islands and Brainstorm in hand. AI library repeats Counterspell, Counterspell, Island ten times. | Forge selected Brainstorm. The Generalist cast Brainstorm above Serra Angel. The native assertion ends before any draws or counterspell. |

Rust verifies the two rules recordings after JSON round-trip with the matching
fixture definitions and reproduces the recordings and raw observations
byte-for-byte on a repeat run. The comparison establishes agreement on
the selected play. Forge's rollout sampling and scores are specific to its AI.
[Forge TestNG report](originals-raw/forge-suite.xml.gz) · [Rust end-step decision](originals-raw/rust-end-step.json.gz) · [Rust response decision](originals-raw/rust-response.json.gz)

The other two freshly executed Forge tests check classifiers. The
`FlatMonteCarloComboTest#cantripsAreToldApartFromLootingAndOtherSpells`
assertions return true for Brainstorm, Ponder, Preordain and Opt, and false
for Lightning Bolt, Faithless Looting, Thoughtseize, Counterspell and
Divination. `FlatMonteCarloEnhancementTest#testHoldKindIsDecidedByWhatTheCardDoesNotByItsName`
checks Brainstorm and Opt as `OTHER` alongside its counter, removal, pump
and flash comparisons. The Generalist has no equivalent to Forge's
`ComboGuard.isCantrip` or `FlatMonteCarloPicker.holdKind` contracts.
These native assertions apply to policy classification and credit neither
rules resolution nor a Rust port.
[ComboGuard test](https://github.com/Card-Forge/forge/blob/75a77f431f84c32dda05c43a44980acbaef872f0/forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloComboTest.java#L407-L417) · [Hold-kind test](https://github.com/Card-Forge/forge/blob/75a77f431f84c32dda05c43a44980acbaef872f0/forge-gui-desktop/src/test/java/forge/ai/simulation/FlatMonteCarloEnhancementTest.java#L320-L348)

## Other literal candidates

These candidates do not require the named cantrip to be cast, resolved or
chosen. The review retains their original roles and the limits of their
applicability to CARD04 and CARD22.

| Candidate | Reviewed role |
| --- | --- |
| XMage `GlamdringTest#enoughCardsInGraveyardToCastInGarruksWake` | Five Brainstorms begin in the graveyard. Their instant type contributes to Blur Sliver dealing 14 damage, which permits a free In Garruk's Wake and destroys the two Elder Deep-Fiends. The mechanics under test are Glamdring's dynamic Equipment bonus and combat-damage cast permission. |
| XMage `BarrowgoyfTest#test_Simple_CantReturn` | Brainstorm is the instant among three milled noncreature cards. The checks are three combat damage, three cards in A's graveyard, and Barrowgoyf at 6/7. The relevant behaviors are Barrowgoyf's shared graveyard type count and the creature-only retrieval from its mill. |
| XMage `RadCounterTriggerTest#test_Fallout_3_Multiple_Turns` | Brainstorm is a milled nonland in B's library. The method checks rad counters, life and graveyard counts over seven turns with Nuclear Fallout at X=3 and Yawgmoth's Bargain skipping both draw steps. Rust has the radiation trigger but lacks those original cast and skip-step dependencies. |
| XMage `DecDeckImportTest#testImport` | The old `.dec` importer must produce four Brainstorms in a 60+15 list without errors. This is file import and name/count evidence. |
| Forge `AiReportScenarioTest`, issue 6391 in `aiBehavesAsReported` | The data row stacks an opposing Brainstorm to check that the AI does not activate a tapped Sleep-Cursed Faerie in response. The helper puts the ability directly on the stack. The assertion concerns the Faerie's untap policy. |
| Forge `FlatMonteCarloComboTest`, remaining hits | `cheatingSpellPutsTheWinCardIntoPlayNotALand` uses both cantrips as deck context for choosing Emrakul. `aWorkingOmniscienceWithAWinCardInHandIsAConfidentWin` uses the shared cheat deck and asserts the Omniscience payoff. Other cheat-deck and Aluren-deck consumers similarly test combo classification or decisions. The lexical hit on `comboPiecesAreNotRemovedFromTheDeckWhenFlatMcIsOn` comes from the following cheat-deck constant. Its actual method covers a Reanimator deck and Faithless Looting. |
| Forge `FlatMonteCarloDiscardTargetTest` | Both named methods place Brainstorm in the opposing hand to check target selection. Mind Twist avoids targeting its controller, and Thoughtseize can target its controller for reanimation fuel. Brainstorm is hand context. |
| Forge `FlatMonteCarloGraveyardLandsTest` | The Q01 method `aDredgeOneLanderWithACastableLootingIsKeptButNotWithoutOne` uses a Dredge deck and a Faithless Looting hand. The cantrip literals come from the following Aluren and Stiflenought constants. `printWhatEachDeckIsRead` uses those constants for diagnostic output without an assertion. |
| Forge `FlatMonteCarloNamedDiscardTest` | Five methods use Brainstorm as hand or deck context for name selection and willingness to play discard. Assertions cover discarding marked Lightning Bolt, leaving an ordinary hand alone, inferring Counterspell, and the hand-size threshold. |
| Forge `FlatMonteCarloStifleTest` | The two hand-bonus methods use both cantrips as filler. The positive score of 25 requires a Dreadnought, two lands and Consign or Stifle. The missing-Stifle and one-land negatives score zero. |
| Forge `FlatMonteCarloStrategyTest`, remaining hits | The four Force of Will methods put Brainstorm in the AI's hand as blue-card context. The selected plays are Force of Will against lethal Bolt or Serra Angel, a pass against harmless Bolt, and the normal mana cost when affordable. No assertion picks Brainstorm as a spell or pins which card pays the pitch cost. |
| Forge `FlatMonteCarloVintageDoomsdayTest#thePileIsTheCardsThatDrawTheMost` | Brainstorm is among the pile options. Assertions select Ancestral Recall, Gush, Gitaxian Probe and Dark Ritual in that order. The ranking belongs to the Doomsday policy. |
| Forge `DeckManaBaseTest` | Brainstorm is a castable blue baseline in Birds of Paradise/Explore and Thought-Knot Seer color-availability checks. The shared deck helper adds Brainstorm for other deck-repair tests. The outcomes concern the deck's colors and uncastable counts. |

## Verification and reproduction

The upstream run used pristine Git archives, private offline Maven caches and
private JVM homes, with no adapters. XMage reported three passes, and Forge
reported four. Every archived regular file matched after each build. The
Rust batch passed seven tests, including both policy cases in one harness
test and the existing cantrip, private-library and fetch regressions. The
first Rust attempt used the recording schema for the scenario and stopped
after the first successful play selection. The accepted rerun uses scenario
schema 5 and verifies recording schema 59.
[First Rust run](originals-raw/rust-initial-cargo.log.gz) · [Accepted Rust run](originals-raw/rust-verified-cargo.log.gz)

All builds took the common Git `magic-ai-serial-build.lock`. Display sockets,
the desktop session bus and graphical runtime variables were unset. The
JVM reports confirm headless mode. This run used no desktop windows,
workspace changes or global input. The larger build trees and raw build logs
are retained in the artifact directory named in the receipt.
[Test focus policy](../TEST_FOCUS_POLICY.md)

```sh
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/card04-card22-originals-XXXXXX")
tools/card04-card22/run-originals.sh "$run/xmage" xmage
tools/card04-card22/run-originals.sh "$run/forge" forge

mkdir "$run/cargo-home" "$run/rust"
cp -a --reflink=auto "${CARGO_HOME:-$HOME/.cargo}/registry" "$run/cargo-home/"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_HOME="$run/cargo-home" CARGO_TARGET_DIR="$run/target"
export MAGIC_CANTRIP_POLICY_OUTPUT="$run/rust"
build_lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
flock "$build_lock" cargo test --locked --offline -j 1 -p mtg-runner \
  --test cantrip_original_policy --test cantrips --test private_library --test cantrip_fetch
```

The earlier authored cantrip, replacement and fetch comparisons retain their
original scope. The R01 terminal cleanup discrepancy is still recorded.
CARD04, CARD22 and Q02 remain at their existing qualification gates,
including independent review and production-admitted Session evidence.
[Earlier validation](VALIDATION.md) · [Continuations](CONTINUATIONS.md) · [Fetch interference](FETCH_INTERFERENCE.md) · [R01 disposition](../r01/REPORT.md)
