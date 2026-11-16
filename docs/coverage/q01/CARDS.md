# Q01 — Featured Izzet qualification audit

All 32 names and every Oracle line are retained below. **No card is qualified.**
Existing code, tests and bounded native comparisons are evidence candidates, not whole-card acceptance.
Pinned complete reference implementations, hashes and rule paragraphs are in `audit.json`.

Every CARD also requires P03 legal bot/human decisions, both perspectives, exact replay, stale/illegal-choice atomicity,
pinned build identity and original-case dispositions. These obligations apply even if no new Rust primitive is needed.

Replacement, layers and off-mirror targeting gaps remain required by whole-card acceptance. They are not waived
because no registered opponent produces them. Historical S01 availability/legality remains unresolved.

## CARD01 — Abrade

Oracle `f9db72dc-9a5b-48a4-a86e-7464d9a2166a`; {1}{R} Instant.

> Choose one —
> • Abrade deals 3 damage to target creature.
> • Destroy target artifact.

**Required checks:** Both modes and illegal mode/target atomicity; Abrade artifact removal detaches Cutter, creature damage uses current prowess/equipment toughness; lost target never switches mode.

**Missing/partial primitive blockers:** M04, M05, M06, M07; P03 validates shared decisions.

**Bounded review:** Eleven exact XMage/Forge/Rust modal projections including original mode callbacks; Rust rules, policy and replay tests; whole-card certification pending

**Remaining review gaps (retained verbatim):**

- continuous color/type changes and dependencies
- general targeting restrictions, protection and hexproof
- replacement effects, prevention and regeneration
- cost modification and mana abilities during casting
- uncounterable spells and spell copies
- complete deck interaction qualification

**Rules:** 601.2b, 601.2c, 608.2b, 701.8.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/a/Abrade.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `b122ca96bc1b36e16b73a438cefd8af275db38532d9a1efa3d80a5740183a878`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/a/abrade.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `32f5de563702438651e5b7472b27cc7a19ac5c2dfb9a62aeb3d5f8cd02856d5e`.

**Existing evidence/source anchors:**

- `artifacts/differential/modals-comparison.json` (historical bounded evidence; existing).
- `artifacts/modals-replays/manifest.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/modals.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/modals.rs` (source/test/reference only; existing).
- `data/references/modals-fixtures.json` (source/test/reference only; existing).
- `fixtures/modals` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiModalAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiModalAdapterTest.java` (source/test/reference only; existing).
- `tools/test_differential.py` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- No literal-name original test found; mechanic-level applicability search remains required.

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD02 — Bloodstained Mire

Oracle `fc0707c7-d504-4ccf-a0d2-3eb6e26e7a57`;  Land.

> {T}, Pay 1 life, Sacrifice this land: Search your library for a Swamp or Mountain card, put it onto the battlefield, then shuffle.

**Required checks:** Pay tap/life/sacrifice before responses; search Swamp or Mountain (Volcanic/Falls via Mountain); legal failure to find still shuffles; Wasteland response sees sacrificed source; Falls enters tapped then surveils.

**Missing/partial primitive blockers:** M05, M07, M08; P03 validates shared decisions.

**Bounded review:** unverified

**Remaining review gaps (retained verbatim):**

- triggered abilities
- search restrictions
- replacement and entry effects
- shared Java differential comparison

**Rules:** 601.2h, 602.2, 701.23, 701.24.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/b/BloodstainedMire.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `ad7b75c9e75559f73faa1cc900cf37d2c8469abdb53952ca03d462e19973c98b`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/b/bloodstained_mire.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `24c8517b9bc01b91a1c51158285fdbb01a71660b03dc0c1df23ea272d7a7b18a`.

**Existing evidence/source anchors:**

- `artifacts/differential/fetch-comparison.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/fetchlands.rs` (source/test/reference only; existing).
- `crates/mtg-replay/src/rules.rs` (source/test/reference only; existing).
- `data/references/dual-land-fixtures.json` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/sets/BoosterGenerationTest.java`: testFateReforged; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: ['@Ignore // debug only: collect info about cards in boosters, see https://github.com/magefree/mage/issues/8081', '@Ignore // debug only'].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloComboTest.java`: aWorkingOmniscienceWithAWinCardInHandIsAConfidentWin; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloGraveyardLandsTest.java`: aDredgeOneLanderWithACastableLootingIsKeptButNotWithoutOne; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/deck/DeckRecognizerTest.java`: testMoxfieldFoilCardLineIsImportedAsFoil; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

**Applicability:** Land play is a special action, not casting; spell modes/alternate spell costs N/A. Mana abilities do not use stack. Printed nonmana abilities still use stack.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD03 — Boomerang Basics

Oracle `acd881eb-f3b4-4174-9fc2-e3c7c213886b`; {U} Sorcery — Lesson.

> Return target nonland permanent to its owner's hand. If you controlled that permanent, draw a card.

**Required checks:** Sorcery timing; nonland includes artifacts, Class and tokens; use controller before bounce but return to owner; stolen Drake draws only for controller; token ceases, Class reentry resets; illegal target prevents draw.

**Missing/partial primitive blockers:** M03, M04, M05; P03 validates shared decisions.

**Bounded review:** Five Rust card tests plus core transaction, replay and policy coverage; three shared scenarios agree with pinned XMage and Forge, including intermediate states and actual private selection callbacks where applicable

**Remaining review gaps (retained verbatim):**

- general permanent types and token zone changes
- target protection and zone-change replacement
- draw replacement/prevention
- full scoped matchup and legal decision coverage

**Rules:** 400.7, 608.2b, 608.2h, 704.5d.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/b/BoomerangBasics.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `41f08922e0690da4aa3712c34039061bc83adbd7b37bfb0837add0b0c224c2b9`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/b/boomerang_basics.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `7f71e290bdac2fc4dc3d26e325cf16aece3b3b47dbd8a322caf5b5feafc3f5bc`.

**Existing evidence/source anchors:**

- `artifacts/differential/lessons-comparison.json` (historical bounded evidence; existing).
- `artifacts/lesson-replays/manifest.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/boomerang_basics.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/resolution.rs` (source/test/reference only; existing).
- `crates/mtg-replay/src/rules.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/self_play.rs` (source/test/reference only; existing).
- `data/references/lesson-fixtures.json` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiLessonAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiLessonAdapterTest.java` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `forge-gui-desktop/src/test/java/forge/ai/StormGoldfishTest.java`: ; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD04 — Brainstorm

Oracle `36cd2364-d113-47d1-b2c4-b088d9eb88dd`; {U} Instant.

> Draw three cards, then put two cards from your hand on top of your library in any order.

**Required checks:** Three sequential draws then choose/order two from whole hand, including drawn cards; short/empty library and terminal draw loss defer SBAs until resolution completes; Bauble/fetch changes top before or after, never leaks opponent hand.

**Missing/partial primitive blockers:** M05; P03 validates shared decisions.

**Bounded review:** unverified

**Remaining review gaps (retained verbatim):**

- draw replacement effects
- full scoped interaction qualification; terminal XMage cleanup difference remains recorded

**Rules:** 121.2, 401.4, 608.2, 704.4.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/b/Brainstorm.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `71f2f0b8a48fa27aa3c9eb745c2ac34fae6c286c09ec10f580ed02468efdc00c`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/b/brainstorm.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `8a50afb3cb15223e9ae0a2bb9e1eabe575e4b04925b252dc2dff18bb7f47499e`.

**Existing evidence/source anchors:**

- `artifacts/differential/cantrips-comparison.json` (historical bounded evidence; existing).
- `artifacts/differential/cantrips-terminal-diagnosis.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/cantrips.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/cantrips.rs` (source/test/reference only; existing).
- `data/references/cantrip-fixtures.json` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiCantripAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiCantripAdapterTest.java` (source/test/reference only; existing).
- `tools/test_differential.py` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/MiracleTest.java`: testMiracleWillWorkFromHand; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/single/ltr/GlamdringTest.java`: enoughCardsInGraveyardToCastInGarruksWake; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/single/m3c/BarrowgoyfTest.java`: test_Simple_CantReturn; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/triggers/RadCounterTriggerTest.java`: test_Fallout_3_Multiple_Turns; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/decks/importer/DecDeckImportTest.java`: testImport; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/AiReportScenarioTest.java`: ; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloComboTest.java`: cheatingSpellPutsTheWinCardIntoPlayNotALand, comboPiecesAreNotRemovedFromTheDeckWhenFlatMcIsOn, cantripsAreToldApartFromLootingAndOtherSpells, aWorkingOmniscienceWithAWinCardInHandIsAConfidentWin; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloDiscardTargetTest.java`: mindTwistDoesNotTargetItselfForRandomDiscard, selectiveDiscardCanStillTargetItselfForReanimatorFuel; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloGraveyardLandsTest.java`: aDredgeOneLanderWithACastableLootingIsKeptButNotWithoutOne; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloNamedDiscardTest.java`: aCardWithDiscardMeIsNamedAgainstItself, anOrdinaryHandIsNotThrownAwayByItself, withNothingSeenTheMostCommonNonlandCardOfTheirDeckIsNamed, anEmptyOrSingleCardHandIsNotWorthIt, theHeuristicsNowApproveCabalTherapyAgainstAHandOfSeveralCards; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

First 10 of 15 literal-name candidate files shown; complete paths/methods/disabled markers and hashes in audit.json. Common land/Bolt mentions are not necessarily direct tests.

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD05 — Consign to Memory

Oracle `16c39265-72d9-4c86-a961-8dd38ff9adcd`; {U} Instant.

> Replicate {1} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)
> Counter target triggered ability or colorless spell.

**Required checks:** Counter triggered ability OR colorless spell, never ordinary activated fetch/Wasteland/Karakas/Bauble/Class/equip ability; replicate trigger can itself be Consigned; copies retarget independently, persist if original gone, are not cast for flurry/prowess.

**Missing/partial primitive blockers:** M04, M06, M07, M08, M09; P03 validates shared decisions.

**Bounded review:** unverified

**Remaining review gaps (retained verbatim):**

- multiple/granted replicate instances and nonmana costs
- casting copies of cards and permanent spell copies
- continuous color changes, protection and target-changing effects
- upstream stale exile-container mismatch retained in diagnosis
- full-card and complete-deck qualification

**Rules:** 603.3, 707.10, 702.56, 608.2b.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/c/ConsignToMemory.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `876d63e3cc5268f8cc8aebc4409d59adfbea80232151d154cf98d69490dce445`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/c/consign_to_memory.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `bbeaa1aea9a5797657114bcdb51606f2dd08e8e621ad302be07cd7c8a62cd63d`.

**Existing evidence/source anchors:**

- `artifacts/differential/replicate-authoritative-zones-comparison.json` (historical bounded evidence; existing).
- `artifacts/differential/replicate-comparison.json` (historical bounded evidence; existing).
- `artifacts/differential/replicate-zone-resolution.json` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml` (historical bounded evidence; existing).
- `artifacts/replicate-replays/manifest.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/replicate.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/replicate.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/replicate.rs` (source/test/reference only; existing).
- `data/references/replicate-fixtures.json` (source/test/reference only; existing).
- `fixtures/replicate` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiReplicateAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiReplicateAdapterTest.java` (source/test/reference only; existing).
- `tools/test_differential.py` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java`: testCopyCardWithReplicate, testCopyCardWithReplicateAgainstChalice; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloSpecialActionTest.java`: aCopyOfACounterspellGoesForAnotherSpell; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloStifleTest.java`: stiflenoughtPiecesAreReadFromTheCards, aDreadnoughtWithAConsignAndTwoLandsIsAHandWorthKeeping, theDreadnoughtIsCastWithAConsignInHand, theDreadnoughtWaitsForTheSecondLandWithAConsign, theConsignIsHeldWhileTheDreadnoughtIsInHand; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloTimingTest.java`: aLoneVialStaysOnTheBestNumber; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

**Existing original dispositions (unchanged, not rerun):**

- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCardWithReplicateAgainstChalice`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testAngelsGrace`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCard`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCardButDontCast`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopiedCardWithTwoGrantedReplicateAbilities`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCardWithReplicate`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testImprint`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testSilence`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testSimultaneousCardCopiesKeepReplicatePaymentsIndependent`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD06 — Cori-Steel Cutter

Oracle `46b1a169-bc32-47bf-b379-fa0c3d13878f`; {1}{R} Artifact — Equipment.

> Equipped creature gets +1/+1 and has trample and haste.
> Flurry — Whenever you cast your second spell each turn, create a 1/1 white Monk creature token with prowess. You may attach this Equipment to it. (Whenever you cast a noncreature spell, the token gets +1/+1 until end of turn.)
> Equip {1}{R}

