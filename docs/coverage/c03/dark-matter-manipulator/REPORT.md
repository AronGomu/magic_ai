# Dark Matter Manipulator C03 and A01 validation

Dark Matter Manipulator supplies the last registered definition for one frozen
Dimir Tempo variant with one main-deck and one sideboard copy. From local main
`dcc083ca`, the compiled registry grows from 138 to **139 of 745 selected
identities**, and variants with complete definitions rise from 205 to
**206 of 1,595**. The literal scanner counts 138 selected identities after
registration because it omits the compiled Veil of Summer definition. Both
methods identify the same newly complete variant.
[Compiled roster and variant ID](identity-a01.json) ·
[Dimir Tempo deck gate](../../../../tickets/parallel-implementation/selected/deck-06.md)

The frozen roster uses the card in 141 variants, with 560 main-deck copies and
one sideboard copy. Of the affected Hogaak Tempo variants, 71 now have exactly
two remaining definition gaps, Dryad Arbor and Hogaak, Arisen Necropolis.
[Exact 71 variant IDs](identity-a01.json) ·
[Hogaak Tempo deck gate](../../../../tickets/parallel-implementation/selected/deck-10.md)

## Frozen clauses

The frozen Oracle identity `6a3862f0-8dfc-4ac9-8eb9-faefcad685d4` is a black
1/2 Human Warlock with mana cost {B} and mana value one. It uses the ordinary
untargeted creature cast. Its mandatory entry trigger mills three cards for
the trigger's controller through the shared replacement-aware mill path.
The trigger uses its own stack identity. It survives removal of the source
and mills as many cards as possible in a short library. CR 113.7a, 603.3a,
603.6a, and 701.17a–c govern these cases.
[Frozen face and clauses](identity-a01.json) ·
[Printed definition](../../../../crates/mtg-cards/src/graveyard_lands_family.rs) ·
[Shared mill](../../../../crates/mtg-core/src/game/mills.rs) ·
[Pinned comprehensive rules](../../../../data/rules/MagicCompRules-20261106.txt)

Layer 7c adds +2/+0 per complete group of seven cards in the current
controller's graveyard under CR 109.5, 611.3, and 613.4c. The calculation
counts each card and updates as cards enter or leave the graveyard. A copy
gets the printed trigger and static ability. The bonus follows the copy's
controller. Ability removal in layer 6 suppresses the bonus. The printed
1/2 is visible in the hand, on the stack, and in the graveyard. The frozen
row has a single face, default deck limits, and no generated objects.
[Layer calculation](../../../../crates/mtg-core/src/game/layers.rs) ·
[Current graveyard counts](../../../../crates/mtg-core/src/game/continuous.rs) ·
[Owner ticket](../../../../tickets/parallel-implementation/selected/card-6a3862f0-8dfc-4ac9-8eb9-faefcad685d4.md)

## Paired-seat play

The authored native and Rust windows record the paid spell, the battlefield
with the mill pending, and the mill resolution. The adapters assert the
printed type, color, stats, mana value, black mana payment, stack ownership,
and zone-change identities. The projections compare the live controller,
power and toughness, stack size, library sizes, graveyard cards, and exiled
cards with their void counters.
[Shared windows](../../../../fixtures/dark-matter-manipulator/windows.json) ·
[Native adapters](../../../../tools/dark-matter-manipulator) ·
[Checkpoint comparison](comparison.json)

| Window | Expected checkpoint |
| --- | --- |
| Below seven and below fourteen | At six cards the creature stays 1/2. At thirteen cards it stays 3/2. |
| Seven, then Tormod's Crypt | The mill makes it 3/2. It stays 3/2 while Crypt's ability is pending and returns to 1/2 when that ability exiles the graveyard. |
| Fourteen with a short library | The trigger mills the only remaining card and the creature becomes 5/2. |
| Empty library | The mandatory trigger resolves, leaving both life totals and the 3/2 unchanged. |
| Dauthi Voidwalker | Three cards move to exile with one void counter each. The creature stays 1/2. |
| Invoke the Winds | Control changes on the other player's turn. The same permanent goes from 3/2 to 5/2 using the new controller's graveyard. |

