# Drown in the Loch validation

Drown in the Loch is a blue-black instant with mana cost `{U}{B}`, mana
value 2, and frozen Oracle identity `0f264e5b-264e-4e97-9a8d-8ae1d6a286ce`.
It supplies the last missing definition for two frozen Hogaak Tempo
variants, each with one main-deck copy. Compared with `4add8a76`, the
compiled catalogue covers 148 of 745 selected identities, up from 147.
Complete main-deck and sideboard definitions are present for 327 of 1,595
variants, up from 325. Both exact frozen variants reached a human
decision with the same list in both development deck slots. The headless
worker was reaped in both cases.
[Frozen owner ticket](../../../../tickets/parallel-implementation/selected/card-0f264e5b-264e-4e97-9a8d-8ae1d6a286ce.md) · [Compiled roster audit](identity-a01.json)

| Frozen clause | Behavior and evidence |
| --- | --- |
| Choose one | The ordinary modal prompt offers modes with a legal target. A cast locks one mode and one target before staged payment and pays one blue and one black mana. Wrong-seat, stale, underfunded, ineligible-target, and multiple-mode submissions fail atomically. Both seats exercised the human prompts and the development bot. |
| Counter target spell within its controller's graveyard count | The predicate excludes abilities and uses the current stack controller and mana value, including announced X. A spell copy has its own stack identity and controller. An uncounterable spell remains an eligible target and survives the counter effect. |
| Destroy target creature within its controller's graveyard count | The predicate uses the creature's live battlefield type, mana value, and controller. Cases cover mana value zero with an empty graveyard, targeting one's own creature, control changes, and a permanent copying higher-mana-value characteristics in place. An indestructible creature remains an eligible target and survives destruction. |

Both predicates are checked at target announcement and again at
resolution. If Tormod's Crypt reduces the relevant graveyard below the
threshold in response, the selected mode has an illegal target and the
spell does not resolve. Casting Drown from a graveyard excludes the
announcing card from the count. A card put into a graveyard by a staged
mana ability cannot become part of the earlier target decision.
Countering and destruction use the ordinary shared protection,
regeneration, and zone replacement paths.
[Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt) · [Rules engine](../../../../crates/mtg-core/src/game.rs) · [Paired Session tests](../../../../crates/mtg-runner/src/session/drown_in_the_loch_tests.rs)

## Pinned comparisons and replay

Forge and XMage each matched all 20 Rust projections across ten authored
windows in both seat orders. The projections cover legal modes and
targets, stack mana value, the chosen mode and its paid cost, graveyard
sizes before resolution, and final public zones and life totals. The
unchanged Forge original exercises a modal spell with no legal targets.
Two other Forge inventory hits use Drown as an AI deck-list input, with
no individual Drown window established. The XMage inventory has no
direct original for Drown. Its unchanged related original exercises
permanent mana value and Engineered Explosives. The archive includes
adapter setup failures and the successful runs.
[Authored windows](../../../../fixtures/drown-in-the-loch/windows.json) · [Pinned engine revisions](../../../../data/reference-engines.json) · [Comparison](comparison.json) · [Raw evidence](raw.tar.gz)

Two Rust runs produced 26 byte-identical stock recordings and 20
byte-identical projections. The runner verified 160 replay checkpoints.
The headless desktop reader verified 320 seat perspectives and 26
inspection frames. Both readers rejected changed mode, payment, and
graveyard-target payloads. The Session tests also round-trip the
custom-definition control, copy, and graveyard-cast cases.
[Validation receipt](receipt.json)

The regression run passed 753 workspace library tests with eight existing
ignores, 273 card, policy, and replay tests, 73 offscreen desktop tests,
and 27 historical replay tests. The coverage checks passed 35 tests and
verified 846 generated files and 94 historical source bindings. Formatting
passed, and Clippy passed across all targets and features with warnings
denied.
[Validation receipt](receipt.json)

## Qualification still open

- Independent whole-card review and live desktop acceptance remain open.
  The desktop form tests exercised the mode and target controls through
  application-local AccessKit input in an in-memory egui context.
- The two frozen variants still require production admission. A01 still
  requires paired full matches, sideboarding, worker-count parity, and
  resume equivalence.

## Reproduce

Use the implementation revision pinned in the receipt. The native
runners archive the reference revisions and copy their offline Maven
dependencies. From a linked worktree, make the primary checkout's
historical archive inputs available at `artifacts/` and the pinned
XMage source at `.tmp/references/xmage` for the historical audit. Set
`DROWN_REFERENCE_DEPS` if the pinned clones and toolchain are stored
outside the primary checkout's `.tmp`. Cargo and Maven share Git's
`magic-ai-serial-build.lock`. The tests clear host display and session
endpoints, use private runtime directories, and send no desktop-global
input.
[Focus policy](../../../TEST_FOCUS_POLICY.md)

```bash
run=$(mktemp -d /var/tmp/drown-validation.XXXXXX)
tools/drown-in-the-loch/run-rust.sh "$run/rust" target
tools/drown-in-the-loch/run-native.sh forge "$run/forge"
tools/drown-in-the-loch/run-native.sh xmage "$run/xmage"
python3 tools/drown-in-the-loch/validate.py compare "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