**Required checks:** Equip at sorcery speed to controlled creature; flurry counts second spell on either turn incl countered spells, not copies; optional attach independent of source removal; existing tokens prowess on noncreature cast, new Monk not retroactively; trample/haste and cleanup; bounce/destroy/control exchange detach legality.

**Missing/partial primitive blockers:** M04, M06, M08; P03 validates shared decisions.

**Bounded review:** Ten Rust card tests, five core transaction/cleanup tests, six replay fixtures and two reproducible self-play scenarios; six shared scenarios agree with pinned XMage and Forge including counts, token/attachment state and flurry/prowess boundaries

**Remaining review gaps (retained verbatim):**

- general continuous layers and Equipment animation
- token copying, creation replacement and zone-change event observers
- protection and attachment restrictions
- additional combat/type changes and full scoped matchup coverage

**Rules:** 301.5, 702.6, 702.19, 702.108, 603.3b.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/c/CoriSteelCutter.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `b5dfef3b81079fdda2fd97637933aa37713d96224a0aceff8224d9682672fdf1`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/c/cori_steel_cutter.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `4ab3721c10bfc9fbc44f6d511a45b2011df48247a1c0ffba3d26cb140858cf0f`.

**Existing evidence/source anchors:**

- `artifacts/cutter-replays/manifest.json` (historical bounded evidence; existing).
- `artifacts/differential/cutter-comparison.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/cutter.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/characteristics.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/equipment.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/triggers.rs` (source/test/reference only; existing).
- `crates/mtg-replay/src/rules.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/self_play.rs` (source/test/reference only; existing).
- `data/references/cutter-fixture.json` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiCutterAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiCutterAdapterTest.java` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- No literal-name original test found; mechanic-level applicability search remains required.

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD07 — Daze

Oracle `70486bee-6ee7-41ea-b834-8caf4699302b`; {1}{U} Instant.

> You may return an Island you control to its owner's hand rather than pay this spell's mana cost.
> Counter target spell unless its controller pays {1}.

**Required checks:** Alternative Island return includes Volcanic/Falls, not only basic Island; opponent may activate mana to pay one during resolution; costs remain if countered; returning tapped land legal; Consign cannot counter a colored Daze; last-life and terminal timing recorded.

**Missing/partial primitive blockers:** M02, M05, M06, M07; P03 validates shared decisions.

**Bounded review:** Rust rules/replay tests and two shared XMage/Forge after-alternative-cast, payment-request and final projections

**Remaining review gaps (retained verbatim):**

- additional costs and cost increases/reductions with alternative costs
- general mana abilities during casting
- uncounterable spells and replacement effects
- continuous land type/control changes
- return-to-hand and mana-ability triggers
- complete intermediate legal-decision comparisons

**Rules:** 118.9, 601.2, 608.2, 701.6.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/d/Daze.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `1e5192d6045400625f1cf7a6842cc763ffec1f342c6b7c0e2743d5c9320ee389`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/d/daze.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `a84057878faa6337acc5f3d294f48a88e96cb6af012bfa467c4435e9a6d08a2d`.

**Existing evidence/source anchors:**

- `artifacts/daze-replays/manifest.json` (historical bounded evidence; existing).
- `artifacts/differential/daze-comparison.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/daze.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/casting.rs` (source/test/reference only; existing).
- `crates/mtg-replay/src/rules.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/self_play.rs` (source/test/reference only; existing).
- `fixtures/daze/dazeDeclined.json` (source/test/reference only; existing).
- `fixtures/daze/dazePaidWithLandMana.json` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiDazeAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiDazeAdapterTest.java` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloGraveyardLandsTest.java`: aDredgeOneLanderWithACastableLootingIsKeptButNotWithoutOne; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloStifleTest.java`: stiflenoughtPiecesAreReadFromTheCards, aDreadnoughtWithAStifleAndTwoLandsIsAHandWorthKeeping; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloStrategyTest.java`: dazeCountersLethalBurnWhenTheOpponentCannotPay; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD08 — Dragon's Rage Channeler

Oracle `0c016ccc-a341-4b76-87ba-69c639d2746d`; {R} Creature — Human Shaman.

> Whenever you cast a noncreature spell, surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
> Delirium — As long as there are four or more card types among cards in your graveyard, this creature gets +2/+2, has flying, and attacks each combat if able.

**Required checks:** Noncreature cast triggers before spell resolves, including countered spell; Consign can counter surveil trigger; four distinct graveyard types recompute on fetch/Bauble sacrifice, surveil and Talent return; prowess cleanup/attack requirement/flying after type loss; no trigger on copies.

**Missing/partial primitive blockers:** M06, M08, M09; P03 validates shared decisions.

**Bounded review:** Rust rules, policy and replay tests; three shared Channeler scenarios agree with pinned XMage and Forge, including trigger checkpoints, private surveil request and combat legality; original XMage delirium baseline passes

**Remaining review gaps (retained verbatim):**

- general continuous layers, dependencies, type and control changes
- ability removal and trigger suppression/multiplication
- copied spells and non-hand casting permissions
- general graveyard exile/replacement effects
- attack costs and interacting attack restrictions/requirements
- full scoped matchup and legal decision coverage

**Rules:** 603.3, 701.25, 613.1, 508.1d.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/d/DragonsRageChanneler.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `f999d2e3d8f90a503c9a53587100e599f85332c2d33a9669a67b19d1e695760e`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/d/dragons_rage_channeler.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `000039755c6f0af197fd5b0c82581cbcffd4a3dfd2b9dcba0dfb0b9138a24e70`.

**Existing evidence/source anchors:**

- `artifacts/channeler-replays/manifest.json` (historical bounded evidence; existing).
- `artifacts/differential/channeler-comparison.json` (historical bounded evidence; existing).
- `artifacts/reference-tests/xmage-delirium-baseline-result.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/channeler.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/characteristics.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/triggers.rs` (source/test/reference only; existing).
- `crates/mtg-replay/src/rules.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/self_play.rs` (source/test/reference only; existing).
- `data/references/channeler-fixture.json` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiChannelerAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiChannelerAdapterTest.java` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- No literal-name original test found; mechanic-level applicability search remains required.

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD09 — Flooded Strand

Oracle `f3c7af78-a77d-4134-82a2-a5ce84285a84`;  Land.

> {T}, Pay 1 life, Sacrifice this land: Search your library for a Plains or Island card, put it onto the battlefield, then shuffle.

**Required checks:** As CARD02 but search Plains or Island: Volcanic/Falls via Island; no Plains registered; failure to find legal, shuffle mandatory; preserve name-specific original dispositions.

**Missing/partial primitive blockers:** M05, M07, M08; P03 validates shared decisions.

**Bounded review:** unverified

**Remaining review gaps (retained verbatim):**

- triggered abilities
- search restrictions
- replacement and entry effects
- full legal-choice and random-outcome comparisons

**Rules:** 602.2, 701.23, 701.24.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/f/FloodedStrand.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `43c7e8e23621978279daef2a7d10a6697753a4bd309192baf3a8a652f1c1475e`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/f/flooded_strand.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `8f7ace5f0eb307d318c8953de57017a1b0dca7b17ced1dc076ff8560282b8d9c`.

**Existing evidence/source anchors:**

- `artifacts/differential/fetch-comparison.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/fetchlands.rs` (source/test/reference only; existing).
- `crates/mtg-replay/src/rules.rs` (source/test/reference only; existing).
- `data/references/dual-land-fixtures.json` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiFetchAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiFetchAdapterTest.java` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/cards/control/ItThatBetraysTest.java`: testPermanentControlEffect, testExileItThatBetraysEffect; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/single/znr/YasharnImplacableEarthTest.java`: cantPayLifeToActivate; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/sets/BoosterGenerationTest.java`: testFateReforged; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: ['@Ignore // debug only: collect info about cards in boosters, see https://github.com/magefree/mage/issues/8081', '@Ignore // debug only'].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloComboTest.java`: aWorkingOmniscienceWithAWinCardInHandIsAConfidentWin; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloDredgeLineTest.java`: ; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloGraveyardLandsTest.java`: aDredgeOneLanderWithACastableLootingIsKeptButNotWithoutOne; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/simulation/SpellAbilityPickerSimulationTest.java`: testPithingNeedlePreventsAbilitiesFromBeingChosen; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

**Applicability:** Land play is a special action, not casting; spell modes/alternate spell costs N/A. Mana abilities do not use stack. Printed nonmana abilities still use stack.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD10 — Flow State

Oracle `e7194bca-0cf4-4a86-8b84-d2f9219a08b3`; {1}{U} Sorcery.

> Look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order. If there is an instant card and a sorcery card in your graveyard, instead put two of them into your hand and the rest on the bottom of your library in any order.

**Required checks:** Look at up to three; put one or two (if BOTH instant and sorcery already in graveyard at resolution) into hand, rest ordered bottom; Flow State itself is still on stack; not a draw, so draw replacement does not apply; short library and private partition atomicity.

**Missing/partial primitive blockers:** M05, M06; P03 validates shared decisions.

**Bounded review:** Five Rust card tests plus core transaction, replay and policy coverage; three shared scenarios agree with pinned XMage and Forge, including intermediate states and actual private selection callbacks where applicable

**Remaining review gaps (retained verbatim):**

- continuous graveyard type changes
- replacement effects on library/hand zone changes
- full scoped matchup and legal decision coverage

**Rules:** 400.7, 401.4, 608.2h, 121.5.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/f/FlowState.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `3c6cf6a78b717af8971c22b425373b490efeb746c720ac1f0842e3ac663d0322`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/f/flow_state.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `7a9194e7815780e6defb9c53a356411a4fe1c71c594fbf0b4eb3152c249a4fd1`.

**Existing evidence/source anchors:**

- `artifacts/differential/lessons-comparison.json` (historical bounded evidence; existing).
- `artifacts/lesson-replays/manifest.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/flow_state.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/resolution.rs` (source/test/reference only; existing).
- `crates/mtg-replay/src/rules.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/self_play.rs` (source/test/reference only; existing).
- `data/references/lesson-fixtures.json` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiLessonAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiLessonAdapterTest.java` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- No literal-name original test found; mechanic-level applicability search remains required.

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD11 — Force of Negation

Oracle `ac2173f9-f223-440a-9231-fd98762bdc6f`; {1}{U}{U} Instant.

> If it's not your turn, you may exile a blue card from your hand rather than pay this spell's mana cost.
> Counter target noncreature spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard.

**Required checks:** Normal cost on own turn; pitch another blue card only outside own turn; only noncreature spell (Cutter, Talent, Bauble allowed, Drake not); exile only if countered this way, copies cease; ordinary/copy and terminal outcomes independent.

**Missing/partial primitive blockers:** M02, M05, M06, M07, M09; P03 validates shared decisions.

**Bounded review:** Rust rules/replay/policy tests and five pinned Java scenarios; full card validation pending

**Remaining review gaps (retained verbatim):**

- color indicators, devoid and continuous color-changing effects
- additional costs and cost increases/reductions
- general mana abilities during casting
- uncounterable spells and replacement effects
- spell copies and characteristic changes on the stack
- exile replacement effects and triggers
- complete intermediate legal-decision comparisons

**Rules:** 118.9, 601.2, 701.6, 707.10.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/f/ForceOfNegation.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `ee323202e44137232d65eb7b8b741582719ce67d5a6c86ff60441b8e0c0fa82e`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/f/force_of_negation.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `3192c07dec13fa5105b53a8d7ac367fe3970455f18b0ec981f78b5734b075b2c`.

**Existing evidence/source anchors:**

- `artifacts/differential/negation-comparison.json` (historical bounded evidence; existing).
- `artifacts/negation-replays/manifest.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/force_of_negation.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/casting.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/negation.rs` (source/test/reference only; existing).
- `data/references/negation-fixtures.json` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiNegationAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiNegationAdapterTest.java` (source/test/reference only; existing).
- `tools/test_differential.py` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/cards/single/tdm/MistriseVillageTest.java`: ; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloComboTest.java`: aWorkingOmniscienceWithAWinCardInHandIsAConfidentWin; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD12 — Force of Will

Oracle `956381ba-6d37-4a8a-846c-bad79222dbee`; {3}{U}{U} Instant.

> You may pay 1 life and exile a blue card from your hand rather than pay this spell's mana cost.
> Counter target spell.

**Required checks:** Pay one life AND exile another blue card instead of mana; cannot exile casting spell or pay unavailable life; paying last life loses at next SBA before resolution; counter colored/colorless spell but not ability; retain Forge terminal-stack discrepancy.

**Missing/partial primitive blockers:** M02, M05, M06, M07, M09; P03 validates shared decisions.

**Bounded review:** Rust rules/replay tests and three pinned Java scenarios; two full projections match, last-life case differs only in Forge terminal stack cleanup

**Remaining review gaps (retained verbatim):**

