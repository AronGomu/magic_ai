# Dread of Night validation

Dread of Night is a black enchantment with mana cost `{B}`, mana value 1,
and frozen Oracle identity `b431a73b-cf4c-4154-810f-82b7c6099e66`. Its
only clause is “White creatures get -1/-1.” The frozen row has one face,
with no keyword, exceptional cost, or external object binding.
[Frozen owner ticket](../../../../tickets/parallel-implementation/selected/card-b431a73b-cf4c-4154-810f-82b7c6099e66.md) ·
[Oracle and rules audit](identity-a01.json)

The compiled catalogue adds one definition compared with `4add8a76` and
covers 148 of 745 selected identities. Two Hogaak Tempo variants and one
Dimir Tempo variant gain their last missing definition. Complete main-deck
and sideboard definitions rise from 325 to 328 of 1,595 frozen variants.
The development worker loaded the exact main decks and sideboards in both
deck slots, reached a human decision for each variant, and was reaped. A
fourth variant includes Dread of Night and still lacks Dismember.
[Compiled roster audit](identity-a01.json) · [Validation receipt](receipt.json) ·
[Dismember ticket](../../../../tickets/parallel-implementation/selected/card-fd74f8eb-0253-42dd-8277-186d4934da38.md)

## Rules and Session checks

The enchantment uses ordinary untargeted permanent casting and the shared
battlefield selector for current color and creature type. Its static ability
applies a cumulative -1/-1 in layer 7c. Type and color changes take effect
before that layer, and state-based actions use the resulting toughness
before offering priority. The clause has no activated or triggered ability,
targeting, alternate payment, or independent replacement effect.
[Definition](../../../../crates/mtg-cards/src/interaction_family.rs) ·
[Pinned comprehensive rules](../../../../data/rules/MagicCompRules-20261106.txt)

| Window | Observed behavior |
| --- | --- |
| Stacking and restoration | Each copy affects white creatures controlled by either player. The first sends a white 3/1 to the graveyard. The second sends both white 2/2s to the graveyard and reduces the surviving 1/3 to -1/1. Two Disenchants restore that survivor to 0/2 and then 1/3, without returning the dead creatures. Nonwhite and colorless creatures keep their stats. |
| Later entrants and recast | Isamaru is 2/2 on the stack and 1/1 on entry. Two newly made Soldier tokens die at zero toughness and produce two Zulaport Cutthroat triggers before priority. Bouncing Dread restores Isamaru to 2/2. The recast creates a new permanent and resumes the modifier. In Rust the unchanged Isamaru remains 1/1 as the next turn begins. |
| Countered cast and illegal submissions | The stack spell has mana value 1 and no targets. Counterspell stops it from affecting either battlefield. The Session rejects a wrong seat, stale revision, white payment, missing funding, a fabricated target, a nonempty stack, and an off-turn cast atomically. It also rejects invalid token-death trigger order submissions. |
| Current color and type | Painter's Servant makes nonwhite creatures white. A green 1/1 with hexproof and a 0/1 with indestructible both go to the graveyard. A green-white creature gets a single -1/-1. A white Torpor Orb has no creature stats until Ensoul Artifact animates it, when it becomes 4/4. Removing the Aura restores its noncreature state while it is still white. Removing Painter restores the green Bears' stats while the green-white Watchwolf stays reduced. |
| Marked damage and replacement | In the paired Rust scenario, Bowmasters marks one damage on a white 2/2. When Dread resolves, that creature has lethal damage and the opposing white 3/1 has zero toughness. Dauthi Voidwalker diverts both cards to exile with void counters, and the opposing Zulaport Cutthroat receives no dies triggers. |

The stock Session tests use human submissions and the development bot in
both seats, with the staged `{B}` payment path. The color/type window uses
opt-in Rust companion definitions for the prepared choice of white and the
printed Aura and creature characteristics. Forge and XMage make the white
choice through their ordinary as-enters path.
[Session tests](../../../../crates/mtg-runner/src/session/dread_of_night_tests.rs) ·
[Cross-engine windows](../../../../fixtures/dread-of-night/windows.json)

## Reference and replay evidence

Pinned Forge and XMage each matched all eight authored projections, four
windows in each seat. The projections include the cast payment and target
count, stack and battlefield characteristics, the token-death trigger stack,
graveyards, and life totals. The pinned test inventory found no direct
Dread of Night originals. One unchanged Forge test passed with Night of
Souls' Betrayal and death-trigger scheduling. Five unchanged XMage tests
passed for static -1/-1, Painter color application, overwriting and removal,
and type and base-stat layering. The raw archive retains a Rust test that
initially expected the two dies triggers on the stack before their order
was chosen, and a Forge adapter that initially expected a different
hand-to-stack timestamp. The final Forge adapter observes the zone move and
checks the timestamp on resolution.
[Reference pins](../../../../data/reference-engines.json) · [Comparison](comparison.json) ·
[Raw evidence](raw.tar.gz)

Two Rust runs produced byte-identical recordings and projections. The
strict runner verified 10 stock recordings and 136 checkpoints. The
headless desktop reader checked 272 seat perspectives and 10 explicit
inspection frames. The two companion recordings passed strict verification
against their fixture definitions in process. Both stock readers rejected
an altered black payment, a stale Disenchant target, and altered restored
stats in Player Two's recorded view.
[Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

Regression checks passed 748 workspace library tests, 273 card, policy,
and replay tests, 72 headless desktop tests, 27 historical replay tests,
and 35 Python tests.
The library run lists eight worker-only fixtures invoked by the supervisor
tests. Formatting and Clippy with warnings denied passed. The audits
verified the frozen pool, 846 generated C03 files, and 94 sealed historical
source bindings. The coverage audit passed on retry after the linked
worktree gained read access to the pinned XMage originals.
[Validation receipt](receipt.json)

Rust and Maven shared Git's exclusive `magic-ai-serial-build.lock`. Tests
used private runtime directories with host display and session endpoints
cleared. The desktop form regression tests used in-memory egui and
application-local AccessKit events. Forge and XMage ran in headless JVMs
with private copies of pinned sources and Maven dependencies. No host
workspace or focus changes or global input were involved.
[Focus policy](../../../TEST_FOCUS_POLICY.md) · [Validation receipt](receipt.json)

## Qualification still open

- Independent whole-card review and live desktop acceptance remain open.
- The three definition-complete variants still need production play
  admission. A01 requires complete paired matches, sideboarding,
  worker-count parity, and resume equivalence.

## Reproduce

Use the implementation revision in the receipt. For the historical audit,
make the primary checkout's existing archive inputs and pinned XMage
source readable under `artifacts/` and `.tmp/references/xmage` respectively.
The native runner reads the primary checkout's pinned reference clones,
Maven toolchain, and offline dependency cache. Use `DREAD_REFERENCE_DEPS`
for an alternate dependency directory.

```bash
run=$(mktemp -d /var/tmp/dread-validation.XXXXXX)
tools/dread-of-night/run-rust.sh "$run/rust" target
tools/dread-of-night/run-native.sh forge "$run/forge"
tools/dread-of-night/run-native.sh xmage "$run/xmage"
python3 tools/dread-of-night/audit.py compare "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
