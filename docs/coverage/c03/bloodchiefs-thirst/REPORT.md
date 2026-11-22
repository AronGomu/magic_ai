# Bloodchief's Thirst A01 and C03 validation

Bloodchief's Thirst supplies the final definition for six frozen Dimir Tempo
variants. On base `e99e4668`, the roster rises from 182 to 188 of 1,595
definition-complete variants. The compiled catalogue covers 132 of 745
selected identities, up from 131. All six variants use Thirst in the
sideboard. The full frozen roster contains one main-deck copy and 21 sideboard
copies across 17 variants.
[Frozen identity and exact variant delta](identity-a01.json) ·
[Dimir Tempo deck gate](../../../../tickets/parallel-implementation/selected/deck-06.md)

## Frozen rules

The frozen identity `4236851b-5366-43a1-bde4-f525b4fbcbce` is a single black
sorcery with mana cost {B} and mana value one. The audit binds both printed
clauses to the captured Oracle object and the pinned comprehensive rules,
including the Kicker rules in section 702.33.
[Card ticket](../../../../tickets/parallel-implementation/selected/card-4236851b-5366-43a1-bde4-f525b4fbcbce.md) ·
[Oracle and rules hashes](identity-a01.json) ·
[Definition](../../../../crates/mtg-cards/src/spells_tokens_family.rs)

| Clause | Observed behavior |
| --- | --- |
| Kicker {2}{B} | The caster chooses before targeting. The shared staged transaction locks {B} or {2}{B}{B}, including applicable cost modifiers, before activating mana abilities. The stack retains the kicker choice and mana value one. |
| Destroy target creature or planeswalker with mana value two or less | The target must meet the current battlefield type and mana-value restrictions at announcement and resolution. The tests exercised a mana-value-two creature, a crewed Vehicle, a transformed planeswalker with mana value one, and mana value inherited from a copied creature. |
| If kicked, destroy target creature or planeswalker instead | The caster announces one target of either type at any mana value. The shared destruction and targeting paths handle indestructibility, a graveyard-to-exile replacement, an object leaving in response, and hexproof gained in response. |

Direct spell copies inherit the kicker choice and the corresponding target
restriction. A fresh cast of a card copy using a permission to skip the
printed mana cost still pays {2}{B} if kicked. The shared destruction path can
apply regeneration replacements. Thirst's single target yields at most one
destruction event. Its two clauses concern an optional cost and a targeted
effect, and the frozen semantic reference list is empty.
[Casting and payment](../../../../crates/mtg-core/src/game/casting.rs) ·
[Destruction](../../../../crates/mtg-core/src/game/destruction.rs) ·
[Paired Session tests](../../../../crates/mtg-runner/src/session/bloodchiefs_thirst_tests.rs)

## Pinned native comparisons

All 24 comparisons matched across six windows, both seats, and the pinned
Forge and XMage revisions. The shared projection captures starting public
zones and printed mana value, the selected cost and its candidate targets,
the paid mana and announced target on the stack, the board after a response
where applicable, and the final zones. Each adapter also checks the target
and spell identities across their native zone transitions.
[Windows](../../../../fixtures/bloodchiefs-thirst/windows.json) ·
[Comparison](comparison.json) ·
[Engine pins](../../../../data/reference-engines.json)

| Window | Result |
| --- | --- |
| Unkicked at the boundary | {B} destroys Grizzly Bears at mana value two. The higher-mana-value Kaito and the artifact remain. |
| Kicked at the boundary | {2}{B}{B} can also destroy Grizzly Bears. The additional cost is legal even when the same target is available for {B}. |
| Kicked planeswalker | The kicked cast destroys Kaito with an empty unkicked candidate list. |
| Indestructible | Darksteel Gargoyle stays on the battlefield after the kicked spell resolves. |
| Graveyard replacement | Leyline of the Void sends the destroyed Delver to exile. |
| Target left | Lightning Bolt removes Grizzly Bears before Thirst resolves. The old target identity is invalid and Thirst moves to its owner's graveyard. |

The pinned Forge test-source census found AI report scenario #4443, which
passed with its default profile. That original exercises the AI's decision to
avoid kicking on a two-mana target. Rust exercised the equivalent cost choice
in both seats using Grizzly Bears and Kaito. The Forge original's complete
board includes Smallpox and Giant Ox, which remain outside the Rust comparison.
The XMage census found zero original tests naming Thirst. Two applicable
unchanged XMage originals passed for a copy retaining kicker and a cast using
kicker under a permission to skip the printed mana cost.
[Native originals, source and build hashes, JUnit reports, and draft logs](raw.tar.gz)

## Replay and isolated validation

Two executions produced 36 byte-identical recordings and 12 byte-identical
projections. The stock runner verified 26 recordings and 130 checkpoints.
The remaining ten recordings used test-local definitions and passed the same
strict verifier in process across 96 checkpoints. The headless desktop reader
verified 260 seat perspectives and 26 inspection frames. Both readers
rejected a changed cast announcement, a changed public kicker choice, and a
changed second-seat observation.
[Recordings and reader output](raw.tar.gz)

The paired Session tests checked rejected timing, wrong targets, and a
four-mana allocation with only one black mana. Rejected casts preserved the
snapshot and Session revision. The development bot selects the cheaper
opposing target when available and funds kicker to reach a legal higher-value
target. Application-local AccessKit input in an in-memory egui form exercised
the choice before target selection and the locked mana payment in both seats.
The workspace library suite passed 693 tests with eight child-only fixtures
ignored. The card, policy, and replay suites passed 273 tests after the live
compiled catalogue guard was updated to 178. The shared payment and copy
integration suites passed 21 tests, and the desktop form and replay suites
passed 63. Formatting, all-target all-feature Clippy with warnings denied,
and 52 Python tests passed. The broader full-match Session sweep completed
six additional tests before it was stopped to release the shared build lock
for the clean native runs. The frozen pool, 846 generated C03 files, and 94
archived runtime sources verified against their preserved inputs.
[Validation counts and exact source pins](receipt.json) ·
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

Rust and Java builds used the common Git `magic-ai-serial-build.lock`.
Builds and tests ran with private runtime paths and host display and
compositor connections removed. The archive retains the Forge draft's
TestNG-name validation error, the XMage drafts that needed Java 8 syntax and
native target selection after kicker announcement, and the first Rust
fixture that needed a card exiled by Unlicensed Hearse before crewing it.
[Raw build and test logs](raw.tar.gz)

## Remaining qualification

C03 still requires independent review, manual live desktop acceptance, and
disposition of interactions or original cases that remain outside the
authored comparisons. The six variants still require their frozen
Dimir Tempo deck gate and production admission. A01 requires full paired
matches, exact sideboarding, worker-count parity, and resumed-trace equivalence
against the qualified roster.
[Card gate](../../../../tickets/parallel-implementation/selected/card-4236851b-5366-43a1-bde4-f525b4fbcbce.md) ·
[Deck gate](../../../../tickets/parallel-implementation/selected/deck-06.md) ·
[Campaign acceptance](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

A merge preview against local main `4b24d7e4` found one conflict in the live
coverage guard. The combined catalogue projects 179 compiled definitions,
176 literal names, and 192 definition-complete variants. Both catalogue
guards need their combined counts, and the receipt supplies the projected
literal membership digest. Combined runtime validation remains an
integration check.
[Live coverage guard](../../../../tools/test_coverage_index.py) ·
[Merge preview](receipt.json)