- color indicators, devoid and continuous color-changing effects
- additional costs and cost increases/reductions
- general mana abilities during casting
- uncounterable spells and replacement effects
- life-payment restrictions and life-loss triggers
- exile replacement effects and triggers
- complete intermediate legal-decision comparisons

**Rules:** 118.4, 118.9, 601.2, 704.5a.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/f/ForceOfWill.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `2865f28f86be162fe5ecb2ea61db539892a4e4552cba84f00d30cb7d0ac5251a`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/f/force_of_will.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `3c26f51d29fd0e7e72cbb80712f2401a1328f6a73fb3f94f1e0ce2a0c15af56d`.

**Existing evidence/source anchors:**

- `artifacts/differential/force-comparison.json` (historical bounded evidence; existing).
- `artifacts/force-replays/manifest.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/force_of_will.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/casting.rs` (source/test/reference only; existing).
- `crates/mtg-replay/src/rules.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/self_play.rs` (source/test/reference only; existing).
- `fixtures/force/forceCountersBolt.json` (source/test/reference only; existing).
- `fixtures/force/forceIsCountered.json` (source/test/reference only; existing).
- `fixtures/force/forcePaysLastLife.json` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiForceAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiForceAdapterTest.java` (source/test/reference only; existing).
- `tools/test_differential.py` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/FlashbackTest.java`: testSnapcasterMageSpellWithAlternateCost; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/counterspell/ForceOfWillTest.java`: testWithBlueCardsInHand, testWithRedCardsInHand, testWithLavinia, testWithBoromir; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloComboTest.java`: aWorkingOmniscienceWithAWinCardInHandIsAConfidentWin; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloGraveyardLandsTest.java`: aDredgeOneLanderWithACastableLootingIsKeptButNotWithoutOne; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloStifleTest.java`: stiflenoughtPiecesAreReadFromTheCards; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloStrategyTest.java`: forceOfWillStopsLethalBurnForItsAlternativeCost, keepsForceOfWillAndTheCardAgainstHarmlessBurn, forceOfWillCountersABigSpellWithoutMana, paysManaForForceOfWillWhenItHasTheMana; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/card/CardEditionCollectionCardMockTestCase.java`: testGetTheLatestOfAllTheOriginalEditionsOfCardsInPoolWithOriginalSets, testGetTheLatestOfAllTheOriginalEditionsOfCardsInPoolWithLatestArtSets; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD13 — Gilded Drake

Oracle `7f06c098-6482-4bf3-a9a1-110d6d5b5703`; {1}{U} Creature — Drake.

> Flying
> When this creature enters, exchange control of this creature and up to one target creature an opponent controls. If you don't or can't make an exchange, sacrifice this creature. This ability still resolves if its target becomes illegal.

**Required checks:** Flying combat; entry optional zero-or-one opponent creature target; exchange all or nothing, otherwise sacrifice Drake; unusual illegal-target resolution need exact Oracle handling; Orb suppresses entry trigger so no sacrifice/exchange; stolen token/Cutter attachment and summoning readiness.

**Missing/partial primitive blockers:** M04, M06, M08; P03 validates shared decisions.

**Bounded review:** Eleven exact shared XMage/Forge/Rust projections and original target callbacks; Rust rules/replay/policy tests pass; whole-card qualification pending

**Remaining review gaps (retained verbatim):**

- permanent/spell copies and timestamp-dependent control layers
- upstream-disabled Gilded Drake copy exchange case (mage issue 8742)
- continuous type/ability changes and general control restrictions
- protection, hexproof, replacement and death-trigger interactions
- creature-entry watchers on other permanents and simultaneous entry events
- full deck interaction and qualification

**Rules:** 701.12, 608.2b, 603.6a, 302.6.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/g/GildedDrake.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `02ed01b0440097cc7b0527603e1b9f8ce89b5ca9ceea4232ac39e15a4f8e2431`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/g/gilded_drake.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `6584c880c1d20cf8ac7f44d3b8b8711cc5626909738f2de43fb079480e48f8eb`.

**Existing evidence/source anchors:**

- `artifacts/control-replays/manifest.json` (historical bounded evidence; existing).
- `artifacts/differential/control-comparison.json` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/xmage-control-baseline-result.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/control.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/control.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/control.rs` (source/test/reference only; existing).
- `data/references/control-fixtures.json` (source/test/reference only; existing).
- `fixtures/control` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiControlAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiControlAdapterTest.java` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java`: testExchangeAnCopyEffect, testDrakeSacrificedIfNoExchangeHappens, testGildedDrakeCopyExchange; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: ['@Ignore'].
- `Mage.Tests/src/test/java/org/mage/test/cards/copy/CleverImpersonatorTest.java`: testCopyGildedDrake; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

**Existing original dispositions (unchanged, not rerun):**

- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testOneTargetBecomesIllegal2`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testRestrictionEffect`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testOneSideExchange`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testInteractionWithOtherChangeControlEffect`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testDrakeSacrificedIfNoExchangeHappens`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testGildedDrakeCopyExchange`: skipped; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testExchangeAnCopyEffect`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testOneTargetBecomesIllegal`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testSimpleExchange`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD14 — Hydroblast

Oracle `b94c0336-2ca8-4bb1-bb1f-e9babd1826ad`; {U} Instant.

> Choose one —
> • Counter target spell if it's red.
> • Destroy target permanent if it's red.

**Required checks:** Choose counter spell or destroy permanent; any color legal at selection, red checked at resolution (differs from Red Elemental Blast); own spell/permanent legal; Otter is red, Monk white, Drake blue; lost target cannot retarget.

**Missing/partial primitive blockers:** M02, M04, M05, M06, M07; P03 validates shared decisions.

**Bounded review:** Eleven exact XMage/Forge/Rust modal projections including original mode callbacks; Rust rules, policy and replay tests; whole-card certification pending

**Remaining review gaps (retained verbatim):**

- continuous color/type changes and dependencies
- general targeting restrictions, protection and hexproof
- replacement effects, prevention and regeneration
- cost modification and mana abilities during casting
- uncounterable spells and spell copies
- complete deck interaction qualification

**Rules:** 601.2b, 601.2c, 608.2b.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/h/Hydroblast.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `4677c3fc3595041447746d3e2eb6a189f85c7f8e07cca53cda4c61e2b01f7519`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/h/hydroblast.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `484ef87315027825f5feb42cdc6b70205e97efe5b7003036fdaf3b92e593af5e`.

**Existing evidence/source anchors:**

- `artifacts/differential/modals-comparison.json` (historical bounded evidence; existing).
- `artifacts/modals-replays/manifest.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/modals.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/modals.rs` (source/test/reference only; existing).
- `data/references/modals-fixtures.json` (source/test/reference only; existing).
- `fixtures/modals` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiModalAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiModalAdapterTest.java` (source/test/reference only; existing).
- `tools/test_differential.py` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- No literal-name original test found; mechanic-level applicability search remains required.

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD15 — Island

Oracle `b2c6aa39-2d2a-459c-a555-fb48ba993373`;  Basic Land — Island.

> ({T}: Add {U}.)

**Required checks:** Basic Island grants blue intrinsic mana without stack; normal once-per-turn land play; counts as Island for Daze/fetch, not nonbasic for Price/Wasteland; pool empties each step/phase; can pay within casting/resolution without premature priority.

**Missing/partial primitive blockers:** M06, M07; P03 validates shared decisions.

**Bounded review:** unverified

**Remaining review gaps (retained verbatim):**

- continuous type/ability changing effects
- mana abilities during spell payment

**Rules:** 305.2, 305.6, 605.1a, 106.4.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage/src/main/java/mage/cards/basiclands/Island.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `5a9765a9f49e22aa89884834780c0cd7c8e2cc8696daab1d841fd13f40c58c96`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/i/island.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `e590434de75aa3e39a03555d0c91788cdabe37f5fdf91ce7c1a189c79f4cade6`.

**Existing evidence/source anchors:**

- `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.ReplicateTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.counterspell.CounterspellTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.library.SurveilTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/damage.rs` (source/test/reference only; existing).
- `crates/mtg-core/tests/turns.rs` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/AI/basic/CastAlternateCastingCostsTest.java`: testEvoke; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: ['@Ignore // AI only gets the cast ability yet, but does always say yes to use evoke by default'].
- `Mage.Tests/src/test/java/org/mage/test/AI/basic/CastCreaturesTest.java`: testCast4Creature, testCast4Creature2; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: ['@Ignore'].
- `Mage.Tests/src/test/java/org/mage/test/AI/basic/CopyAITest.java`: test_CloneChoose_Manual, test_CloneChoose_AI_Simulation_MostValueableFromOwn, test_CloneChoose_AI_Simulation_MostValueableFromOpponent, test_CopyTarget_Manual, test_CopyTarget_AI_Simulation_MostValueableFromOwn, test_CopyTarget_AI_Simulation_MostValueableFromOpponent, test_CopyTarget_AI_Response_MostValueableFromOwn, test_CopyTarget_AI_Response_MostValueableFromOpponent; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/AI/basic/GainControlAITest.java`: test_GainControl_Manual, test_GainControl_AI_Single, test_GainControl_AI_MostValuable; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/AI/basic/SimulationPerformanceAITest.java`: test_ElderDeepFiend_TooManyUpToChoices; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: ['@Ignore // enable after triggered supported or need performance test', '@Ignore // enable after triggered supported or need performance test', '@Ignore // enable after triggered supported or need performance test', '@Ignore // enable after triggered supported or need performance test', '@Ignore // enable after triggered supported or need performance test', '@Ignore("too many failures on CI")', '@Ignore // TODO: enable and fix random error with too many sim nodes (depends on machine performance?)'].
- `Mage.Tests/src/test/java/org/mage/test/AI/basic/SimulationTriggersAITest.java`: test_DeepglowSkate_MustBeSimulated, test_DeepglowSkate_PerformanceOnTooManyChoices; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: ['@Ignore'].
- `Mage.Tests/src/test/java/org/mage/test/AI/basic/TargetStackObjectByAITest.java`: test_TargetStack_Manual, test_TargetStack_ChooseByAI, test_TargetStack_PlayByAI; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/AI/basic/TargetsAreChosenTest.java`: testFrostBreath1, testFrostBreath2, testFrostBreath3, testRewind; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: ["@Ignore  // counter spells don't seem to be cast by AI"].
- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/activated/ChaosWandTest.java`: testChaosWant; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/activated/EquipAbilityTest.java`: testEquipFallsOff; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

First 10 of 802 literal-name candidate files shown; complete paths/methods/disabled markers and hashes in audit.json. Common land/Bolt mentions are not necessarily direct tests.

**Existing original dispositions (unchanged, not rerun):**

- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/counterspell/CounterspellTest.java` / `testCopyCounterToCounter`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.counterspell.CounterspellTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/counterspell/CounterspellTest.java` / `testCopyCounterToCounterExile`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.counterspell.CounterspellTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/counterspell/CounterspellTest.java` / `testCopyCounterToCounterGraveyard`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.counterspell.CounterspellTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/counterspell/CounterspellTest.java` / `testCounterSplitSpell`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.counterspell.CounterspellTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testOneTargetBecomesIllegal2`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testRestrictionEffect`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testOneSideExchange`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testInteractionWithOtherChangeControlEffect`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testDrakeSacrificedIfNoExchangeHappens`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testGildedDrakeCopyExchange`: skipped; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testExchangeAnCopyEffect`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testOneTargetBecomesIllegal`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testSimpleExchange`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/ReplicateTest.java` / `testReplicate_AI`: skipped; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.ReplicateTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/ReplicateTest.java` / `testReplicate2Times`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.ReplicateTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/ReplicateTest.java` / `testMultipleInstancesReplicate`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.ReplicateTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/ReplicateTest.java` / `testReplicate1Time`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.ReplicateTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/ReplicateTest.java` / `testReplicate_User`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.ReplicateTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/ReplicateTest.java` / `testNotReplicate`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.ReplicateTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/ReplicateTest.java` / `testReplicateProperlyGranted`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.ReplicateTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCardWithReplicateAgainstChalice`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testAngelsGrace`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCard`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCardButDontCast`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopiedCardWithTwoGrantedReplicateAbilities`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCardWithReplicate`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testImprint`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testSilence`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testSimultaneousCardCopiesKeepReplicatePaymentsIndependent`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/library/SurveilTest.java` / `Surveil2_TopYard`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.library.SurveilTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/library/SurveilTest.java` / `SurveilX_two_Yard`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.library.SurveilTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/library/SurveilTest.java` / `SurveilX_one_Yard`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.library.SurveilTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/library/SurveilTest.java` / `Surveil2_TopTop`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.library.SurveilTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/library/SurveilTest.java` / `Surveil2_YardYard`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.library.SurveilTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/library/SurveilTest.java` / `Surveil2_TopTop_otherorder`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.library.SurveilTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/library/SurveilTest.java` / `Surveil2_YardTop`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.library.SurveilTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testActivateAbilityTriggers`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testAlphaBrawl`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testAmassTrigger`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testBasicSpellFizzling`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testBludgeonBrawlFortification`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testBludgeonBrawlFortificationDryad`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testBludgeonBrawlLatticeAura`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testBludgeonBrawlLatticeCurse`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCantBePrevented`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testChosenColors`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCloneTransform`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testControlLayerDependency`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCounterAddedAllTriggerRespectsCounterType`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testDamagePreventedTrigger`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testDarkDepthsCopy`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testDash`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testDeathsShadow`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testDistributeCountersAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testDoubleTeysaKarlovXathridNecromancer`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testETBCounterCorpsejack`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testETBCounterCorpsejackMentor`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testETBCounterMowu`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovementFollowsZoneParams`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEnKor`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEnchantedAbilities`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEnergy`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEpochrasite`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEquippedAbilities`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEtbTriggers`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEverAfterWithWaywardServant`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testFindingOwnCard`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testFloatingMana`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testGameCopyPreservesCardIds`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testGameCopyPreservesFaceDownExileState`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testGameCopyWiresPlayerEffectCards`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testGlarecaster`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testHenzie`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testHushbringer`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testKalitasNumberOfTokens`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLKITransformableTokenCopy`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLifelinkDamageSpell`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLifelinkDamageSpellMultipleDamage`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLifelinkDamageSpellMultiplier`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLifelinkDamageSpellRedirected`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManifest`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManifest2`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManifest3`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testMarkedDamage`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testMassRemovalVsKalitas`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testNecroticOozeActivateOnce`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testPathtoExileActofTreason`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testPlaneswalkerAbilities`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testPlaneswalkerEmblems`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testPlayerXCount`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testRazia`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testRazia2`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testRiotEnchantment`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testSimulateUnmorph`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testSparkDoubleAndGideon`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testStaticAbilities`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testStaticEffectsMonstrous`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testStaticMultiPump`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTeysaKarlovGitrogMonster`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTeysaKarlovGitrogMonsterGitrogDies`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTeysaKarlovGitrogMonsterTeysaDies`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTeysaKarlovXathridNecromancer`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testThespianStageSelfCopy`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTokenAbilities`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTransform`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTypeLayerDependency`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTypeOfPermanentChanging`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testVituGhaziAndCytoshape`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testVoloJournal`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testVolrathsShapeshifter`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `aControlDeckWantsMoreLandsThanItsHandOfTwoGives`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `aMulliganToFourIsAlwaysKept`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `aSmallHandIsKeptWhenItCanPlayTheGame`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `anAggroDeckKeepsAHandOfTwoLandsAndCheapCreatures`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `keepsThreeLandsAndFourSpells`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `keyCardsFollowThePlan`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `landDropOddsAreExact`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `putsBackTheLandsWhenFlooded`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `putsBackTheSpellItCannotCastWhenShortOnLands`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `sendsBackAHandOfOnlyLands`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `sendsBackAHandWithoutLands`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `sendsBackAOneLanderOnThePlay`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `sendsBackSixLandsAndOneSpell`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.

