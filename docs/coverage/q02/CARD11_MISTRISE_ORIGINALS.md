# CARD11 Mistrise Village originals

XMage passed all five methods of `MistriseVillageTest` from revision
`688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`. The test source matched the pinned
Git blob before and after Maven. Four methods directly exercise Force of
Negation. The fifth establishes the same next-spell rule using Counterspell
against creature spells. All five pass through the Rust Session in both seat
orders, with their original zone and playability assertions checked.
[Pinned original](https://github.com/magefree/mage/blob/688ee53a9a2dc4646bf0588cd900f2ab91ca45e8/Mage.Tests/src/test/java/org/mage/test/cards/single/tdm/MistriseVillageTest.java#L47-L216) · [JUnit report](card11-mistrise-raw/xmage-junit.xml.gz) · [Native game log](card11-mistrise-raw/xmage-magetest.log.gz)

| XMage method | Script and asserted outcome at the original stop |
| --- | --- |
| `testCounter` | One Village activation protects Bear Cub in the first main phase. Counterspell resolves unsuccessfully and Bear Cub enters. A second Counterspell puts Balduvian Bears into the graveyard in the second main phase. Both Counterspells are in B's graveyard at turn-one end step. |
| `testCastCounterAfterCastingSpell` | Narset uses the protection and resolves. The −2 finds and reveals Stock Up. B pays {1}{U}{U} to counter and exile Stock Up in the second main phase. Narset and Aether Spellbomb are on A's battlefield and Negation is in B's graveyard at turn-one end step. |
| `testMultipleMistrise` | Two Village abilities resolve before Narset is cast. Both effects apply to that cast. The playability probe offers Force of Negation against Narset. B pays the printed cost and Narset resolves. The −2 finds Aether Spellbomb, which the second Negation counters and exiles. Narset remains on A's battlefield and both Negations are in B's graveyard at turn-two end step. |
| `testMultipleMistriseNotConsecutive` | The first Village protects Narset. After the −2 finds Aether Spellbomb, a second Village activation protects that spell in the second main phase. Both Negations go to B's graveyard, with Narset and Spellbomb on A's battlefield at turn-one end step. The last counter attempt's source comment reads “Successful counter”. The original assertion and native log show Spellbomb survives. |
| `testCastingMultipleSpells` | A casts Hieroglyphic Illumination above already protected Narset. Illumination has no protection and resolves first, drawing Aether Spellbomb and a Mountain. The first Negation fails on the same Narset stack identity. The second puts Spellbomb in exile. Narset remains on the battlefield and both Negations are in B's graveyard at turn-two end step. |

The Rust fixtures start in turn-one precombat main with the original prepared
hand, battlefield and library counts. Both libraries include the 71-Mountain
default deck. Explicit library additions are above those Mountains, and the
original test mode skips opening draws. The Counterspell method's initial
shuffle permutes only identical Mountains. Rust pays with eligible basic
lands from the prepared battlefield. The native log binds the casts, targets
and explicit choice of the normal cost when pitching the spare Force is
available. It does not identify the individual lands used by auto-payment.
Narset's recorded random tape permutes three identical Mountains among the
bottomed cards. XMage's exact hidden bottom order is unavailable.
[Pinned default deck](https://github.com/magefree/mage/blob/688ee53a9a2dc4646bf0588cd900f2ab91ca45e8/Mage.Tests/RB%20Aggro.dck) · [Rust Session ports](../../../crates/mtg-runner/src/session/q02_mistrise_originals.rs)

## Rules and observable decisions

Mistrise Village uses the entry-replacement path and the controller's current
Mountain or Forest subtypes. Its ordinary {T} mana ability adds {U}. Its
{U}, {T} ability uses staged mana payment and resolves from the stack.
The mana preview excludes the Village paying the tap cost. The Session checks
unfunded, self-funded and stale activations against the full snapshot and
both perspectives. Separate ordinary actions check entry with basic and
nonbasic subtype matches, the opponent's Mountain, source removal in
response, the opponent's intervening spell and cleanup expiry.

Resolution prepares a grant for the controller's next committed cast. The
grant follows that stack identity and is cleared on its zone change. An
already stacked spell, an ability, and a spell copy placed onto the stack
leave the pending grant alone. Force of Negation can legally target a
protected noncreature spell. Its mana stays spent and its target stays on
the stack when the counter is prohibited. On a successful counter the target
enters its owner's exile with a fresh zone identity.
[Counter resolution](../../../crates/mtg-core/src/game/countering.rs) · [Rules 113.7a, 514.2, 601.2i, 614.12, 701.6 and 707.10](../../../data/rules/MagicCompRules-20261106.txt)

Narset uses a castable legendary planeswalker, real loyalty payment and the
existing opponent draw-limit rule. The −2 offers a private look, optional
noncreature and nonland selection, a public reveal of the selected name, a
library-to-hand move and deterministic random bottoming. A single optional
card choice represents XMage's confirmation and selection. The Session rejects
a Mountain selection and checks that neither the opponent prompt nor their
observation exposes the looked-at cards. Both seats see the revealed name
after the valid choice.
[Opt-in definitions](../../../crates/mtg-cards/src/mistrise_companions.rs) · [Resolution machinery](../../../crates/mtg-core/src/game/resolution.rs)

## Evidence and limits

Each recording stops at the original turn-one or turn-two end step. Sealing
re-executes every decision and compares both live Session observations at
every checkpoint. The standalone verifier loads the opt-in definitions,
checks the complete rules recording, and checks every original named
zone-count assertion against both final observations. All ten recordings
verify. The headless Rust batch passed 455 tests, including 12 app-local
form tests. Eight library tests were ignored by default.
[Standalone verifier](../../../crates/mtg-runner/examples/verify_card11_mistrise.rs) · [Validation receipt](card11-mistrise-receipt.json) · [Rust rules recordings](card11-mistrise-raw/rust-recordings.tar.gz)

The Forge `aWorkingOmniscienceWithAWinCardInHandIsAConfidentWin` hit in Q01
uses a Show and Tell deck and asserts Forge's win classification before and
after Omniscience enters. Its deck has Counterspell. Force of Negation appears
in the separate Living End list used to assert mass-reanimation classification.
Those uses supply no Force of Negation rules assertion.
[Pinned Forge method and adjacent deck](https://github.com/Card-Forge/forge/blob/75a77f431f84c32dda05c43a44980acbaef872f0/forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloComboTest.java#L446-L514) · [Cheat deck](https://github.com/Card-Forge/forge/blob/75a77f431f84c32dda05c43a44980acbaef872f0/forge-gui-desktop/src/test/java/forge/ai/FlatMonteCarloComboTest.java#L314-L316)

The companion definitions cover the printed actions exercised by these
originals. Spellbomb's activated abilities, Illumination's cycling and
Narset's planeswalker subtype metadata are outside this port. A follow-up
records strategic Generalist use of the Village activation. Qualified
manual play and the remaining whole-card gates are tracked in the
counterspell ledger.
[Generalist evidence](CARD11_MISTRISE_GENERALIST.md) · [Counterspell ledger](COUNTERS.md#remaining-gates)

## Reproduction

```sh
out=$(mktemp -d)
tools/card11/run-mistrise-original.sh "$out/xmage"
tools/card11/run-mistrise-rust.sh "$out/rust"
```

Both runners use the exclusive Git-common `magic-ai-serial-build.lock` for
builds. Maven uses a pristine archive, isolated offline cache and a private
JVM home. The Rust test suite and app-local forms run with the display,
Wayland, X authority, session bus and desktop runtime variables unset. Java
uses headless AWT. No host workspace, compositor or host input is involved.
[Test focus policy](../../TEST_FOCUS_POLICY.md)
