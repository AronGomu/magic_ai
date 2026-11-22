# Snow-Covered Swamp C03 and A01 validation

Snow-Covered Swamp supplies the last missing definition for three frozen Dimir
Tempo variants at base `534bec4a`. Each runs one main-deck copy. There are 28
copies across 26 frozen variants. The compiled roster goes from 192 to 195 of
1,595 variants with complete main and sideboard definitions. All three still
have `play_accepted: false` in the frozen
admission records. [Variant IDs and roster audit](identity-a01.json) ·
[Dimir Tempo deck gate](../../../../tickets/parallel-implementation/selected/deck-06.md)

The compiled registry covers 134 of 745 selected identities, up from 133. The
literal source audit covers 133, up from 132, because it omits the existing
Veil of Summer definition. The two audits agree on the completed variants.
The full serialized registry comparison found one new card entry and one new
Snow metadata entry. [Registry audit](identity-a01.json)

## Printed definition and play

The frozen Oracle face is a colorless, mana-value-zero Basic Snow Land — Swamp
with black color identity. The parenthetical mana text describes the intrinsic
ability granted by the Swamp subtype. The definition reuses `BasicLand` with
black mana and the shared printed Snow metadata. The Basic supertype supplies
the deck copy-limit exception. The land's special action and intrinsic mana
ability have no targets, triggered abilities, entry replacements, or generated
objects. CR 100.2a, 202.3a, 205.4, 207.2a, 305, and 605.
[C03 Oracle owner](../../../../tickets/parallel-implementation/selected/card-d8239a86-7184-4005-ba1e-2dddcd756c47.md) ·
[Registration](../../../../crates/mtg-cards/src/graveyard_lands_family.rs) ·
[Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt)

| Window | Verified in both seats |
| --- | --- |
| Play and tap | From a private hand, the land enters untapped with a fresh public identity. Playing it consumes the ordinary land play. It taps immediately for exactly one black mana with an empty stack. The mana survives a priority pass and expires at the step boundary. |
| Fetch | Bloodstained Mire, Polluted Delta, Marsh Flats, and Verdant Catacombs each offer Snow-Covered Swamp by subtype. Scalding Tarn excludes it. Activation pays 1 life and sacrifices the source. The actor's private search puts the chosen land onto the battlefield untapped with a new identity and leaves the land play available. The remaining library shuffles once. |
| Snuff Out | A controlled battlefield Snow-Covered Swamp enables the four-life alternative on the opponent's turn. A Snow-Covered Island, the same card in the caster's graveyard, and the opponent's Snow-Covered Swamp fail the condition. Paying life puts Snuff Out on the stack targeting Grizzly Bears. A black creature is ineligible. |
| Massacre | A controlled Snow-Covered Swamp and an opposing Plains enable the mana-cost waiver. A Plains on the caster's side or a Swamp only on the opponent's side fails the condition. Resolving the waived cast puts both Bears in the graveyard and leaves the Wurms at 4/2. |

The Rust windows check atomic rejection of wrong actors, stale objects,
ineligible search and spell choices, extra land plays, and invalid mana
activation. The shared match test funds a complete three-game development
match with 44 Snow-Covered Swamps per deck. Its bot recording and its two
headless human-seat recordings agree on decisions and both observations,
with the human/bot provenance captured in each record.
[Rust rules and Session tests](../../../../crates/mtg-runner/tests/basic_land_decisions/snow_covered_swamp.rs) ·
[Spell windows](../../../../fixtures/snow-covered-swamp/windows.json)

## Pinned native comparisons

Forge and XMage match all 22 seat-specific Rust projections. The projections
cover land entry and tap, fetch candidates and costs, and the alternative cost,
stack, and resolution states for Snuff Out and Massacre. The pinned runner
reuses the existing Snuff Out and Massacre adapters with the Snow-Covered Swamp
fixtures. The source census, adapter hashes, and JUnit XML are in the archive.
[Exact comparisons](comparison.json) ·
[Pinned native runner](../../../../tools/snow-covered-swamp/run-native.sh)