**Applicability:** Land play is a special action, not casting; spell modes/alternate spell costs N/A. Mana abilities do not use stack. Printed nonmana abilities still use stack.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD16 — Karakas

Oracle `59119143-c0fa-49dd-adf0-e2fd3029c48b`;  Legendary Land.

> {T}: Add {W}.
> {T}: Return target legendary creature to its owner's hand.

**Required checks:** White mana without stack OR tap bounce legendary CREATURE to owner; no legendary creatures in featured registration, so ordinary bounce has no legal target but general ability still needs external fixture; duplicate Karakas invokes controller legend choice; neither basic nor Island.

**Missing/partial primitive blockers:** M04, M06, M08; P03 validates shared decisions.

**Bounded review:** unverified

**Remaining review gaps (retained verbatim):**

- continuous name/supertype/type changes and permanent copies
- activation restrictions, protection and shroud/hexproof interactions
- complete-deck sideboard strategy and rules qualification

**Rules:** 305.2, 602.2, 704.5j, 400.7.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/k/Karakas.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `62e7db81700377737c8b89ff62fb328ab25a50b363b715573753c2d885cd9789`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/k/karakas.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `8bb2de86afbc5cff456f36c30b5b6039c6824b73ad9230532bcfa2063011fc1a`.

**Existing evidence/source anchors:**

- `artifacts/differential/karakas-comparison.json` (historical bounded evidence; existing).
- `artifacts/karakas-replays/manifest.json` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.serverside.AbilityPickerTest.xml` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/karakas.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/legends.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/karakas.rs` (source/test/reference only; existing).
- `data/references/karakas-fixtures.json` (source/test/reference only; existing).
- `fixtures/karakas` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiKarakasAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiKarakasAdapterTest.java` (source/test/reference only; existing).
- `tools/test_differential.py` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/serverside/AbilityPickerTest.java`: test_RealGame_ActivatedAbilities_All, test_RealGame_ActivatedAbilities_Restricted; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloGraveyardLandsTest.java`: theLondonMulliganKeepsDarkDepthsAndTheStage, theMulliganDecisionDoesNotPrintActivatorWarnings, aDredgeOneLanderWithACastableLootingIsKeptButNotWithoutOne; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

**Existing original dispositions (unchanged, not rerun):**

- xmage: `Mage.Tests/src/test/java/org/mage/test/serverside/AbilityPickerTest.java` / `test_RealGame_ActivatedAbilities_All`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.serverside.AbilityPickerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/serverside/AbilityPickerTest.java` / `test_RealGame_ActivatedAbilities_Restricted`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.serverside.AbilityPickerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/serverside/AbilityPickerTest.java` / `test_PickerChoices_AdventureSpells`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.serverside.AbilityPickerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/serverside/AbilityPickerTest.java` / `test_PickerChoices_AdditionalSpells`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.serverside.AbilityPickerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/serverside/AbilityPickerTest.java` / `test_PickerChoices_ActivatedAbilities`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.serverside.AbilityPickerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/serverside/AbilityPickerTest.java` / `test_PickerChoices_FusedSpells`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.serverside.AbilityPickerTest.xml`; differential `None`. Full original scope in audit.json.

**Applicability:** Land play is a special action, not casting; spell modes/alternate spell costs N/A. Mana abilities do not use stack. Printed nonmana abilities still use stack.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD17 — Lightning Bolt

Oracle `4457ed35-7c10-48c8-9776-456485fdf070`; {R} Instant.

> Lightning Bolt deals 3 damage to any target.

**Required checks:** Any target means player, creature, planeswalker OR battle; current ordinary predicate only admits player/creature; damage uses source and target identity, marks lethal after resolution, current prowess/Cutter toughness; simultaneously lethal and draw-loss order explicit.

**Missing/partial primitive blockers:** M03, M04, M05; P03 validates shared decisions.

**Bounded review:** unverified

**Remaining review gaps (retained verbatim):**

- planeswalker targets
- battle targets
- damage replacement and prevention

**Rules:** 115.4, 120.3, 704.5g.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/l/LightningBolt.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `95c838633c635c52a4f2ff67e68f77e8866f0ea6ae987463d85ab81dc5e9b05a`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/l/lightning_bolt.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `330ba48b8090d1b2312f9404d71612cd3bbf49b960974b99ebf5c0804bb4711e`.

**Existing evidence/source anchors:**

- `artifacts/differential/combat-comparison.json` (historical bounded evidence; existing).
- `artifacts/differential/damage-comparison.json` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.counterspell.CounterspellTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.LightningBoltTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.SatyrFiredancerTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.replacement.TorporOrbTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/damage.rs` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/AI/basic/SimulationPerformanceAITest.java`: test_Simple_ShortGame, test_Simple_LongGame; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: ['@Ignore // enable after triggered supported or need performance test', '@Ignore // enable after triggered supported or need performance test', '@Ignore // enable after triggered supported or need performance test', '@Ignore // enable after triggered supported or need performance test', '@Ignore // enable after triggered supported or need performance test', '@Ignore("too many failures on CI")', '@Ignore // TODO: enable and fix random error with too many sim nodes (depends on machine performance?)'].
- `Mage.Tests/src/test/java/org/mage/test/AI/basic/TargetPriorityTest.java`: test_Target_PriorityDamageToGoodOpponent, test_Target_PriorityDamageToBadLowestCreature, test_Target_PriorityDamageToBiggestCreature, test_target_PriorityKillByExtraPoints, test_target_Performance; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: ['@Ignore', '@Ignore // TODO: enable it after chooseTarget will be rewrites like choseTargetAmount', '@Ignore // do not enable it in production, only for devs', '@Ignore // do not enable it in production, only for devs'].
- `Mage.Tests/src/test/java/org/mage/test/AI/basic/TargetStackObjectByAITest.java`: test_TargetStack_Manual, test_TargetStack_ChooseByAI, test_TargetStack_PlayByAI; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/AI/basic/TestFrameworkCanPlayAITest.java`: test_AI_PlayOnePriority_FromSingle, test_AI_PlayOnePriority_FromMultiple, test_AI_PlayManyPrioritiesInOneStep, test_AI_PlayManyPrioritiesInManySteps; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: ["@Ignore // AI can't play blade cause score system give priority for boost instead restriction effects like goad"].
- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/curses/CursesTest.java`: testCurseOfBloodletting, testCurseOfExhaustion1, testCurseOfExhaustion2, testCurseOfExhaustion3, testCurseOfExhaustion4; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/curses/MaddeningHexTest.java`: lastOpponentTest; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/enters/AugurOfBolasTest.java`: testAbility; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/flicker/CloudshiftTest.java`: testSpellFizzle; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/flicker/GisaGloriousResurrectorBlinkedTest.java`: testNormalCastAndRetrieve, testBlinkedGisa; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/AwakenTest.java`: test_CastNormalSpell, test_CastAwakenSpell; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

First 10 of 435 literal-name candidate files shown; complete paths/methods/disabled markers and hashes in audit.json. Common land/Bolt mentions are not necessarily direct tests.

**Existing original dispositions (unchanged, not rerun):**

- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/LightningBoltTest.java` / `testDamageSmallCreature`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.LightningBoltTest.xml`; differential `artifacts/differential/damage-comparison.json`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/LightningBoltTest.java` / `testDamageTarmagoyf`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.LightningBoltTest.xml`; differential `artifacts/differential/damage-comparison.json`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/LightningBoltTest.java` / `testDamageBigCreatureTwice`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.LightningBoltTest.xml`; differential `artifacts/differential/damage-comparison.json`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/LightningBoltTest.java` / `testDamageOpponent`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.LightningBoltTest.xml`; differential `artifacts/differential/damage-comparison.json`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/LightningBoltTest.java` / `testDamageBigCreature`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.LightningBoltTest.xml`; differential `artifacts/differential/damage-comparison.json`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/LightningBoltTest.java` / `testDamageSelf`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.LightningBoltTest.xml`; differential `artifacts/differential/damage-comparison.json`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `doubleStrikeGainedMidCombat`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeGainedMidCombat`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `damageDealtInBetween`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeBoth`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `artifacts/differential/combat-comparison.json`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `doubleStrikePump`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeZeroDamage`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeGainedBlocker`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeGainedBothDie`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeDamagePrevented`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `doubleStrikeLostMidCombat`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeAttacker`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeLostDoubleStrikeGained`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `ninjutsuTwice`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeBlocker`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeLostMidCombat`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeGainedAttacker`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/counterspell/CounterspellTest.java` / `testCopyCounterToCounter`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.counterspell.CounterspellTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/counterspell/CounterspellTest.java` / `testCopyCounterToCounterExile`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.counterspell.CounterspellTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/counterspell/CounterspellTest.java` / `testCopyCounterToCounterGraveyard`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.counterspell.CounterspellTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/counterspell/CounterspellTest.java` / `testCounterSplitSpell`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.counterspell.CounterspellTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/replacement/TorporOrbTest.java` / `testMoonshadow`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.replacement.TorporOrbTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/replacement/TorporOrbTest.java` / `testHushbringer`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.replacement.TorporOrbTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/replacement/TorporOrbTest.java` / `testWallOfOmens`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.replacement.TorporOrbTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/replacement/TorporOrbTest.java` / `testPitDweller`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.replacement.TorporOrbTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/replacement/TorporOrbTest.java` / `test_OneOrMoreTokensEnter`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.replacement.TorporOrbTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testOneTargetBecomesIllegal2`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testRestrictionEffect`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testOneSideExchange`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testInteractionWithOtherChangeControlEffect`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testDrakeSacrificedIfNoExchangeHappens`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testGildedDrakeCopyExchange`: skipped; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testExchangeAnCopyEffect`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testOneTargetBecomesIllegal`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testSimpleExchange`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/SatyrFiredancerTest.java` / `testDamageFromInstantToPlayer`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.SatyrFiredancerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/SatyrFiredancerTest.java` / `testPriceOfProgressMultiplayer`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.SatyrFiredancerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/SatyrFiredancerTest.java` / `testMultipleInstanceOfDamage`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.SatyrFiredancerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/SatyrFiredancerTest.java` / `testDamageFromAttackWontTrigger`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.SatyrFiredancerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/SatyrFiredancerTest.java` / `testDamageFromAbility`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.SatyrFiredancerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCardWithReplicateAgainstChalice`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testAngelsGrace`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCard`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCardButDontCast`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopiedCardWithTwoGrantedReplicateAbilities`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCardWithReplicate`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testImprint`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testSilence`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testSimultaneousCardCopiesKeepReplicatePaymentsIndependent`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testActivateAbilityTriggers`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testAlphaBrawl`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testAmassTrigger`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testBasicSpellFizzling`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testBludgeonBrawlFortification`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testBludgeonBrawlFortificationDryad`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testBludgeonBrawlLatticeAura`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testBludgeonBrawlLatticeCurse`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCantBePrevented`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testChosenColors`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCloneTransform`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testControlLayerDependency`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCounterAddedAllTriggerRespectsCounterType`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testDamagePreventedTrigger`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testDarkDepthsCopy`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testDash`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testDeathsShadow`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testDistributeCountersAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testDoubleTeysaKarlovXathridNecromancer`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testETBCounterCorpsejack`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testETBCounterCorpsejackMentor`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testETBCounterMowu`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovementFollowsZoneParams`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEnKor`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEnchantedAbilities`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEnergy`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEpochrasite`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEquippedAbilities`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEtbTriggers`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEverAfterWithWaywardServant`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testFindingOwnCard`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testFloatingMana`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testGameCopyPreservesCardIds`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testGameCopyPreservesFaceDownExileState`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testGameCopyWiresPlayerEffectCards`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testGlarecaster`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testHenzie`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testHushbringer`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testKalitasNumberOfTokens`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLKITransformableTokenCopy`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLifelinkDamageSpell`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLifelinkDamageSpellMultipleDamage`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLifelinkDamageSpellMultiplier`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLifelinkDamageSpellRedirected`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManifest`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManifest2`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManifest3`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testMarkedDamage`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testMassRemovalVsKalitas`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testNecroticOozeActivateOnce`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testPathtoExileActofTreason`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testPlaneswalkerAbilities`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testPlaneswalkerEmblems`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testPlayerXCount`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testRazia`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testRazia2`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testRiotEnchantment`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testSimulateUnmorph`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testSparkDoubleAndGideon`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testStaticAbilities`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testStaticEffectsMonstrous`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testStaticMultiPump`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTeysaKarlovGitrogMonster`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTeysaKarlovGitrogMonsterGitrogDies`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTeysaKarlovGitrogMonsterTeysaDies`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTeysaKarlovXathridNecromancer`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testThespianStageSelfCopy`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTokenAbilities`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTransform`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTypeLayerDependency`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTypeOfPermanentChanging`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testVituGhaziAndCytoshape`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testVoloJournal`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testVolrathsShapeshifter`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `aControlDeckWantsMoreLandsThanItsHandOfTwoGives`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `aMulliganToFourIsAlwaysKept`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `aSmallHandIsKeptWhenItCanPlayTheGame`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `anAggroDeckKeepsAHandOfTwoLandsAndCheapCreatures`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `keepsThreeLandsAndFourSpells`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `keyCardsFollowThePlan`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `landDropOddsAreExact`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `putsBackTheLandsWhenFlooded`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `putsBackTheSpellItCannotCastWhenShortOnLands`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `sendsBackAHandOfOnlyLands`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `sendsBackAHandWithoutLands`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `sendsBackAOneLanderOnThePlay`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `sendsBackSixLandsAndOneSpell`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD18 — Mishra's Bauble

Oracle `63afc3d1-7653-476e-838f-fc18d4a62a21`; {0} Artifact.

> {T}, Sacrifice this artifact: Look at the top card of target player's library. Draw a card at the beginning of the next turn's upkeep.

**Required checks:** Zero-cost artifact still cast for second-spell/prowess; tap/sacrifice before response; look at targeted player top privately, empty library legal; create next-turn upkeep draw only if ability resolves; delayed trigger belongs activator despite sacrificed source; Consign can counter delayed draw, not activated look.

**Missing/partial primitive blockers:** M04, M05, M08; P03 validates shared decisions.

**Bounded review:** Eight Rust card tests, two atomicity tests, replay and controlled self-play; four shared scenarios agree with pinned XMage and Forge including private callbacks, costs and delayed-upkeep timing

**Remaining review gaps (retained verbatim):**

- general target-player protection and target legality changes
- artifact animation and summoning-sickness interactions
- extra/skipped upkeeps and turn replacement
- draw replacement/prevention and event observers
- full scoped matchup and legal decision coverage

**Rules:** 602.2, 603.7, 603.3b, 121.2.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/m/MishrasBauble.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `0161a6c97313cb1f3ec9b4b28a9449e31a5aeb1dec8aaf8b04baf76298e1a182`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/m/mishras_bauble.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `302cf6599fe9998c4561f52b8211c3189dd8fe1dac8b3c294b93341399f23baf`.

**Existing evidence/source anchors:**

- `artifacts/bauble-replays/manifest.json` (historical bounded evidence; existing).
- `artifacts/differential/bauble-comparison.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/bauble.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/artifacts.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/triggers.rs` (source/test/reference only; existing).
- `crates/mtg-replay/src/rules.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/self_play.rs` (source/test/reference only; existing).
- `data/references/bauble-fixture.json` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiBaubleAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiBaubleAdapterTest.java` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloComboTest.java`: sideboardingBringsInAnswersToWhatTheOpponentPlays, aWorkingOmniscienceWithAWinCardInHandIsAConfidentWin; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloGraveyardLandsTest.java`: aDredgeOneLanderWithACastableLootingIsKeptButNotWithoutOne; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloVintageMetaTest.java`: theRemoveDeckCardsAreMarkedAndTheCantripsAreOffered, aiDecksKeepTheRemoveDeckCardsFlatMcPlays; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloVintageScenarioTest.java`: theWelderSwapsASpareArtifactForTheVaultInTheGraveyard, theVaultStepUsesTheWelderAbilityOfTheCreatureWithTheCounter, theEngineerIsNotUsedWhileAPieceCouldBeSacrificed, paradoxicalOutcomeDoesNotDeckTheAi; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD19 — Misty Rainforest

Oracle `09dd85aa-47bc-4713-a9b9-8b52ff2285ed`;  Land.

> {T}, Pay 1 life, Sacrifice this land: Search your library for a Forest or Island card, put it onto the battlefield, then shuffle.

**Required checks:** As CARD02 but search Forest or Island: Volcanic/Falls via Island, no Forest registered; compare actual private candidates/failure/shuffle for this name, not renamed Strand evidence.

**Missing/partial primitive blockers:** M05, M07, M08; P03 validates shared decisions.

**Bounded review:** unverified

**Remaining review gaps (retained verbatim):**

- triggered abilities
- search restrictions
- replacement and entry effects
- shared Java differential comparison

**Rules:** 602.2, 701.23, 701.24.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/m/MistyRainforest.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `44b93c3f5f7cc10db8408a9495ac943c2198f526557e59b3bbdc9ae3c7d1c9b0`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/m/misty_rainforest.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `6876231d49bf571b91a48d7ab3accbc54d4c9a66a0c105d8cf9c08dac5304095`.

**Existing evidence/source anchors:**

- `artifacts/differential/fetch-comparison.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/fetchlands.rs` (source/test/reference only; existing).
- `crates/mtg-replay/src/rules.rs` (source/test/reference only; existing).
- `data/references/dual-land-fixtures.json` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloComboTest.java`: aWorkingOmniscienceWithAWinCardInHandIsAConfidentWin; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloGraveyardLandsTest.java`: aDredgeOneLanderWithACastableLootingIsKeptButNotWithoutOne; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/deck/DeckManaBaseTest.java`: ; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

**Applicability:** Land play is a special action, not casting; spell modes/alternate spell costs N/A. Mana abilities do not use stack. Printed nonmana abilities still use stack.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD20 — Mountain

Oracle `a3fb7228-e76b-4e96-a40e-20b5fed75685`;  Basic Land — Mountain.

> ({T}: Add {R}.)

**Required checks:** Basic Mountain intrinsic red mana and normal land play; fetch via Mountain for Mire/Tarn; not Island for Daze; excluded Price/Wasteland, pool empties and mana ability usable within payments.

**Missing/partial primitive blockers:** M06, M07; P03 validates shared decisions.

**Bounded review:** unverified

**Remaining review gaps (retained verbatim):**

- continuous type/ability changing effects
- mana abilities during spell payment

**Rules:** 305.2, 305.6, 605.1a, 106.4.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage/src/main/java/mage/cards/basiclands/Mountain.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `be959d0f5a3db621a31d32104ae445a033cd10907a237a4f8630b3457df13a73`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/m/mountain.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `d421d9639d7b7f2a8c4ed04fa2fa8526cbc768733a92b0a1a453535ee99a3799`.

**Existing evidence/source anchors:**

- `artifacts/differential/combat-comparison.json` (historical bounded evidence; existing).
- `artifacts/differential/damage-comparison.json` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.DeliriumTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.ReplicateTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.counterspell.CounterspellTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.LightningBoltTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.SatyrFiredancerTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.replacement.TorporOrbTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.triggers.damage.DamageMultiLifelinkTriggerTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.triggers.events.SearchShuffleTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/damage.rs` (source/test/reference only; existing).
- `crates/mtg-core/tests/turns.rs` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/AI/basic/CastCreaturesTest.java`: testSimpleCast2, testSimpleCast3, testSimpleCast4, testSimpleCast5, testSimpleCast6, testCast4Creature; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: ['@Ignore'].
- `Mage.Tests/src/test/java/org/mage/test/AI/basic/ChooseModalAbilityAITest.java`: test_SingleModal_AI, test_MultiModal_AI; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/AI/basic/GameStatePerformanceTest.java`: test_StackObjects_BookmarkMustCleanDataAfterTriggerResolve; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/AI/basic/PreventRepeatedActionsTest.java`: test_EquipOnlyOnce; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: ['@Ignore // TODO: enable after repeated actions fix, see #10197'].
- `Mage.Tests/src/test/java/org/mage/test/AI/basic/SimulationPerformanceAITest.java`: test_Simple_ShortGame, test_Simple_LongGame, test_ManyTargetOptions_Triggered_TargetGroups; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: ['@Ignore // enable after triggered supported or need performance test', '@Ignore // enable after triggered supported or need performance test', '@Ignore // enable after triggered supported or need performance test', '@Ignore // enable after triggered supported or need performance test', '@Ignore // enable after triggered supported or need performance test', '@Ignore("too many failures on CI")', '@Ignore // TODO: enable and fix random error with too many sim nodes (depends on machine performance?)'].
- `Mage.Tests/src/test/java/org/mage/test/AI/basic/SimulationTriggersAITest.java`: test_DeepglowSkate_PerformanceOnTooManyChoices; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: ['@Ignore'].
- `Mage.Tests/src/test/java/org/mage/test/AI/basic/TargetPriorityTest.java`: test_Target_PriorityDamageToGoodOpponent, test_Target_PriorityDamageToBadLowestCreature, test_Target_PriorityDamageToBiggestCreature, test_target_PriorityKillByExtraPoints, test_target_KillCreatureNotDamage, test_target_Performance, test_TargetAmount_PriorityKillByBigPT, test_TargetAmount_PriorityByKillByLowPT, test_TargetAmount_PriorityKillByExtraPoints, test_TargetAmount_NormalCase, test_TargetAmount_BadCase, test_TargetAmount_Performance; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: ['@Ignore', '@Ignore // TODO: enable it after chooseTarget will be rewrites like choseTargetAmount', '@Ignore // do not enable it in production, only for devs', '@Ignore // do not enable it in production, only for devs'].
- `Mage.Tests/src/test/java/org/mage/test/AI/basic/TargetRequiredTest.java`: test_chooseBadTargetOnSacrifice_WithTargets_User, test_chooseBadTargetOnSacrifice_WithTargets_AI, test_chooseBadTargetOnSacrifice_WithoutTargets_User, test_chooseBadTargetOnSacrifice_WithoutTargets_AI; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/AI/basic/TargetStackObjectByAITest.java`: test_TargetStack_Manual, test_TargetStack_ChooseByAI, test_TargetStack_PlayByAI; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/AI/basic/TargetsAreChosenTest.java`: testRackAndRuin, testRackAndRuin2, testRackAndRuin3; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: ["@Ignore  // counter spells don't seem to be cast by AI"].