Forge and XMage each match Rust at all 48 checkpoints across the 14
paired-seat windows. Rust and XMage advance through the turn boundary in the
Invoke window. Forge sets the second player to their main phase and draws one
card before casting Invoke. The pinned test-source census found zero direct
card matches in each engine. One related Forge replacement test and three
XMage Dauthi tests passed on their original inputs. The archive includes the
first Forge adapter compile failure and the two first-run XMage Crypt ordering
failures. The final Forge adapter uses the pinned API, and the final XMage
adapter waits for mill resolution before activating Crypt.
[Engine pins](../../../../data/reference-engines.json) ·
[Original inventory and native logs](raw.tar.gz)

The Rust Session also covers Counterspell against the creature spell, Stifle
against the trigger, Lightning Bolt removing the source before the trigger
resolves, and Mockingbird copying the card and milling across fourteen. Unable
to Scream removes the original's bonus and sets it to 0/2. Disenchant restores
the original to 5/2. The copy keeps its live power through both Aura events.
[Paired Session tests](../../../../crates/mtg-runner/src/session/dark_matter_manipulator_tests.rs)

## Replay, isolation, and preservation

The staged-cast tests cover the human choice and ordinary development bot in
both seats. Wrong actors, incorrect revisions, and insufficient or wrong-color
payments are rejected atomically. Both seat perspectives agree on public
state. Each perspective omits the other player's hand identities, private
prompts, and submitted actions. The runner and headless desktop replay
readers reject a changed mana payment and a changed second-seat power value.
Two runs reproduced 24 recordings and 14 projections byte for byte. The
runner verified 228 checkpoints, and the headless desktop reader verified
456 seat perspectives and 24 inspector frames.
[Replay verification](../../../../tools/dark-matter-manipulator/verify-replays.py) ·
[Validation receipt](receipt.json)

The workspace library suites passed 705 tests with eight ignored. The card,
policy, and replay suites passed 273 tests. The historical runner suite
passed 27, and the in-memory desktop suites passed 66. Formatting and strict
all-target, all-feature Clippy passed. The coverage suite passed 35 tests.
The frozen pool, 846 generated C03 files, and 94 archived runtime source
bindings verified against their preserved inputs.
[Exact test commands and counts](receipt.json)

Cargo and Maven used the exclusive Git-common `magic-ai-serial-build.lock`.
The commands cleared host display, compositor, and session bus endpoints and
used private runtime directories. Maven ran offline in headless JVMs, with
disposable pinned sources and dependency caches. The egui form suite used
application-local AccessKit input in memory. Test interaction stayed within
these isolated runtimes.
[Focus policy](../../../TEST_FOCUS_POLICY.md) ·
[Build commands, logs, and replay recordings](raw.tar.gz)

## Remaining qualification

Independent whole-card review and broader upstream case disposition remain
open. The copy, ability-loss, and spell and trigger response cases have Rust
Session evidence. P03 live desktop acceptance and production admission remain
open.
A01 still needs full paired matches, exact sideboarding, worker-count parity,
and resumed trace equivalence. The roster report measures definition coverage.
[Owner gate](../../../../tickets/parallel-implementation/selected/card-6a3862f0-8dfc-4ac9-8eb9-faefcad685d4.md) ·
[A01 campaign gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Use the validated source commit pinned in the receipt and a fresh output
directory. The Rust historical check uses the archived inputs consumed by
the preserved coverage verifier. In a separate worktree, the recorded
staging script copies these inputs from the primary checkout and checks their
hashes. Set `MANIPULATOR_REFERENCE_DEPS` to use a different pinned-reference
and Maven cache directory.

```bash
run=$(mktemp -d /var/tmp/manipulator-validation.XXXXXX)
tar -xOzf docs/coverage/c03/bitter-triumph/raw.tar.gz stage-historical.py | python3 -
tools/dark-matter-manipulator/run-rust.sh "$run/rust" target
tools/dark-matter-manipulator/run-native.sh forge "$run/forge"
tools/dark-matter-manipulator/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/dark-matter-manipulator/windows.json \
  "$run/rust/projections" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
```
