# Glistening Deluge C03 and A01 validation

The compiled catalogue gains one definition on base `16c7cb1c`. Glistening
Deluge supplies the last missing definition for two Dimir Tempo variants,
raising the definition-complete roster from **198 to 200 of 1,595**. One
sideboard carries two copies and the other carries one. Across the frozen
roster, 13 variants contain 26 sideboard copies.
[Compiled catalogue audit and exact variant IDs](identity-a01.json) ·
[Dimir Tempo deck gate](../../../../tickets/parallel-implementation/selected/deck-06.md)

The compiled registry covers 136 of 745 frozen identities, up from 135.
The live guards pin 182 compiled definitions and 179 literal names. The
literal scanner reports the same two newly definition-complete variants.
Its selected count is one lower because it misses Veil of Summer.
[Compiled and literal audits](identity-a01.json) ·
[Compiled guard](../../../../crates/mtg-cards/tests/family_registration.rs) ·
[Literal guard](../../../../tools/test_coverage_index.py)

## Frozen rules

The pinned identity `706833f7-af50-45bf-8f1d-d3a5a31cf2c8` is an untargeted
black sorcery costing {1}{B}{B}. It has one printed face, zero keywords,
and zero deck-limit exceptions or semantic object references. The shared
spell form announces its fixed mana cost. The two clauses create
power/toughness effects and supply neither a resolution choice nor a
generated object.
[Card ticket](../../../../tickets/parallel-implementation/selected/card-706833f7-af50-45bf-8f1d-d3a5a31cf2c8.md) ·
[Oracle and rules hashes](identity-a01.json) ·
[Definition](../../../../crates/mtg-cards/src/spells_tokens_family.rs)