First 10 of 929 literal-name candidate files shown; complete paths/methods/disabled markers and hashes in audit.json. Common land/Bolt mentions are not necessarily direct tests.

**Existing original dispositions (unchanged, not rerun):**

- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/LightningBoltTest.java` / `testDamageSmallCreature`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.LightningBoltTest.xml`; differential `artifacts/differential/damage-comparison.json`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/LightningBoltTest.java` / `testDamageTarmagoyf`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.LightningBoltTest.xml`; differential `artifacts/differential/damage-comparison.json`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/LightningBoltTest.java` / `testDamageBigCreatureTwice`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.LightningBoltTest.xml`; differential `artifacts/differential/damage-comparison.json`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/LightningBoltTest.java` / `testDamageOpponent`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.LightningBoltTest.xml`; differential `artifacts/differential/damage-comparison.json`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/LightningBoltTest.java` / `testDamageBigCreature`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.LightningBoltTest.xml`; differential `artifacts/differential/damage-comparison.json`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/LightningBoltTest.java` / `testDamageSelf`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.LightningBoltTest.xml`; differential `artifacts/differential/damage-comparison.json`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `doubleStrikeGainedMidCombat`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeGainedMidCombat`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `damageDealtInBetween`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeBoth`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `artifacts/differential/combat-comparison.json`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `doubleStrikePump`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeZeroDamage`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeGainedBlocker`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeGainedBothDie`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeDamagePrevented`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `doubleStrikeLostMidCombat`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeAttacker`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeLostDoubleStrikeGained`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `ninjutsuTwice`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeBlocker`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeLostMidCombat`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/combat/FirstStrikeTest.java` / `firstStrikeGainedAttacker`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.combat.FirstStrikeTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/counterspell/CounterspellTest.java` / `testCopyCounterToCounter`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.counterspell.CounterspellTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/counterspell/CounterspellTest.java` / `testCopyCounterToCounterExile`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.counterspell.CounterspellTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/counterspell/CounterspellTest.java` / `testCopyCounterToCounterGraveyard`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.counterspell.CounterspellTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/counterspell/CounterspellTest.java` / `testCounterSplitSpell`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.counterspell.CounterspellTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/replacement/TorporOrbTest.java` / `testMoonshadow`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.replacement.TorporOrbTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/replacement/TorporOrbTest.java` / `testHushbringer`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.replacement.TorporOrbTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/replacement/TorporOrbTest.java` / `testWallOfOmens`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.replacement.TorporOrbTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/replacement/TorporOrbTest.java` / `testPitDweller`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.replacement.TorporOrbTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/replacement/TorporOrbTest.java` / `test_OneOrMoreTokensEnter`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.replacement.TorporOrbTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testOneTargetBecomesIllegal2`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testRestrictionEffect`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testOneSideExchange`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testInteractionWithOtherChangeControlEffect`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testDrakeSacrificedIfNoExchangeHappens`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testGildedDrakeCopyExchange`: skipped; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testExchangeAnCopyEffect`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testOneTargetBecomesIllegal`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/control/ExchangeControlTest.java` / `testSimpleExchange`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.control.ExchangeControlTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/SatyrFiredancerTest.java` / `testDamageFromInstantToPlayer`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.SatyrFiredancerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/SatyrFiredancerTest.java` / `testPriceOfProgressMultiplayer`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.SatyrFiredancerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/SatyrFiredancerTest.java` / `testMultipleInstanceOfDamage`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.SatyrFiredancerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/SatyrFiredancerTest.java` / `testDamageFromAttackWontTrigger`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.SatyrFiredancerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/SatyrFiredancerTest.java` / `testDamageFromAbility`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.SatyrFiredancerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/triggers/damage/DamageMultiLifelinkTriggerTest.java` / `testSpellDamageTargetAndTarget`: skipped; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.triggers.damage.DamageMultiLifelinkTriggerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/triggers/damage/DamageMultiLifelinkTriggerTest.java` / `testCreatureDamageTargetAndSelf`: skipped; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.triggers.damage.DamageMultiLifelinkTriggerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/triggers/damage/DamageMultiLifelinkTriggerTest.java` / `testSpellDamageThreeTargets`: skipped; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.triggers.damage.DamageMultiLifelinkTriggerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/triggers/damage/DamageMultiLifelinkTriggerTest.java` / `testSpellDamagePlayerAndControlled`: skipped; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.triggers.damage.DamageMultiLifelinkTriggerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/triggers/damage/DamageMultiLifelinkTriggerTest.java` / `testSpellDamageTargetAndController`: skipped; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.triggers.damage.DamageMultiLifelinkTriggerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/triggers/damage/DamageMultiLifelinkTriggerTest.java` / `testSpellDamageTargetAndYou`: skipped; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.triggers.damage.DamageMultiLifelinkTriggerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/triggers/damage/DamageMultiLifelinkTriggerTest.java` / `testCreatureDamageTargetAndYou`: skipped; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.triggers.damage.DamageMultiLifelinkTriggerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/ReplicateTest.java` / `testReplicate_AI`: skipped; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.ReplicateTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/ReplicateTest.java` / `testReplicate2Times`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.ReplicateTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/ReplicateTest.java` / `testMultipleInstancesReplicate`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.ReplicateTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/ReplicateTest.java` / `testReplicate1Time`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.ReplicateTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/ReplicateTest.java` / `testReplicate_User`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.ReplicateTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/ReplicateTest.java` / `testNotReplicate`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.ReplicateTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/ReplicateTest.java` / `testReplicateProperlyGranted`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.ReplicateTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCardWithReplicateAgainstChalice`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testAngelsGrace`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCard`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCardButDontCast`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopiedCardWithTwoGrantedReplicateAbilities`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCardWithReplicate`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testImprint`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testSilence`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testSimultaneousCardCopiesKeepReplicatePaymentsIndependent`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/triggers/events/SearchShuffleTest.java` / `testEvent`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.triggers.events.SearchShuffleTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/DeliriumTest.java` / `ItsDeliriumTest`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.DeliriumTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/DeliriumTest.java` / `noDeliriumWithCreatureEnchantmentTest`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.DeliriumTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/DeliriumTest.java` / `noDeliriumTest`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.DeliriumTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/DeliriumTest.java` / `noDeliriumWithDoubleFacedCardsTest`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.DeliriumTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/DeliriumTest.java` / `triggersOnItself`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.keywords.DeliriumTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testActivateAbilityTriggers`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testAlphaBrawl`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testAmassTrigger`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testBasicSpellFizzling`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testBludgeonBrawlFortification`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testBludgeonBrawlFortificationDryad`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testBludgeonBrawlLatticeAura`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testBludgeonBrawlLatticeCurse`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCantBePrevented`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testChosenColors`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCloneTransform`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testControlLayerDependency`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCostLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testCounterAddedAllTriggerRespectsCounterType`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testDamagePreventedTrigger`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testDarkDepthsCopy`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testDash`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testDeathsShadow`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testDistributeCountersAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testDoubleTeysaKarlovXathridNecromancer`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testETBCounterCorpsejack`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testETBCounterCorpsejackMentor`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testETBCounterMowu`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEffectLibraryMovementFollowsZoneParams`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEnKor`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEnchantedAbilities`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEnergy`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEpochrasite`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEquippedAbilities`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEtbTriggers`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testEverAfterWithWaywardServant`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testFindingOwnCard`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testFloatingMana`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testGameCopyPreservesCardIds`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testGameCopyPreservesFaceDownExileState`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testGameCopyWiresPlayerEffectCards`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testGlarecaster`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testHenzie`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testHushbringer`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testKalitasNumberOfTokens`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLKITransformableTokenCopy`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLibraryMovementLosesManaAbility`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLifelinkDamageSpell`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLifelinkDamageSpellMultipleDamage`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLifelinkDamageSpellMultiplier`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testLifelinkDamageSpellRedirected`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManaAbilityKeptWithoutLibraryMovement`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManifest`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManifest2`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testManifest3`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testMarkedDamage`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testMassRemovalVsKalitas`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testNecroticOozeActivateOnce`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testPathtoExileActofTreason`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testPlaneswalkerAbilities`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testPlaneswalkerEmblems`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testPlayerXCount`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testRazia`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testRazia2`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testRiotEnchantment`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testSimulateUnmorph`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testSparkDoubleAndGideon`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testStaticAbilities`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testStaticEffectsMonstrous`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testStaticMultiPump`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTeysaKarlovGitrogMonster`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTeysaKarlovGitrogMonsterGitrogDies`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTeysaKarlovGitrogMonsterTeysaDies`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTeysaKarlovXathridNecromancer`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testThespianStageSelfCopy`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTokenAbilities`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTransform`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTypeLayerDependency`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testTypeOfPermanentChanging`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testVituGhaziAndCytoshape`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testVoloJournal`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/GameSimulationTest.java` / `testVolrathsShapeshifter`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.GameSimulationTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `aControlDeckWantsMoreLandsThanItsHandOfTwoGives`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `aMulliganToFourIsAlwaysKept`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `aSmallHandIsKeptWhenItCanPlayTheGame`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `anAggroDeckKeepsAHandOfTwoLandsAndCheapCreatures`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `keepsThreeLandsAndFourSpells`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `keyCardsFollowThePlan`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `landDropOddsAreExact`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `putsBackTheLandsWhenFlooded`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `putsBackTheSpellItCannotCastWhenShortOnLands`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `sendsBackAHandOfOnlyLands`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `sendsBackAHandWithoutLands`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `sendsBackAOneLanderOnThePlay`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.
- forge: `forge-gui-desktop/src/test/java/forge/ai/simulation/OpeningHandTest.java` / `sendsBackSixLandsAndOneSpell`: passed; evidence `artifacts/reference-tests/TEST-forge.ai.simulation.OpeningHandTest.xml`; differential `None`. Full original scope in audit.json.

**Applicability:** Land play is a special action, not casting; spell modes/alternate spell costs N/A. Mana abilities do not use stack. Printed nonmana abilities still use stack.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD21 — Polluted Delta

Oracle `ef86989d-ce80-4e55-aece-7d11710eeffa`;  Land.

> {T}, Pay 1 life, Sacrifice this land: Search your library for an Island or Swamp card, put it onto the battlefield, then shuffle.

**Required checks:** As CARD02 but Island or Swamp: Volcanic/Falls via Island, no Swamp registered; name-specific search/entry/shuffle and loss at one life remain obligations.

**Missing/partial primitive blockers:** M05, M07, M08; P03 validates shared decisions.

**Bounded review:** unverified

**Remaining review gaps (retained verbatim):**

- triggered abilities
- search restrictions
- replacement and entry effects
- shared Java differential comparison

**Rules:** 602.2, 701.23, 701.24.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/p/PollutedDelta.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `d559c653e6f05eb20d3173c29d53c79586b674bff9e82b8d393dab1eb06cc7d8`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/p/polluted_delta.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `b1d768f47d15844cc8b243a54f4a1a1a7734ec1f25458a472a69650df345816f`.

**Existing evidence/source anchors:**