Forge's exact-name hits are deck inputs. The unchanged Mill deck-plan print
diagnostic ran successfully. The Vintage meta deck input is incidental to a
broader benchmark. XMage passed seven unchanged cases. Serra Paragon's
graveyard land play lets the Snow and ordinary Swamps fund Sinkhole. Five
Draugr Necromancer cases spend mana from Snow sources as other colors on
ice-counter exile casts, including ordinary, Adventure, and modal double-faced
cards. The Masters Edition II original checks booster land generation. These
cases retain their native scope. [Original case inventory and XML](raw.tar.gz)

## Replay and evidence preservation

The stock runner verified all 22 prepared rules recordings at 90 checkpoints
and reproduced 180 seat observations. It rejected an altered second-seat Snow
characteristic, a changed fetch tape, and an invalid Snuff Out cost. Repeated
execution reproduced the 22 rules recordings, 22 projections, and three
development match recordings byte for byte. The latter use the existing
authored fixture spells and verify with their fixture catalogue in process.
[Validation receipt](receipt.json) · [Raw recordings and logs](raw.tar.gz)

The S02 freeze, 846 generated C03 files, 94 historical runtime sources, and
both historical A01 audit hashes verified. The 18 archived Snow-Covered Island
and Mountain projections matched the current bytes. The accepted P02B catalogue
hashes passed. Re-executing 364 existing prepared recordings preserved
their traces after recomputing the build and catalogue hashes. All 19 basic-land
tests, 685 workspace library tests, 36 catalogue and historical tests, and 23
Python tests passed. The library run reports eight ignored child-only fixtures.
Formatting passed. The optional Clippy run was stopped while queued on the
shared build lock.
The archive retains the first fixture compile error and the initial historical
verification run that needed the ignored primary-checkout evidence paths.
[Validation receipt](receipt.json)

All test execution was headless. Rust used in-process actions and the stock
diagnostic runner. Forge and XMage used headless JVMs, disposable source and
Maven paths, and test callbacks. Builds held Git's common
`magic-ai-serial-build.lock` with host display and session endpoints cleared.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

## Remaining qualification

C03 still requires independent whole-card review on the integration head,
including the broader interaction and native-original dispositions. The controlled
mana pool tracks color and amount. Snow-source payment and provenance, such as
the Draugr Necromancer cases, remain open under M07. P03 live human acceptance
for the card remains open. The three Dimir Tempo variants still need production
admission and exact-variant acceptance through the deck gate. A01 requires
qualified paired matches, sideboarding, worker-count parity, and equivalent
traces after interruption and resume.
[Mana and compound-cost gate](../../../../tickets/parallel-implementation/m07-complete-mana-payment-and-compound-cost-transactions.md) ·
[A01 acceptance criteria](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

In a clean checkout with the pinned native sources and offline Maven cache,
extract the validation scripts from the archive. Set `SNOW_SWAMP_REFERENCE_DEPS`
when the native dependencies live outside the primary checkout's `.tmp`.
The historical Python checks use the preserved local inputs listed in the receipt.

```bash
run=$(mktemp -d /var/tmp/snow-swamp.XXXXXX)
bundle=docs/coverage/c03/snow-covered-swamp/raw.tar.gz
tar -xzf "$bundle" -C "$run" scripts
mkdir "$run/rust" "$run/repeat"
bash "$run/scripts/run-validation.sh" "$run"
bash "$run/scripts/export-base.sh" "$run"
python3 "$run/scripts/verify-replays.py" "$run"
for engine in forge xmage; do
  tools/snow-covered-swamp/run-native.sh "$engine" "$run/$engine"
done
python3 tools/snow-covered-swamp/compare.py fixtures/snow-covered-swamp/windows.json \
  "$run" "$run/comparison.json"
PYTHONPATH=tools python3 tools/snow-covered-swamp/audit.py \
  "$run/base-catalogue-export/turn-definitions.json" \
  "$run/catalogue-export/turn-definitions.json" "$run/identity-a01.json"
```
