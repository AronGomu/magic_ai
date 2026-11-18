# CARD15 Island and CARD20 Mountain

Both identities remain controlled slices at base `117453bc520f854ce7974ea9e36e08dcde43fb84`. This packet applies the registered implementations through the ordinary decision APIs. The [validation receipt](validation.json) binds the Rust and native builds, commands, outcomes, inputs and retained outputs.

## Acceptance mapping

The same criteria apply to both tickets. Tests are in [basic_land_decisions.rs](../../crates/mtg-runner/tests/basic_land_decisions.rs).

| Acceptance item | Island | Mountain | Disposition |
| --- | --- | --- | --- |
| 1. Q01/C03 identity, prior evidence and prerequisites | [Q01 CARD15](../coverage/q01/CARDS.md#card15--island), [C03 frozen row](../coverage/c03/backlog.json) `identities.b2c6aa39-2d2a-459c-a555-fb48ba993373` | [Q01 CARD20](../coverage/q01/CARDS.md#card20--mountain), [C03 frozen row](../coverage/c03/backlog.json) `identities.a3fb7228-e76b-4e96-a40e-20b5fed75685` | Existing checklist item satisfied |
| 2. Costs, timing, target, duration, zone and interactions | Blue activation, staged casting, payment during Daze resolution, Daze return candidate, Tarn search and Basic exclusion | Red activation, staged casting, payment during Daze resolution, Daze return rejected, Mire/Tarn search and Basic exclusion | Ordinary cases covered. The continuous and replacement branches below remain open |
| 3. Applicable originals, authored regressions and native comparisons | XMage `ManaFlareTest#testIsland` and `ManaPoolTest#test_MultipleMana_OneXPart` as bounded companions. Selected native Daze/Price projections and R02 provide independent comparison evidence | XMage `ManaPoolTest#test_OneMana_OneSpell` and `#test_MultipleMana_OneXPart`. Selected native Daze/Price projections and R02 provide independent comparison evidence | Fresh paired land-play and pool-boundary comparisons passed. Exact funding and basic-fetch comparisons remain open |
| 4. Bot, human forms, replay, perspectives and illegal input | Seeded blue Harbor matches plus rules replay, both seat permutations through `Session` | Seeded red Harbor matches plus rules replay, both seat permutations through `Session` | Headless engine and Session covered. Card-specific actual live forms and production admission remain open |
| 5. Ticket-local pinned record and qualification decision | [Validation receipt](validation.json), Island Oracle row and definition hash | [Validation receipt](validation.json), Mountain Oracle row and definition hash | Evidence published. Whole-card gate remains closed |

## Ability and interaction evidence

- [Land play, tap and staged cast](../../crates/mtg-runner/tests/basic_land_decisions.rs) uses each actual basic definition and a project-authored colored instant. The land is a special action under CR 305.1–.3 and 116.2a. Spell casting, spell targets and mana payments for playing the land are inapplicable. It requires the active player, main phase, priority and empty stack, and consumes one ordinary land play. The test rejects a nonempty-stack attempt, another land the same turn, an opponent's turn attempt and stale zone identities. Hand-to-battlefield gives a new untapped object.
- CR 305.6 and 605.1a/605.3 govern the intrinsic tap ability. Target selection is inapplicable. One activation taps the current controlled permanent, immediately adds exactly one mana of the printed subtype color, preserves priority and makes no stack item. The pool is unchanged after only one pass and empties when the step ends under CR 106.4. A continuous duration and a simultaneous event intrinsic to either land are inapplicable. The M06 characteristic changes and M07 external payment/replacement interactions below still apply.
- [Casting and resolution funding](../../crates/mtg-runner/tests/basic_land_decisions.rs) checks wrong color, wrong controller, duplicate funding, tapped sources and a prohibited ordinary tap during resolution. The staged announcement exposes the exact payable color and only the funded spell reaches the stack. Alternate Daze offers the actual Island and rejects Mountain atomically. Both lands independently fund the generic payment during resolution without a new priority boundary or a mana ability stack item.
- [Fetch decisions and Basic exclusion](../../crates/mtg-runner/tests/basic_land_decisions.rs) covers actual Mire → Mountain and Tarn → Island/Mountain choices. It checks candidates, paid costs, search privacy, rejection of a wrong subtype, untapped entry with a new ID and no normal land-play consumption. The [existing all-fetch regression](../../crates/mtg-cards/tests/fetchlands.rs) additionally tests other featured fetch subtype predicates. Price counts one nonbasic per seat in the new mixed case, even with Volcanic Island representing two subtypes. Wasteland offers the nonbasics and rejects both tested basics before costs are applied.
- [Headless match decisions](../../crates/mtg-runner/tests/basic_land_decisions.rs) uses the ordinary Generalist bot and validated Session queries/submissions. Both colors produce completed ordinary recordings with each seat separately controlled through the human API. Each matches all of the bot recording's decisions, seeds, checkpoints and result after normalizing the recorded game name and truthful human/bot provenance. The tests compare both permitted perspectives at every game decision, check hidden hand identities and prompts, reject wrong actor/illegal/stale requests and verify untampered replays. Rules replay rejects a mutated mana observation for each seat separately.
- [R02](../r02/REPORT.md) provides actual Mire → Thundering Falls → keep/mill callbacks, paid costs, tapped entry and a private Island surveil. It supports the shared fetch/payment route and the distinction between placing a fetched land and playing a land. It leaves direct basic selection, entry replacement and the complete response matrix to their own evidence. [P03](../P03.md) supplies the representative live-worker contract. The new Session tests bind the land actions to that API.

## Executed validation

- The new Rust suite passed five tests, with 14 retained recordings across rules scenarios and seeded matches. The 45 related Rust tests include P03, R02, M06 consumers, M07 payment, Daze, fetch, lands, and Price. Focused Rust formatting, strict Clippy and a fresh runner build passed.
- Five unchanged XMage original methods passed with zero skips in a fresh pinned source export. Both earlier Rust fixture-development failures are retained in the receipt.
- Ten fresh schema-59 Rust replays passed verification. Eight agreed with both retained native projections, including both Daze cases, three active Price cases, two Wasteland cases and Flooded Strand to Tundra. `priceCasterLoses` and `priceDraw` agree with Forge and reproduce the R01 XMage difference at `/players/0/graveyard` after game termination. The native receipt checks bind the earlier logs, JUnit XML, exact adapters, fixture hashes and native output hashes.
- Session evidence includes ten `PlayLand` actions per seat for each color and eleven and nine staged payments respectively. The recording keeps the original human/bot attribution. The shared BUILD lock, headless settings and exact commands are in the [receipt](validation.json).

## Original-case dispositions and exact remaining gates

- A literal land name is frequently deck setup or a payment source for another ability. The broad Q01 inventories stay intact. The re-executed XMage methods are listed individually in the receipt with pinned original source, JUnit evidence and license. `ManaFlareTest#testIsland` is an off-mirror mana-trigger companion. `ManaPoolTest#test_MultipleMana_OneXPart` is an X-payment companion with deliberate floating mana. The two `BloodMoonTest` methods cover nonbasic subtype overwrite and timestamp ordering with Spreading Seas. They are upstream companions for M06, with separate applicability from the unchanged basics. These methods do not establish a corresponding complete Rust translation. The receipt also preserves the shared differential scope and separates prior skipped/disabled status from this run.
- The [M06 consumer test](../../crates/mtg-replay/tests/m06_consumers.rs) is evidence for current subtype, mana, Daze, fetch, Price and Wasteland routing after a bounded additive/removal effect. The [pinned subtype comparison](../m06-integration/LAND_SUBTYPE_NATIVE.md) now covers subtype setting, ability removal and restoration, and dependency/timestamp ordering. The Session, live forms and broader layer matrix remain open.
- The bounded M07 casting and Daze resolution windows are exercised. Interactive funding replacements during resolution, broader payment modifiers, off-mirror mana-trigger/replacement ordering, and external replacement of ordinary basic-land entry still need applicable coverage. A bare basic has no intrinsic replacement or simultaneous effect of its own. [M07 staged payment](../m07/STAGED_MANA_PAYMENT.md#open-branches)
- Existing independently executed native cases cover selected projections. The [fresh paired reference run](play-mana-native-receipt.json) covers first land play, the second-land and opposing-turn limits, and the main-to-combat pool boundary. Exact basic-fetch selections and both in-payment colors remain open. Historical candidate and discrepancy evidence remains authoritative for its own source. R01's two Price terminal-container differences are separate from the active-game Basic exclusion branch. [R01 report](../r01/REPORT.md)
- The hosted human test stimulates the Session API. Card-specific live hand-to-battlefield, mana-source activation and staged-payment form round trips are pending. Both identities still have `controlled slice only` and `whole_card_support_certified=false` in the frozen matrix, and both retain `platform_unresolved` alongside `legal_in_reviewed_window`. The production Session constructor and qualified replay verifier reject the unqualified fixture. Actual featured lists remain blocked by `unsupported_or_unqualified` and `whole_card_and_deck_qualification_pending_A01`. Release admission needs reviewed whole-card evidence, verified list legality and a validated catalogue passed to the production gate. [Frozen pool report](../../data/selected-pool/frozen/REPORT.md) · [Production validation](../../crates/mtg-runner/src/matches.rs)

[P01 inventory](../../tickets/parallel-implementation/p01-reconcile-card-implementation-and-qualification-coverage.md),
[P02A registration](../../tickets/parallel-implementation/p02a-expand-deterministic-family-registration-alongside-current-registration.md),
bounded P03/R02 integration and frozen C03 definition review are evidence inputs. The commit contains the new regression suite and ticket-local evidence. Existing shared assets, catalogue entries, pinned comparisons and historical receipts were preserved.

## Immediate mana and land-play comparison

Fresh pinned XMage and Forge runs matched Rust on Island and Mountain.
For each card, the acting player played the land untapped and could tap it
immediately for its printed color without putting an item on the stack.
An opposing land play during that turn and the acting player's second
land play were both rejected. Rust verified both seat orientations. Native
adapters executed the first seat. The [receipt](play-mana-native-receipt.json)
binds the projections, successful logs, native revisions, and the first
XMage build failure against the Java 8 test target.

Use [the native runner](../../tools/basic-lands-native/run.sh) with a fresh
output directory and `forge xmage`. Run the
`basic_land_special_action_and_immediate_mana_match_native_boundaries` Rust
test under the common BUILD lock, with `MAGIC_BASIC_LAND_ARTIFACTS` set to
a fresh directory. Compare each Rust JSON output with both native outputs
of the same name. The follow-up compares the transition from the first
main phase to beginning of combat. Both pinned engines and Rust show an
empty mana pool at the new step for both lands. Rust also verifies that
the first pass alone leaves the mana available. Forge advances through
its phase handler without handing out priority, so the comparison covers
the step boundary. Exact staged payment and basic-fetch decisions, live
client evidence and production qualification remain open.