- `artifacts/differential/fetch-comparison.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/fetchlands.rs` (source/test/reference only; existing).
- `crates/mtg-replay/src/rules.rs` (source/test/reference only; existing).
- `data/references/dual-land-fixtures.json` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/sets/BoosterGenerationTest.java`: testFateReforged; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: ['@Ignore // debug only: collect info about cards in boosters, see https://github.com/magefree/mage/issues/8081', '@Ignore // debug only'].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloComboTest.java`: reanimatorDiscardsTheBigCreatureAndKeepsTheReanimationSpell, aWorkingOmniscienceWithAWinCardInHandIsAConfidentWin; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloGraveyardLandsTest.java`: aDredgeOneLanderWithACastableLootingIsKeptButNotWithoutOne, aFetchLandIsALandDropForTheKeepRule; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

**Applicability:** Land play is a special action, not casting; spell modes/alternate spell costs N/A. Mana abilities do not use stack. Printed nonmana abilities still use stack.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD22 — Ponder

Oracle `02090581-61aa-4348-ad57-451be8ee91c2`; {U} Sorcery.

> Look at the top three cards of your library, then put them back in any order. You may shuffle.
> Draw a card.

**Required checks:** Sorcery timing; order up to three then optionally shuffle then DRAW one; short/empty library and mandatory post-shuffle draw; order/shuffle distinct private/random decisions; fetch and Bauble interact with resulting top; retain XMage terminal diagnosis.

**Missing/partial primitive blockers:** M05; P03 validates shared decisions.

**Bounded review:** unverified

**Remaining review gaps (retained verbatim):**

- draw replacement effects
- full scoped interaction qualification; terminal XMage cleanup difference remains recorded

**Rules:** 401.4, 701.24, 121.2, 704.4.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/p/Ponder.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `7682f3ec6801cbff3e40da9d234a2ddb06897ac512e17ddb7ace9ff9089ca6bb`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/p/ponder.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `c601c10f40ccfbb4a0f2dcd797a0a9f50c1288ce12eed5372ac9fcbc9e6f7410`.

**Existing evidence/source anchors:**

- `artifacts/differential/cantrips-comparison.json` (historical bounded evidence; existing).
- `artifacts/differential/cantrips-terminal-diagnosis.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/cantrips.rs` (source/test/reference only; existing).
- `crates/mtg-replay/src/rules.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/cantrips.rs` (source/test/reference only; existing).
- `data/references/cantrip-fixtures.json` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiCantripAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiCantripAdapterTest.java` (source/test/reference only; existing).
- `tools/test_differential.py` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/GiftTest.java`: testLongRiversPull; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/single/lcc/EyeOfOjerTaqTest.java`: ; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloComboTest.java`: cheatingSpellPutsTheWinCardIntoPlayNotALand, comboPiecesAreNotRemovedFromTheDeckWhenFlatMcIsOn, cantripsAreToldApartFromLootingAndOtherSpells, aWorkingOmniscienceWithAWinCardInHandIsAConfidentWin; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloGraveyardLandsTest.java`: aDredgeOneLanderWithACastableLootingIsKeptButNotWithoutOne; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloStifleTest.java`: aDreadnoughtWithAConsignAndTwoLandsIsAHandWorthKeeping, aDreadnoughtWithAStifleAndTwoLandsIsAHandWorthKeeping; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD23 — Price of Progress

Oracle `e9da499c-fa43-4e94-8395-5c030ff39502`; {1}{R} Instant.

> Price of Progress deals damage to each player equal to twice the number of nonbasic lands that player controls.

**Required checks:** Untargeted each-player damage uses resolution-time nonbasic count incl typed duals/Falls/Karakas/Wasteland, excludes basics; fetch/sacrifice/Daze return in response changes counts; simultaneous lethal means draw; Consign cannot target colored Price, blast color conditions apply.

**Missing/partial primitive blockers:** M05, M06, M08; P03 validates shared decisions.

**Bounded review:** unverified

**Remaining review gaps (retained verbatim):**

- damage prevention/replacement effects and damage-source properties
- damage-event triggers including Satyr Firedancer
- continuous land type/supertype/control layers
- whole-card and complete-deck qualification

**Rules:** 205.4c, 120.3, 608.2h, 704.5a.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/p/PriceOfProgress.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `3f5bfc1e0255654d5f74bbbf1213060ebd8b4d9fcb2a936d48d8bb4115629bf0`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/p/price_of_progress.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `687af5d644528be7412f908843db6b577c3ec54782695d433ccce36ebcec54dd`.

**Existing evidence/source anchors:**

- `artifacts/differential/price-comparison.json` (historical bounded evidence; existing).
- `artifacts/price-replays/manifest.json` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.SatyrFiredancerTest.xml` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/price.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/resolution.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/price.rs` (source/test/reference only; existing).
- `data/references/price-fixtures.json` (source/test/reference only; existing).
- `fixtures/price` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiPriceAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiPriceAdapterTest.java` (source/test/reference only; existing).
- `tools/test_differential.py` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/SatyrFiredancerTest.java`: testPriceOfProgressMultiplayer; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

**Existing original dispositions (unchanged, not rerun):**

- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/SatyrFiredancerTest.java` / `testDamageFromInstantToPlayer`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.SatyrFiredancerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/SatyrFiredancerTest.java` / `testPriceOfProgressMultiplayer`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.SatyrFiredancerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/SatyrFiredancerTest.java` / `testMultipleInstanceOfDamage`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.SatyrFiredancerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/SatyrFiredancerTest.java` / `testDamageFromAttackWontTrigger`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.SatyrFiredancerTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/abilities/oneshot/damage/SatyrFiredancerTest.java` / `testDamageFromAbility`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.abilities.oneshot.damage.SatyrFiredancerTest.xml`; differential `None`. Full original scope in audit.json.

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD24 — Pyroblast

Oracle `ecc435e2-deb1-420a-a79f-01dd08747314`; {R} Instant.

> Choose one —
> • Counter target spell if it's blue.
> • Destroy target permanent if it's blue.

**Required checks:** As Hydroblast with BLUE resolution condition, any color legal target; blue/red Otter qualifies, Monk does not; spell counter versus permanent destruction separate; may target own spell for flurry/prowess with no effect if not blue.

**Missing/partial primitive blockers:** M02, M04, M05, M06, M07; P03 validates shared decisions.

**Bounded review:** Eleven exact XMage/Forge/Rust modal projections including original mode callbacks; Rust rules, policy and replay tests; whole-card certification pending

**Remaining review gaps (retained verbatim):**

- continuous color/type changes and dependencies
- general targeting restrictions, protection and hexproof
- replacement effects, prevention and regeneration
- cost modification and mana abilities during casting
- uncounterable spells and spell copies
- complete deck interaction qualification

**Rules:** 601.2b, 601.2c, 608.2b.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/p/Pyroblast.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `fad1c04dd75454ffdab6d2f1b88a6267739f249deb28b977b9e6aef64d0e5f89`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/p/pyroblast.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `545b69d35bbf12d5308733db715a10fd00cbe5404fe345bce443651a8c05c2f4`.

**Existing evidence/source anchors:**

- `artifacts/differential/modals-comparison.json` (historical bounded evidence; existing).
- `artifacts/modals-replays/manifest.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/modals.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/modals.rs` (source/test/reference only; existing).
- `data/references/modals-fixtures.json` (source/test/reference only; existing).
- `fixtures/modals` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiModalAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiModalAdapterTest.java` (source/test/reference only; existing).
- `tools/test_differential.py` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/cards/continuous/PaintersServantTest.java`: testColorSpellEnds; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloComboTest.java`: sideboardingBringsInAnswersToWhatTheOpponentPlays; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD25 — Pyrokinesis

Oracle `d001febc-d511-4e65-a631-91dc9415056b`; {4}{R}{R} Instant.

> You may exile a red card from your hand rather than pay this spell's mana cost.
> Pyrokinesis deals 4 damage divided as you choose among any number of target creatures.

**Required checks:** Normal 4RR or exile another red card; choose zero to four unique creatures and positive division totaling four if targets chosen; no players; partial illegality loses that share, no redistribution; simultaneous damage, copies retain allocation; Otter valid red pitch, Monk not.

**Missing/partial primitive blockers:** M04, M05, M06, M07, M09; P03 validates shared decisions.

**Bounded review:** unverified

**Remaining review gaps (retained verbatim):**

- prevention/replacement and damage-source properties
- hexproof/shroud/protection/ward and target-changing effects
- spell copies preserving original division
- damage-event/lifelink triggers and upstream disabled multi-damage cases
- full-card and full-sideboard qualification

**Rules:** 601.2d, 118.9, 608.2b, 707.10.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/p/Pyrokinesis.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `2d107f416b9f46a1b2ae345e7d85e5ea5b36de96be106ae6ced50ef3928d955e`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/p/pyrokinesis.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `a108a5394dcf96f1235020b5bbdb3c45ffd3fb6f03753e4e4722a2b970f7f3e5`.

**Existing evidence/source anchors:**

- `artifacts/differential/divided-comparison.json` (historical bounded evidence; existing).
- `artifacts/divided-replays/manifest.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/divided.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/divided.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/divided.rs` (source/test/reference only; existing).
- `data/references/divided-fixtures.json` (source/test/reference only; existing).
- `fixtures/divided` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiDividedAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiDividedAdapterTest.java` (source/test/reference only; existing).
- `tools/test_differential.py` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- No literal-name original test found; mechanic-level applicability search remains required.

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD26 — Scalding Tarn

Oracle `cb027150-848c-4a66-88ad-e20222304dd8`;  Land.

> {T}, Pay 1 life, Sacrifice this land: Search your library for an Island or Mountain card, put it onto the battlefield, then shuffle.

**Required checks:** As CARD02 but Island or Mountain: both Volcanic/Falls qualify once each; basics Island/Mountain too; name-specific search plus shuffle randomness, paid life and delayed entry trigger ordering.

**Missing/partial primitive blockers:** M05, M07, M08; P03 validates shared decisions.

**Bounded review:** unverified

**Remaining review gaps (retained verbatim):**

- triggered abilities
- search restrictions
- replacement and entry effects
- shared Java differential comparison

**Rules:** 602.2, 701.23, 701.24.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/s/ScaldingTarn.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `088ec8f0920bb0db447127d3ec526f2e2beafb0b82e43b56be1aafbeab690e34`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/s/scalding_tarn.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `eb5447c6fed5d5f8b1997b7b08e0ffa5e58d34cab193135c5e89784d962c94b7`.

**Existing evidence/source anchors:**

- `artifacts/differential/fetch-comparison.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/fetchlands.rs` (source/test/reference only; existing).
- `crates/mtg-replay/src/rules.rs` (source/test/reference only; existing).
- `data/references/dual-land-fixtures.json` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/cards/watchers/TunnelIgnusTest.java`: testExtraLandsDamage; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloComboTest.java`: aWorkingOmniscienceWithAWinCardInHandIsAConfidentWin; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloDredgeLineTest.java`: ; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloGraveyardLandsTest.java`: aDredgeOneLanderWithACastableLootingIsKeptButNotWithoutOne; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

**Applicability:** Land play is a special action, not casting; spell modes/alternate spell costs N/A. Mana abilities do not use stack. Printed nonmana abilities still use stack.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD27 — Stormchaser's Talent

Oracle `00c1788d-c52f-4839-9cd8-11fb86c418b6`; {U} Enchantment — Class.

> (Gain the next level as a sorcery to add its ability.)
> When this Class enters, create a 1/1 blue and red Otter creature token with prowess.
> {3}{U}: Level 2
> When this Class becomes level 2, return target instant or sorcery card from your graveyard to your hand.
> {5}{U}: Level 3
> Whenever you cast an instant or sorcery spell, create a 1/1 blue and red Otter creature token with prowess.

**Required checks:** Entry creates blue/red Otter prowess; sorcery-speed sequential level 2 (3U) and 3 (5U), no skipping/repeat; level-2 target own instant/sorcery graveyard card rechecked; Consign countering level trigger does not undo level; level-3 instant/sorcery casts create tokens, copies do not; Orb does not suppress Class entry; bounce resets level.

**Missing/partial primitive blockers:** M04, M05, M06, M08, M09; P03 validates shared decisions.

**Bounded review:** Six independent XMage/Forge scenarios agree on selected public states, Class-level checkpoints and original target requests; Rust mechanics/replay/policy tests pass

**Remaining review gaps (retained verbatim):**

- copying and Class type/ability changes
- target restrictions and replacement effects
- full deck interaction and qualification

**Rules:** 717.2, 702.108, 400.7, 603.3.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/s/StormchasersTalent.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `65b693e8aa9f3759b3ea8562a75b3b4154ed3c8e3e4d5600322512dfdfc9f829`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/s/stormchasers_talent.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `4cd78fdb017a009283984362b5b30be220c0b9c24da9b55ff0085cfa7ef54003`.

**Existing evidence/source anchors:**

- `artifacts/differential/talent-comparison.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/talent.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/classes.rs` (source/test/reference only; existing).
- `crates/mtg-replay/src/rules.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/self_play.rs` (source/test/reference only; existing).
- `data/references/talent-fixture.json` (source/test/reference only; existing).
- `fixtures/talent` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiTalentAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiTalentAdapterTest.java` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- No literal-name original test found; mechanic-level applicability search remains required.

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD28 — Thundering Falls

Oracle `d2bcff58-7a8a-46ef-b6b3-39501d4c8e6e`;  Land — Island Mountain.

> ({T}: Add {U} or {R}.)
> This land enters tapped.
> When this land enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)

**Required checks:** Island Mountain gives U/R, nonbasic and enters tapped via replacement, not trigger; fetch eligible/Daze return legal; entry surveil trigger can be Consigned, Orb does not suppress land entry; source removed still surveils; private keep/mill updates delirium before spell resolution.

**Missing/partial primitive blockers:** M05, M06, M07, M08; P03 validates shared decisions.

**Bounded review:** Rust rules/policy/replay tests; four Thundering Falls scenarios validate shared mechanics against both pinned Java engines

**Remaining review gaps (retained verbatim):**

- continuous type/ability changes and land animation
- entry replacement effects and trigger suppression/multiplication
- targeted, modal, intervening-if, delayed and reflexive triggers
- surveil-event observers, replacement effects and additional-card effects
- full scoped-deck interactions and legal-decision comparisons

**Rules:** 305.6, 614.1c, 603.3, 701.25.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/t/ThunderingFalls.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `dbd1f1e0725f0cbf0101c016971d18623a616cf255df014b607211305ccabc5b`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/t/thundering_falls.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `87ef86113d24e9a4ee3ecb2fcd32d059b3fe9e510d2398e85609a0621cfe9710`.

