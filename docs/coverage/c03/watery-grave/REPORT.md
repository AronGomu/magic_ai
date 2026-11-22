# Watery Grave A01 and C03 validation

Watery Grave supplies the last missing definition for three frozen Dimir Tempo
variants at base `e99e4668`. The compiled catalogue rises from 131 to 132 of
745 selected identities. The source scanner counts 130 to 131 because it
omits the existing Veil of Summer registration. Both counts yield the same
roster change, from 182 to 185 of 1,595 definition-complete variants. Watery
Grave accounts for 33 main-deck copies across 28 variants. The three newly
complete variants still have `play_accepted: false` in the frozen admission
records. [Frozen Oracle and roster audit](identity-a01.json) ·
[Dimir Tempo gate](../../../../tickets/parallel-implementation/selected/deck-06.md)

## Printed clauses

The frozen card is a colorless nonbasic Island Swamp with mana value zero and
blue-black color identity. Its subtypes supply one blue or one black mana per
tap. The typed-land definition shares Steam Vents' two-life as-enters
replacement on both the hand-play and fetch routes. These clauses have no
targets, spells, triggered abilities, keywords, or generated objects.
[Frozen C03 identity](../../../../tickets/parallel-implementation/selected/card-fc9ec820-4245-4a96-b009-5308a818ca58.md) ·
[Registration](../../../../crates/mtg-cards/src/graveyard_lands_family.rs#L339)

| Window | Verified result in both seats |
| --- | --- |
| Play and pay | Pay 2 life and use one land play. The new permanent can tap at once for either color, producing one mana with no stack item. |
| Fetch and pay | Flooded Strand finds the Island and Bloodstained Mire finds the Swamp. The fetch costs 1 life and is sacrificed at activation. The fetched permanent enters for 2 more life and leaves the land play available. |
| Decline or insufficient life | The land enters tapped and cannot produce mana immediately. The bot declines in payable windows on both routes. Polluted Delta offers Island, Swamp and one copy of Watery Grave as search candidates. |
| Exact life or prohibited payment | Both entry routes permit payment down to zero, followed by a state-based loss after entry. A prepared Angel of Jubilation suppresses the hand-play payment at 20 life. |
| Blood Moon | The prospective entrant loses its printed replacement and its two intrinsic mana abilities. It enters untapped as a Mountain and makes red mana. |

Both routes assign a fresh battlefield identity. Fetch resolution presents the
search and entry choices to the actor, then shuffles the remaining library
once. Wrong-seat, stale, ineligible and unrelated submissions preserve the
Session revision and full game state. Each authored window enters a single
land. Simultaneous costs under CR 614.12b and compound replacement ordering
are outside these cases. [Paired Session tests](../../../../crates/mtg-runner/src/session/steam_vents_tests.rs) ·
[Shared windows](../../../../fixtures/watery-grave/windows.json) ·
[Pinned comprehensive rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Pinned native comparisons

Forge matched Rust in all 18 seat-specific windows. XMage matched 16. In
both Blood Moon windows, XMage offered the payment and entered Watery Grave
tapped on decline. Rust and Forge applied Blood Moon to the prospective
entrant under CR 614.12 and 305.7. The comparison retains both divergent
traces for R01, consistent with the earlier Steam Vents result.
[Exact comparison](comparison.json) · [Engine pins](../../../../data/reference-engines.json) ·
[Steam Vents evidence](../steam-vents/REPORT.md)

Seven unchanged Forge originals and six unchanged XMage originals passed.
XMage's direct Watery Grave cases cover black mana with Mana Flare and blue
mana selection during automatic funding. Forge's Watery Grave name hits are
deck inputs. Two such Dimir AI scenarios ran unchanged, alongside the
Stomping Ground fetch decision, Blood Moon land-type case and three Steam
Vents funding cases. The remaining Forge deck-list mentions are incidental
to the other AI scenarios. The unchanged XMage Valakut mass-entry and Forge
Wurm funding sequences supply native context for interactions beyond the
authored Rust windows. [JUnit, source hashes and original-test inventory](raw.tar.gz)

## Strict replay and preservation

Two runs reproduced 24 strict recordings and 18 comparison projections byte
for byte. The stock runner verified 22 recordings and the headless desktop
diagnostic reproduced 200 seat perspectives across 100 checkpoints. Only
the actor received each private prompt and action payload. Both binaries
rejected an altered entry payment, an ineligible fetch choice and a tampered
second-seat observation. The two payment-prohibition recordings used a
test-local Angel of Jubilation and passed strict replay in process.
[Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

The frozen S02 outputs, 846 generated C03 files, both historical A01 audits
and 94 historical source bindings verified. The worktree initially lacked the
ignored historical files required by the C03 verifier. The rerun read those
inputs through temporary links to the primary checkout. The accepted P02B
catalogues verified, and all 18 current Steam Vents projections matched the
archived Steam Vents bytes. [Validation receipt](receipt.json)

The workspace library run passed 675 tests with eight child-only fixtures
ignored. The card and replay suites passed 258 tests, focused runner
integration passed 45, and desktop replay passed 11. Formatting,
default-feature all-target Clippy with warnings denied, and 35 Python tests
passed. [Validation receipt](receipt.json)

## Remaining qualification

R01 disposition of the XMage discrepancy, independent C03 whole-card review,
manual live desktop acceptance, and production deck admission remain open. A01
still requires paired full matches with sideboarding, worker-count parity, and
resumed campaign trace equivalence.
[C03 card ticket](../../../../tickets/parallel-implementation/selected/card-fc9ec820-4245-4a96-b009-5308a818ca58.md) ·
[A01 acceptance criteria](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Rust used the common Git `magic-ai-serial-build.lock`, in-process Session
actions, the diagnostic CLI and a private runtime directory. Native tests used
headless JVMs with disposable source, Maven and Java runtime paths. Host
display, compositor and session endpoints were cleared. The tests used no
host desktop or input. [Test focus policy](../../../TEST_FOCUS_POLICY.md)

```bash
run=$(mktemp -d /var/tmp/wg.XXXXXX)
mkdir "$run/rust"
bundle=docs/coverage/c03/watery-grave/raw.tar.gz
tar -xOzf "$bundle" rust/run-validation.sh >"$run/run-validation.sh"
tar -xOzf "$bundle" rust/verify-replays.py >"$run/verify-replays.py"
bash "$run/run-validation.sh" "$run/rust"
python3 "$run/verify-replays.py" "$run/rust" "$run/rust/target/debug"
tools/steam-vents/run-native.sh forge "$run/forge" watery-grave
tools/steam-vents/run-native.sh xmage "$run/xmage" watery-grave
python3 tools/steam-vents/compare.py fixtures/watery-grave/windows.json \
  "$run/rust/projections" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/watery-grave/audit.py \
  "$run/rust/catalogue.json" "$run/identity-a01.json"
```
