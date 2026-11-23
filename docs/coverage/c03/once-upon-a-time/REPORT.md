# Once Upon a Time validation

Once Upon a Time supplies the last missing definition for two frozen Hogaak
Tempo variants on base `631a1715`. One variant runs one main-deck copy and the
other runs two. Three more Hogaak Tempo variants now lack only Plague Engineer.
The compiled registry covers 152 of 745 selected identities, and the number of
variants with complete main-deck and sideboard definitions rises from 334 to 336
of 1,595. Both newly complete 60-card main decks and 15-card sideboards passed
headless development preflight in both slots.
[Roster audit and exact variant IDs](identity-a01.json) · [Validation receipt](receipt.json)

## Frozen definition

The frozen identity `d00ade82-caab-43c6-9756-6e9e6edfc519` is a green instant
with mana cost `{1}{G}` and mana value 2. The audit ties both Oracle paragraphs
to the frozen card object and applicable Comprehensive Rules. The card has no
keyword, target, or generated object.
[Frozen identity audit](identity-a01.json) ·
[C03 card ticket](../../../../tickets/parallel-implementation/selected/card-d00ade82-caab-43c6-9756-6e9e6edfc519.md)

The ordinary untargeted cast prompt offers the printed mana cost and, when
eligible, the alternative. The shared cast hook records the first completed
cast separately for each player across turns, including a cast that is later
countered. The alternative follows ordinary instant timing and cast
permissions, retains mana value 2, and goes through the same staged payment
as the printed cost. The staged tax test used Thalia, Guardian of Thraben from
the opt-in companion registry.
[Casting rules](../../../../crates/mtg-core/src/game/casting.rs) ·
[Cast bookkeeping](../../../../crates/mtg-core/src/game/triggers.rs)

The controller privately sees up to five cards and can select one creature or
land or decline. Only a chosen card is publicly revealed, and its move to hand
uses a new zone identity without a draw. Cards below the inspected group retain
their order. The shared shuffle consumes one bounded random outcome per swap
to order the unchosen cards at the bottom. Zero- and one-card bottom groups
consume no randomness. Both malformed selections and invalid or exhausted
random tapes leave the resolution unchanged.
[Resolution](../../../../crates/mtg-core/src/game/resolution.rs) ·
[Rust cases](../../../../crates/mtg-runner/src/session/once_upon_a_time_tests.rs)

## Pinned comparisons

| Window | Comparison |
| --- | --- |
| First spell, free | The free option costs zero, and the player may reveal the creature. A creature land also qualifies. |
| First spell, printed mana | Both options are available. The player spends two mana and takes a land. The creature face of an Adventure card qualifies. |
| Decline | The player privately looks at five and reveals zero. All five go to the bottom. |
| Short library with no match | Both cards go to the bottom and the hand stays empty. |
| Empty library | The spell resolves without a draw or a selection. |
| Singleton library | The player reveals the only card and puts it in hand. |
| Prior spell | The caster resolves Tormod's Crypt first, then pays the printed cost for Once Upon a Time. |

All 14 windows matched on each pinned engine. The shared projection compares
the announced cost, mana value, targets, private look, candidates, public
reveal, hand, graveyard, untouched library prefix, and remaining bottom
membership. Each engine's exact bottom permutations are retained. Native RNGs
run independently. The Rust tape asserts exact order and consumption.
[Shared comparison](comparison.json) · [Window inputs](../../../../fixtures/once-upon-a-time/windows.json)

XMage's unchanged `OnceUponATimeTest#test_castRegularly` and
`#test_castForFree` both passed. The first plays a land and pays the printed
cost. The second has each player cast it for free on a different turn. Forge's
pinned search found deck fixtures, simulation rosters, and a banned-list
fixture naming the card. Those entries supply no direct expected outcome for
these two Oracle paragraphs. Forge's authored cases use the unchanged card
script, cost engine, and Dig effect.
[Originals and build pins](receipt.json) · [Raw evidence](raw.tar.gz)

## Replay and focus isolation

Both seats passed the ordinary Session scenarios, including bot casting and
selection, the off-turn first spell, a copied spell that was placed on the
stack without casting, and a countered spell followed by a turn reset.
The seeded opening scenarios exported the two opening shuffles and appended
three bounded outcomes for the bottom. Repeating the Rust suite generated
byte-identical recordings and projections. Both stock readers verified
24 recordings and rejected a different in-range permutation, an out-of-range
index, a missing index, an ineligible choice, and an altered opponent reveal.
The desktop reader compared both seat perspectives at all 184 checkpoints.
[Strict replay results](replays.json) · [Raw evidence](raw.tar.gz)

The Rust and JVM builds used the Git-common `magic-ai-serial-build.lock`.
Each run cleared host display and session variables and used a private
temporary runtime directory. Desktop form tests used an in-memory egui context
with application-local AccessKit events. The deck preflight used a private
worker socket. No host display, workspace switch, or global input was used.
[Validation receipt](receipt.json) ·
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

All 846 generated C03 files verified against the generator. Historical
coverage verified 94 archived source bindings. The frozen pool and the
previously committed coverage evidence remain byte-identical to `631a1715`.
[Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

## Remaining qualification

Whole-card review, live desktop acceptance, and production admission remain
open. The native comparison covers the table's windows. The casting-tax,
off-turn response, countered-first-spell, and copy boundaries have Rust
coverage. A01 still needs paired complete matches, exact sideboarding,
worker-count parity, and resumed-trace equivalence.
[C03 card ticket](../../../../tickets/parallel-implementation/selected/card-d00ade82-caab-43c6-9756-6e9e6edfc519.md) ·
[A01 campaign gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Use the tested commit pinned in the receipt. The Forge run predates
harness-only fixes. The comparator verifies that its engine inputs, adapter,
and runner script match the tested commit. The native runner
defaults to the primary checkout's pinned clones, Maven toolchain, and
dependency cache under `.tmp`. Set `ONCE_REFERENCE_DEPS` to override that
path. In a linked worktree, make the historical read-only inputs under
`artifacts/` and `.tmp/references/xmage` available for the archive checks.

```bash
run=$(mktemp -d /var/tmp/once-validation.XXXXXX)
tools/once-upon-a-time/run-rust.sh "$run/rust"
tools/once-upon-a-time/run-native.sh forge "$run/forge"
tools/once-upon-a-time/run-native.sh xmage "$run/xmage"
python3 tools/once-upon-a-time/validate.py compare "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