**Existing evidence/source anchors:**

- `artifacts/differential/surveil-comparison.json` (historical bounded evidence; existing).
- `artifacts/reference-tests/xmage-surveil-baseline-result.json` (historical bounded evidence; existing).
- `artifacts/surveil-replays/manifest.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/surveil_lands.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/triggers.rs` (source/test/reference only; existing).
- `crates/mtg-replay/src/rules.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/self_play.rs` (source/test/reference only; existing).
- `data/references/surveil-land-fixtures.json` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiSurveilAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiSurveilAdapterTest.java` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- No literal-name original test found; mechanic-level applicability search remains required.

**Applicability:** Land play is a special action, not casting; spell modes/alternate spell costs N/A. Mana abilities do not use stack. Printed nonmana abilities still use stack.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD29 — Torpor Orb

Oracle `97326cad-b13c-4e52-82ce-850a39e5ff08`; {2} Artifact.

> Creatures entering don't cause abilities to trigger.

**Required checks:** Artifact static suppresses creature-entry-caused triggers of ANY permanent for both players, including Drake and tokens; not replacement/SBA nor Class/Falls entry or cast/prowess triggers; event-time Orb presence including simultaneous entry/removal, no retroactive suppression of stacked trigger.

**Missing/partial primitive blockers:** M06, M08; P03 validates shared decisions.

**Bounded review:** Eleven exact shared XMage/Forge/Rust projections and original target callbacks; Rust rules/replay/policy tests pass; whole-card qualification pending

**Remaining review gaps (retained verbatim):**

- permanent/spell copies and timestamp-dependent control layers
- continuous type/ability changes and general control restrictions
- protection, hexproof, replacement and death-trigger interactions
- full deck interaction and qualification
- one-or-more/intervening-if entry watchers and noncreature watcher sources; per-permanent creature watchers now covered

**Rules:** 603.6a, 603.10, 614.17.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/t/TorporOrb.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `a6711b01e959916ec8095b308f1af1476a6f5b4222a2e4d9c8aafc0a0792a36a`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/t/torpor_orb.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `644a16e430e06b58d56ad27d2576e9846a26e87854f64b1bff39fe203948faf6`.

**Existing evidence/source anchors:**

- `artifacts/control-replays/manifest.json` (historical bounded evidence; existing).
- `artifacts/differential/control-comparison.json` (historical bounded evidence; existing).
- `artifacts/reference-tests/TEST-org.mage.test.cards.replacement.TorporOrbTest.xml` (historical bounded evidence; existing).
- `artifacts/reference-tests/xmage-control-baseline-result.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/control.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/control.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/entries/tests.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/control.rs` (source/test/reference only; existing).
- `data/references/control-fixtures.json` (source/test/reference only; existing).
- `fixtures/control` (source/test/reference only; existing).
- `fixtures/entry` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiControlAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiControlAdapterTest.java` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/PersistTest.java`: testInteractionWithToporOrb; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/replacement/TorporOrbTest.java`: testWallOfOmens, testMoonshadow, test_OneOrMoreTokensEnter; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

**Existing original dispositions (unchanged, not rerun):**

- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/replacement/TorporOrbTest.java` / `testMoonshadow`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.replacement.TorporOrbTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/replacement/TorporOrbTest.java` / `testHushbringer`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.replacement.TorporOrbTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/replacement/TorporOrbTest.java` / `testWallOfOmens`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.replacement.TorporOrbTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/replacement/TorporOrbTest.java` / `testPitDweller`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.replacement.TorporOrbTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/replacement/TorporOrbTest.java` / `test_OneOrMoreTokensEnter`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.replacement.TorporOrbTest.xml`; differential `None`. Full original scope in audit.json.

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD30 — Unholy Heat

Oracle `b23cba46-6ed2-442d-bc39-7c4933f6b083`; {R} Instant.

> Unholy Heat deals 2 damage to target creature or planeswalker.
> Delirium — Unholy Heat deals 6 damage instead if there are four or more card types among cards in your graveyard.

**Required checks:** Creature OR planeswalker target (not player/battle); 2 or 6 based on four distinct graveyard card types at resolution, Heat not yet in graveyard; Channeler surveil and Bauble/fetch costs/Talent return may change threshold; shared cases creature-only.

**Missing/partial primitive blockers:** M03, M04, M05, M06, M08; P03 validates shared decisions.

**Bounded review:** Six Rust card tests, core resolution/rollback, replay and policy checks; three shared creature-target scenarios agree with XMage and Forge

**Remaining review gaps (retained verbatim):**

- planeswalker objects, targeting and loyalty damage
- general damage replacement/prevention and source damage modifiers
- continuous type changes and graveyard replacement effects
- full scoped matchup and legal decision coverage

**Rules:** 205.2, 608.2h, 120.3, 704.5g.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/u/UnholyHeat.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `e0a700d8d5bc8373cd2732ac5bda5bde4d900ddc5b56e2fc544339360092fae1`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/u/unholy_heat.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `ad72e0a755e62c196d009d6b38deae3433f30211f8c7ae071e7262d7a967bc2c`.

**Existing evidence/source anchors:**

- `artifacts/differential/heat-comparison.json` (historical bounded evidence; existing).
- `artifacts/heat-replays/manifest.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/unholy_heat.rs` (source/test/reference only; existing).
- `crates/mtg-core/src/game/characteristics.rs` (source/test/reference only; existing).
- `crates/mtg-replay/src/rules.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/self_play.rs` (source/test/reference only; existing).
- `data/references/unholy-heat-fixture.json` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/decks/importer/MtgjsonDeckImportTest.java`: testImport_Commander; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

**Applicability:** Normal casting, mana cost and printed instant/sorcery/permanent timing apply. Modes, alternate costs and activations only where printed; absent optional mechanisms are N/A, not implemented claims.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD31 — Volcanic Island

Oracle `c718911c-c955-4eb9-9e16-be4bd49a4e4e`;  Land — Island Mountain.

> ({T}: Add {U} or {R}.)

**Required checks:** Land Island Mountain, intrinsic U/R choice without stack and untapped entry; NOT Basic despite basic land types; fetch eligible and Daze-return eligible; Price counts, Wasteland targets; no matrix review must not inherit another dual review.

**Missing/partial primitive blockers:** M06, M07; P03 validates shared decisions.

**Bounded review:** Absent. No inference from another dual land.

**Remaining review gaps (retained verbatim):**

- No bounded matrix review; all whole-card obligations open.

**Rules:** 305.6, 205.4c, 605.1a.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/v/VolcanicIsland.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `b856d6ae56c5a25fb3489fab70d2957417df7a062e34f63318ecbe6a25a319e4`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/v/volcanic_island.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `c6f51beabc2b69939388436ae2f9d3346306fdb440887c03cdef3ff1eef6ed50`.

**Existing evidence/source anchors:**

- `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml` (historical bounded evidence; existing).
- `data/references/dual-land-fixtures.json` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/ConspireTest.java`: testWortTheRaidmotherWithSakashimaOnce, testWortTheRaidmotherWithSakashimaTwice; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/DisturbTest.java`: test_SpellAttributesOnStack2; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: ['@Ignore'].
- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/FreerunningTest.java`: testCommander, testNeither; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/PrepareTest.java`: changingPreparedPermanentCopyDoesNotChangePreparedSpellCopy, phasingPreparedCopyRecreatesSpellFromCurrentCharacteristics; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/PrototypeTest.java`: testCloneRegular, testClonePrototype, testTokenCopyRegular, testTokenCopyPrototype, testTokenCopyPrototypeLKI, testAbilityRemovalPre, testAbilityRemovalPost, testEssenceOfWild, testChainer, testMetamorphCopyA, testMetamorphCopyB, testReflectionA, testInstantaneousLKI; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/abilities/keywords/SpectacleTest.java`: SnapcasterMageWithSpectacle; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/battle/BattleDuelTest.java`: testDefeatedStifle; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/continuous/SplitSecondTest.java`: testCounterSpell; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/continuous/SubTypeChangingEffectsTest.java`: testKeepOtherTypes, testKeepOtherTypes2; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java`: testSimultaneousCardCopiesKeepReplicatePaymentsIndependent; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

First 10 of 32 literal-name candidate files shown; complete paths/methods/disabled markers and hashes in audit.json. Common land/Bolt mentions are not necessarily direct tests.

**Existing original dispositions (unchanged, not rerun):**

- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCardWithReplicateAgainstChalice`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testAngelsGrace`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCard`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCardButDontCast`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopiedCardWithTwoGrantedReplicateAbilities`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testCopyCardWithReplicate`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testImprint`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testSilence`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.
- xmage: `Mage.Tests/src/test/java/org/mage/test/cards/copy/IsochronScepterTest.java` / `testSimultaneousCardCopiesKeepReplicatePaymentsIndependent`: passed; evidence `artifacts/reference-tests/TEST-org.mage.test.cards.copy.IsochronScepterTest.xml`; differential `None`. Full original scope in audit.json.

**Applicability:** Land play is a special action, not casting; spell modes/alternate spell costs N/A. Mana abilities do not use stack. Printed nonmana abilities still use stack.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

## CARD32 — Wasteland

Oracle `09a70ae8-3859-4a09-901d-dce063fa3b5f`;  Land.

> {T}: Add {C}.
> {T}, Sacrifice this land: Destroy target nonbasic land.

**Required checks:** Tap for colorless without stack OR tap/sacrifice to destroy nonbasic land via stack; cannot target basics, typed duals remain nonbasic; fetch sacrifice/Daze return makes target gone, costs not refunded; Consign cannot counter activated Wasteland; controller vs owner and priority/SBAs.

**Missing/partial primitive blockers:** M04, M05, M06, M07, M08; P03 validates shared decisions.

**Bounded review:** Rust rules/replay tests and three shared XMage/Forge activation/final projections

**Remaining review gaps (retained verbatim):**

- continuous land type, supertype and ability changes
- targeting restrictions, protection and ward
- indestructible, regeneration and destruction replacement effects on lands
- tap and sacrifice triggers
- mana abilities during spell payment
- complete intermediate legal-decision and stack-target comparisons

**Rules:** 602.2, 605.1a, 608.2b, 701.8.

**Pinned reference implementations:**

- `.tmp/references/xmage/Mage.Sets/src/mage/cards/w/Wasteland.java` @ `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`; SHA-256 `e23214a02b35da5a10485a466eab511a3969e2a192343ad6ef3c1d64b4ac1838`.
- `.tmp/references/forge/forge-gui/res/cardsfolder/w/wasteland.txt` @ `75a77f431f84c32dda05c43a44980acbaef872f0`; SHA-256 `60c558303c1fb015a6c72a4066f72a581d7a9ca1d05859da475a79f310993933`.

**Existing evidence/source anchors:**

- `artifacts/differential/lands-comparison.json` (historical bounded evidence; existing).
- `crates/mtg-cards/tests/wasteland.rs` (source/test/reference only; existing).
- `crates/mtg-replay/src/rules.rs` (source/test/reference only; existing).
- `crates/mtg-runner/tests/self_play.rs` (source/test/reference only; existing).
- `fixtures/lands/fetchRespondsToWasteland.json` (source/test/reference only; existing).
- `fixtures/lands/stifleWasteland.json` (source/test/reference only; existing).
- `fixtures/lands/wastelandDestroysDual.json` (source/test/reference only; existing).
- `tools/adapters/forge/MagicAiLandAdapterTest.java` (source/test/reference only; existing).
- `tools/adapters/xmage/MagicAiLandAdapterTest.java` (source/test/reference only; existing).

**Original-case discovery (not new execution):**

- `Mage.Tests/src/test/java/org/mage/test/cards/continuous/AngelOfJubilationTest.java`: testOpponentCanSacrificeNonCreatureSource; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].
- `forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloGraveyardLandsTest.java`: aHandWithDarkDepthsTheStageAndTwoSourcesIsKept, theLondonMulliganKeepsDarkDepthsAndTheStage, cropRotationWaitsWhenTheStageCouldNotBePaidForAfterwards, aLandHeavyHandIsKeptByALandsDeckButNotByAnAggroDeck, theMulliganDecisionDoesNotPrintActivatorWarnings, cropRotationFetchesDarkDepthsThenTheStage, darkDepthsWaitsForTwoSourcesAndThenIsPlayedBeforeAnotherLand, aDredgeOneLanderWithACastableLootingIsKeptButNotWithoutOne; Literal-name original candidate; applicability/translation pending; Q01 did not execute. Disabled markers: [].

**Applicability:** Land play is a special action, not casting; spell modes/alternate spell costs N/A. Mana abilities do not use stack. Printed nonmana abilities still use stack.
All objects: controller/owner, new zone identity, simultaneous SBAs/events and replacements must be checked where reachable; no unprinted duration is invented.