The first clause locks the identities of the current battlefield creatures
for −1/−1. The second locks the current creatures whose evaluated colors
include green, white, or both for one extra −2/−2. Both effects expire at
cleanup. Creatures that enter or become creatures later escape both effects.
A color change after resolution leaves the locked membership in place. A
color change in response changes eligibility on resolution. CR 611.2c and
514.2 govern membership and duration.
[Shared continuous effects](../../../../crates/mtg-core/src/game/continuous.rs) ·
[Pinned comprehensive rules](../../../../data/rules/MagicCompRules-20261106.txt) ·
[March of the Machine release notes](https://magic.wizards.com/en/news/feature/march-of-the-machine-release-notes)

The spell moves to the graveyard before the shared state-based action pass.
That pass uses the combined reductions for one batch of deaths. Reducing
an indestructible creature to zero toughness still puts it into its
owner's graveyard. Death triggers see the same pre-departure battlefield.
CR 608.2n, 704.3–4, 704.5f, and 603.10a cover these boundaries.
[Resolution and state-based actions](../../../../crates/mtg-core/src/game/resolution.rs) ·
[Simultaneous zone moves](../../../../crates/mtg-core/src/game/legends.rs)

## Native comparison

Forge and XMage each matched Rust in all 16 seat-specific traces. The
pinned adapters cast the printed card in eight windows in each seat.
The public projection includes the sorcery and mana-value checks, cast
availability, paid mana count, zero targets, current creature stats and
color eligibility, zones, life totals, and stack size. Each adapter checks
the spell's zone transitions with its native identity conventions. The
projection normalizes the Soldier token name across engines. Forge
prepares Painter's named color on the starting battlefield. XMage takes
the normal as-enters choice while preparing that board.
[Shared windows](../../../../fixtures/glistening-deluge/windows.json) ·
[Engine pins](../../../../data/reference-engines.json) ·
[Checkpoint comparisons](comparison.json)

| Window | Result |
| --- | --- |
| Mixed colors | Five-color Fusion Elemental goes from 8/8 to 5/5. White Siege Mastodon becomes 0/2, green Craw Wurm becomes 3/1, colorless Darksteel Gargoyle becomes 2/2, and Grizzly Bears dies. |
| Temporal | Raise the Alarm adds two white Soldiers in response. The Soldiers, Grizzly Bears, and Zulaport Cutthroat die in one batch. The four Cutthroat triggers appear after Deluge moves to the graveyard. A later Ornithopter enters at 0/2, and the Wurm recovers at cleanup. |
| Painted | Unholy Heat marks two damage on Painter's Servant, which is naming green. Painter and the indestructible Gargoyle reach zero toughness together. Myr Enforcer remains 1/1 after Painter leaves and its green color disappears. |
| Unpainted | Disenchant removes Painter before Deluge resolves. Myr Enforcer and Darksteel Gargoyle are colorless at resolution and each gets −1/−1. |
| Countered | Counterspell puts Deluge in the graveyard with no stat changes. |
| Wrong colors and off turn | One black plus two red mana sources cannot fund the spell. The spell also stays in hand when its controller has priority on the opponent's turn. |
| Empty of creatures | The spell resolves on a board with only lands and Mishra's Bauble. |

Painter's two marked damage would be lethal at 0/2 if the engine checked
state-based actions between clauses. The painted trace distinguishes that
ordering by showing the additional reduction on both other creatures.
[Painted checkpoints](comparison.json)

The pinned test-source census found zero direct Glistening Deluge matches
in either engine. XMage's original Infest membership and Painter's Servant
color application and removal tests ran alongside the new adapter. The
archive preserves the searches, original source hashes, adapter inputs,
JUnit output, projections, and draft harness failures.
[Raw evidence](raw.tar.gz)

## Session, replay, and isolation

The paired Session cases use the ordinary cast announcement and staged
mana payment. Stale revisions, wrong actors, illegal timing, fabricated
targets, insufficient allocations, and wrong colors leave the snapshot
and Session revision intact. The ordinary development bot funds and casts
the card in either seat. The paired later-change case adds green to Myr
Enforcer and crews an existing Unlicensed Hearse after resolution. The
Enforcer stays 3/3 and the newly crewed Hearse is 2/2.
[Session tests](../../../../crates/mtg-runner/src/session/glistening_deluge_tests.rs)

Two runs produced **20 byte-identical recordings and 16 byte-identical
projections**. The stock runner verified 12 recordings and 100 checkpoints.
The headless desktop reader matched 200 seat perspectives and 12 inspection
frames. Both readers rejected changed payment and a modified second-seat
observation. Opposing hidden hand identities stayed private in both seats.
The eight companion cases used prepared definitions for out-of-pool cards
and passed the strict in-process verifier across 66 checkpoints.
[Replay receipt](receipt.json) ·
[Recordings and frame checksums](raw.tar.gz)

The desktop form exercised the fixed-cost announcement in memory with
application-local AccessKit events in both seats. The headless readers and
pinned JVMs ran with private runtime paths and no host window or input
connection. The native runners used private source archives, private Maven
caches, and headless JVMs. Builds took the common Git
`magic-ai-serial-build.lock`.
[Form tests](../../../../crates/mtg-desktop/tests/decision_forms.rs) ·
[Test focus policy](../../../TEST_FOCUS_POLICY.md) ·
[Rust runner](../../../../tools/glistening-deluge/run-rust.sh) ·
[Native runner](../../../../tools/glistening-deluge/run-native.sh)

The suite passed 54 form and 11 desktop replay tests, 694 workspace library
tests with eight subprocess-only fixtures ignored, 273 card, policy, and
replay tests, and 27 historical replay tests. Formatting and all-target,
all-feature Clippy passed. The 35 coverage tests and the frozen, generated,
and historical verification completed after the worktree was linked to
the preserved pinned XMage checkout. The first coverage log and the rerun
are both archived.
[Validation counts and commands](receipt.json) · [Raw logs](raw.tar.gz)

## Remaining qualification

Whole-card review, manual live desktop acceptance, and play admission for
the two Dimir Tempo variants remain open. A01 still needs full paired
matches, exact sideboarding, worker-count parity, and resumed-trace
equivalence.
[Card gate](../../../../tickets/parallel-implementation/selected/card-706833f7-af50-45bf-8f1d-d3a5a31cf2c8.md) ·
[Dimir Tempo gate](../../../../tickets/parallel-implementation/selected/deck-06.md) ·
[A01 campaign gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Use the validated source commit `92103547` with access to the preserved
`artifacts/` inputs and the pinned XMage checkout at `.tmp/references/xmage`
for the historical verifier. The native runners use the primary checkout's
pinned dependency cache by default. Set `GLISTENING_REFERENCE_DEPS` to use a different cache.

```bash
run=$(mktemp -d /var/tmp/glistening-validation.XXXXXX)
tools/glistening-deluge/run-rust.sh "$run/rust" target
tools/glistening-deluge/run-native.sh forge "$run/forge"
tools/glistening-deluge/run-native.sh xmage "$run/xmage"
python3 tools/glistening-deluge/audit.py compare \
  "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
