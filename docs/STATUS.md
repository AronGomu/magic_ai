# Implementation status

The full M1–M7 plan remains the acceptance contract. None of its completion gates
has passed. No complete deck is certified playable.

## Paused handoff - November 16, 2026

Stopped at the user's request before further engine changes. Continue through
[the ticket resume checkpoint](../tickets/parallel-implementation/RESUME_2026_11_16.md)
and P00/P01, M01/M02 and VEIL in the new plan.

The latest **sealed** baseline remains the native devour checkpoint below.
Subsequent coverage reconciliation is locally verified but not fully sealed:
seven completed original translations and Supplier's bounded review are updated;
other matrix rows and runtime sources are preserved. Fifteen original XMage
hexproof/counter tests passed; Rust translations remain pending. Six new focused
Python tests pass. The full Python suite has not been rerun after these additions.
No native build or verification command remains running. All M1-M7 gates remain open.

## Latest sealed checkpoint — native Zulaport/devour comparisons (schema 41)

All eight Zulaport/devour scenarios match both pinned native engines on their
first attempts. The comparison includes initial states, casts, completed
resolutions and final life, zones, library sizes, mana, ownership/control,
stack order, turn/phase and +1/+1 counters. Devour candidate sets and selected
creatures agree, including empty and partial selections; Bolt target candidates
and selection agree. Native entry and graveyard replacement callbacks are checked
separately, including the affected player and overlapping replacement choices.

Both engines confirm that counters exist before queued death abilities resolve,
Zulaport sees its own death and the other sacrificed creature, exiled sacrifices
add counters without causing deaths, Witch Hunt prevents the gain but not life
loss, and Slime can be cast by the nonactive player using flash. The two original
Zulaport tests now have verified shared comparisons. Native effects and engine
sources were not modified. These native cases use one entering Slime;
simultaneous multi-entrant devour remains local test evidence. Physical identities,
every priority boundary, general devour variants and whole-card/deck qualification
remain outside this comparison.

Seven new Python tests bind choices, counters, trigger timing and source
controllers, both public perspectives, replacement actors, inputs and executed
case identities. They reject altered results, forged receipts, duplicate or
skipped test cases and incorrect counts. All 309 Python tests pass. Runtime
sources, catalogue and frozen binaries are unchanged, retaining 620 Rust tests,
the full previous preservation audit and all 200 ordinary replay perspectives.

The combined native inventory is 329 scenarios: 314 exact and the same 15
retained discrepancy scenarios, plus the separate XMage Dauthi chooser finding.
All 9,189 prior sealed evidence files are preserved, with exact archived originals
for modified metadata. Both native source trees remain clean at their pinned
revisions. All M1–M7 completion gates remain open.

Evidence: `artifacts/devour-native-evidence.json`,
`artifacts/devour-native-combined.json`,
`artifacts/devour-comparison/first/comparison.json` and
`data/references/devour-fixtures.json`.

Next: reconcile completed original-reference dispositions and stale card-matrix
entries, then select the next reusable mechanic from the release-card pool.

## Previous checkpoint — Zulaport and devour (schema 41)

Zulaport Cutthroat now drains each opponent and gains life from its own death
and other controlled creature deaths, using the controller before the event.
Gluttonous Slime has flash and devour 1. Both already-verified upstream Zulaport
tests are translated into ordinary-action Rust fixtures with preserved source
attribution. Six additional cases cover declining or partially devouring,
Leyline exile, overlapping graveyard replacements, Witch Hunt preventing life
gain and casting Slime on the opponent's turn.

Devour is an entry replacement. Choices reserve existing controlled creatures
across incoming permanents and abilities, then commit all sacrifices as one
simultaneous event before entry. No creature can pay twice or devour another
newcomer. Counters exist before entry triggers and state-based actions. The
shared replacement journal resumes devour and graveyard choices without
repeating sacrifices, counters or triggers. Invalid choices leave the state
unchanged. Exiled sacrifices still add counters but do not trigger deaths.

Reference inspection exposed a simultaneous-entry defect in the first local
implementation: separate devour sacrifices could lose a dying watcher's later
trigger. A failing token-batch regression reproduced this and now verifies both
death triggers and the resulting life totals. Ten focused core tests also cover
self-death, zero toughness, indestructible sacrifices, entry-trigger suppression,
fresh identities on recasting, overflow, serialization and life-gain prevention.
The policy legally declines devour using the public prompt and bounded work;
the GUI accepts empty, partial and multiple selections. Quality-restricted
devour, duplicate identical static abilities and remembered devoured counts
remain outside this implementation.

All 620 Rust tests and 302 Python tests pass. Formatting, strict all-target,
all-feature Clippy and the complete build pass. Six binaries are frozen in a
new directory. All eight fixtures repeat byte-for-byte, reject tampering and
verify 200 ordinary replay perspectives without inspector access. Failed initial
compilation and the intentional regression failure remain alongside successful
validation logs.

The preservation audit reexecuted all 321 prior scenarios and three autonomous
games (1,819 game checkpoints), with 644 successful commands. Complete states,
state hashes, observations, prompts, decisions and outcomes are unchanged;
only validated schema/source/catalogue headers differ. Exactly two card
definitions were added. All 7,162 prior evidence files are preserved, including
exact archived originals for modified paths. No competing Magic_AI worker or
unfinished build was found on resumption. Both native source trees remain clean
at their pinned revisions.

The native inventory remains 306 exact scenarios and 15 retained discrepancy
scenarios, plus the separate XMage Dauthi chooser finding. New shared native
comparisons for these eight devour cases are pending. No whole card or deck is
certified, and all M1–M7 completion gates remain open.

Evidence: `artifacts/devour-local-evidence.json`,
`artifacts/devour-upgrade-regression/first/verification.json`,
`artifacts/devour-views/verification.json`,
`artifacts/devour-combined-native.json` and
`data/references/devour-fixtures.json`.

Next: compare the eight Zulaport/devour fixtures against both pinned native
engines, then continue the remaining reference translations and M1–M7 contract.

## Previous checkpoint — native radiation comparisons (schema 40)

All eight radiation scenarios match both pinned native engines on their first
attempts. The comparison covers initial and final states, combat/phase trigger
stacks, completed resolutions, phase-entry checkpoints and Stifle's actual target
candidates/selection. Life, rad counters, zones, library sizes, mana, stack order
and controller, permanent ownership/control and turn/phase agree. Native initial
library order and replacement callbacks are checked separately. Physical object
identities and every priority boundary remain outside the shared projection.

The cases cover Infesting Radroach's original upstream damage test, its inherent
radiation follow-up, Glowing One, short and empty libraries, Leyline exile, Witch
Hunt preventing life gain, and Stifle countering radiation. Both native engines
confirm that the combat trigger adds counters before the later precombat-main
ability, nonland mills determine life loss/counter removal, and exile replacements
retain mill events. Witch Hunt's ordinary control change and upkeep damage are
preserved. Native command-zone helper objects represent radiation; Rust retains
the rules-defined source-less ability. No fake effect, life adjustment or native
engine source change was needed.

Seven new Python tests protect these comparisons and reject changed counters,
trigger timing/controller, targets, replacement actors/counts, library order and
forged receipts or executed-case reports. All 296 Python tests pass. Runtime
sources, catalogue and frozen binaries are unchanged, retaining the 606 Rust
tests, complete prior preservation audit and all 516 verified ordinary replay
perspectives. Both native source trees remain at their pinned revisions without
tracked edits.

The combined native inventory is now 321 scenarios: 306 exact and the same 15
retained discrepancy scenarios, plus the separate XMage Dauthi chooser finding.
The original Radroach damage translation now has a verified shared comparison.
All prior local and native work is preserved. Radiation-specific life-gain
replacement cards, the remaining Zulaport/devour translations, the full M1–M7
contract and whole-card/deck qualification remain open.

Evidence: `artifacts/radiation-native-evidence.json`,
`artifacts/radiation-native-combined.json`,
`artifacts/radiation-comparison/first/comparison.json` and
`data/references/radiation-fixtures.json`.

Next: implement the already-verified Zulaport/devour reference tests, then
continue the M1–M7 contract.

## Previous checkpoint — player radiation and combat triggers (schema 40)

Player rad counters are public in both observations and persist across turns.
Glowing One queues four counters after combat damage to a player; Infesting
Radroach queues the amount dealt. These triggers retain the damaged player,
amount and controller independently of their source. Positive combat damage,
first/double strike, trample and sources dying in the damage event are covered.
Noncombat and creature-only damage do not produce these triggers.

The inherent precombat-main radiation ability has no source and is controlled
by the active player. It rechecks the current counter count on resolution,
mills that many cards and loses one life/removes one counter per nonland milled.
Short or empty libraries do not create failed draws. Exile replacements retain
mill events; competing replacement decisions do not duplicate life loss,
counter removal or watchers. State-based actions run before queued mill life-gain
triggers can resolve. Stifle can counter the inherent ability. Radiation-specific
life-gain replacements and life-loss watcher cards remain unsupported.

Eight ordinary-action fixtures cover the already-verified original XMage
Radroach damage case, both radiation creatures, short/empty libraries, Leyline,
Witch Hunt and Stifle. Witch Hunt's ordinary end-step control change and upkeep
damage remain in its fixture. Both perspectives show counters and a named
source-less stack ability. Policy targeting, replay counter/controller tampering,
metadata cleanup and the exact two-card catalogue delta are tested. All 516
ordinary replay frames verify, and repeated recordings are byte-identical.

All 606 Rust tests and 289 Python tests pass. Formatting, strict all-target,
all-feature Clippy and the full build pass. Six binaries are frozen separately.
The first fixture compile attempt used an incorrect prompt variant and a private
helper; its log is retained alongside the successful corrected validation.

The preservation audit reexecuted all 313 prior scenarios and three autonomous
games (1,819 game checkpoints), using 628 successful commands. Complete states,
observations, prompts, decisions and outcomes are unchanged; only validated
schema/source/catalogue headers changed. Empty player-counter maps are omitted
from serialization to retain the prior state hashes. The native inventory remains
298 exact scenarios and the same 15 discrepancies, plus the separate XMage Dauthi
chooser finding. No new radiation native comparison is claimed.

All 4,788 prior evidence files are preserved, with exact archived originals for
modified files. Both native source trees remain at their pinned revisions without
tracked edits. No competing Magic_AI thread or unfinished build was found when
resuming. The full M1–M7 contract and all whole-card/deck certification gates remain
open.

Evidence: `artifacts/radiation-local-evidence.json`,
`artifacts/radiation-upgrade-regression/first/verification.json`,
`artifacts/radiation-views/verification.json`,
`artifacts/radiation-combined-native.json` and
`data/references/radiation-fixtures.json`.

Next: compare the eight radiation fixtures with both pinned native engines,
then continue the remaining Zulaport/devour translations and M1–M7 work.

## Previous checkpoint — native mill watchers and optional returns (schema 39)

All eight local mill scenarios now match both pinned native engines. Four
translate the original Glowing One and Infesting Radroach self/opponent mill
tests. Four cover declining both return choices, Leyline exile, Dauthi void
counters and Witch Hunt preventing life gain. Initial, cast, completed-resolution
and final states agree: life, zones, mana, library sizes, stack order/controller,
permanent ownership/control, void counters and turn/phase. Initial library order,
optional-return decisions and native replacement callbacks are also verified.
Physical object IDs and every priority boundary are outside this projection.

Both engines confirm one life trigger per nonland card, opponent filtering for
the graveyard ability, and triggers even when the mill destination becomes exile.
Accepting the first Radroach return invalidates the second trigger's intervening
condition; declining the first leaves the second choice available. The Forge
single-option replacement callbacks are retained and checked explicitly.

Forge passed and matched on its first attempt. XMage's first attempt passed its
native tests but exposed two adapter mismatches: its stack lookup also accepted
source IDs, mislabelling the graveyard card as a trigger; and native test startup
ran Witch Hunt's upkeep before the fixture's main-phase initial state. The second
adapter uses exact stack IDs and defers that initial Witch Hunt placement until
the main-phase setup boundary, with explicit diagnostics. No life adjustment,
effect suppression or native-engine change was used. The first results, differing
comparison, source archive and diagnosis remain preserved.

Seven new Python tests protect the shared comparisons, optional choices,
intervening conditions, replacement actor/count, initial library order, setup
boundary and receipt integrity. All 283 Python tests pass. Runtime sources,
catalogue and frozen binaries are unchanged, retaining 592 Rust tests, the prior
full preservation audit and all 380 verified ordinary replay perspectives.
Both native source trees remain at their pinned revisions with no tracked edits.

The combined native inventory is now 313 scenarios: 298 exact and the same 15
retained discrepancy scenarios, plus the separate XMage Dauthi chooser finding.
Four original mill-test dispositions now record verified shared comparisons.
Radroach's original combat/radiation case and the two Zulaport cases remain
pending implementation/translation. Neither radiation card nor any full deck is
certified; their combat-damage radiation abilities remain unimplemented.

Evidence: `artifacts/mill-watchers-native-evidence.json`,
`artifacts/mill-watchers-native-combined.json`,
`artifacts/mill-watchers-comparison/second/comparison.json` and
`data/references/mill-watchers-fixtures.json`.

Next: implement player rad counters, combat-damage radiation triggers and the
inherent precombat-main radiation ability, using the already-verified upstream
Radroach damage test. Zulaport/devour and the full M1–M7 contract remain open.

## Previous checkpoint — committed mill events and optional source return (schema 39)

Milling now emits per-card events after the replacement-aware batch move commits.
The shared watcher interface filters the milling player, nonland status and the
source's active zone. Battlefield abilities capture their controller; graveyard
abilities belong to their owner. Draws and other library moves do not emit mill
events. Replacement retries preserve the batch and do not duplicate triggers.
Ordinary APNAP ordering and post-resolution state-based actions still apply.

An explicit optional graveyard-source return choice is supported by the engine,
recording, observation-only policy and human UI. The source's exact graveyard
identity is checked again on resolution. Accepting the first of two triggers
returns a fresh hand object; the second cannot return it again. Declining leaves
the card available for a later trigger. Moving the source away and back does not
revive a trigger associated with its old identity. Wrong actors and invalid
choices remain transactional.

Four verified upstream mill tests are translated into ordinary Rust decisions:
Glowing One mills by self/opponent, and Infesting Radroach mills by self/opponent.
Four additional local cases cover declining both returns, milling into Leyline
exile, Dauthi void-counter exile and Witch Hunt preventing life gain. The three
new controlled definitions preserve every previous definition exactly. Goblin
Piker supplies the original nonland dependency; Radroach's printed inability to
block is enforced alongside flying. Both radiation cards still lack their
combat-damage radiation abilities. No whole card or deck is certified, and no
new shared native comparison is claimed.

All 592 Rust tests and 276 Python tests pass. Strict all-target/all-feature Clippy,
format checks and the full build pass. The human UI test submits both accept and
decline; all 380 ordinary replay perspectives across eight new cases verify,
including hidden opponent choices. Failed initial compilation attempts are
retained alongside the corrected successful runs.

The schema upgrade reexecutes all 305 previous native trajectories and the three
autonomous games (1,819 checkpoints). Full state hashes, views, prompts, decisions,
policy budgets and outcomes remain exact; only validated binding headers change.
The native inventory remains 290 exact and 15 discrepancy scenarios, with the
separate XMage chooser finding retained. Both pinned native source trees remain
unchanged. Previous indexed files and binaries are preserved, with changed files
retained in the before-mill-watchers archive.

Evidence: `artifacts/mill-watchers-local-evidence.json`,
`artifacts/mill-watchers-upgrade-regression/first/verification.json`,
`artifacts/mill-watchers-views/verification.json` and
`data/references/mill-watchers-fixtures.json`.

Next: compare the four mill translations and local boundaries against both pinned
native engines. Then implement radiation/combat triggers and the remaining
Zulaport/devour translations. The full M1–M7 acceptance contract remains open.

## Previous checkpoint — Dauthi matrix review and pending upstream inspection

Dauthi's stale unsupported/unverified matrix entry now records a controlled
implementation slice. The review binds its pinned Oracle evidence, 16 ordinary
scenarios matching both native engines and all 424 verified player replay views.
It retains explicit gaps for native haste/control changes, general continuous
layers, unsupported casting shapes, the XMage skip-choice discrepancy and full
deck/card qualification. The generated matrix now has 68 reviewed cards among
1,309 candidate identities and 119 metadata-only references. All 1,308 other
candidate rows, corpus membership, legality fields and prior reviews are unchanged.
The matrix regenerates exactly from its recorded inputs.

Seven original tests are verified and inventoried for the next implementation:
two Glowing One mill tests, two Infesting Radroach mill tests plus its combat/rad
counter test, and two Zulaport Cutthroat death/devour tests. The six existing
original executions were verified from archived source/log/JUnit receipts. Only
the previously unarchived Radroach combat test was newly executed; it passes on
the pinned XMage revision. All @Test methods in those three tracked classes are
accounted for, with their Rust translations/shared comparisons explicitly pending.

Inspection identifies the next shared interfaces: committed mill events after
replacement handling; nonland mill watchers; optional graveyard-source return
with intervening-if and zone-identity checks; player rad counters and their
precombat-main trigger; and relative life loss plus devour entry handling for
Zulaport. Pinned implementation/rules sources and the ordered work are archived
in `artifacts/mill-watchers-inspection/inspection.json`. No pending translation
is counted as implemented or differentially matched.

All 270 Python tests pass after the matrix change. Runtime sources, catalogue
and frozen binaries are unchanged, retaining the previous 577 Rust tests and
native evidence. The native inventory remains 305 scenarios: 290 exact and 15
retained discrepancy scenarios, plus the separately tracked XMage chooser finding.
No whole card or deck is certified. Evidence: `artifacts/dauthi-review-evidence.json`,
`artifacts/dauthi-review-local/verification-first.json` and
`artifacts/mill-watchers-inspection/original-tests.json`.

Next: implement committed mill events and reusable mill watchers with explicit
optional graveyard return, translate the four verified original mill tests and
add replacement/identity interactions. Radiation and Zulaport/devour follow;
the full M1–M7 contract remains open.

## Previous checkpoint — Dauthi tap-readiness across turns (schema 38)

Three new ordinary scenarios match both pinned native engines, including nine
activation-availability observations. An established Dauthi activates on the
opponent's turn. A newly cast Dauthi cannot activate on its entry turn or after
the opponent's untap; it becomes available at its controller's next upkeep and
then activates normally. An established Dauthi that attacks for three remains
tapped and cannot pay its tap cost in postcombat main.

Availability is compared when the controller actually has priority with an empty
stack. Rust uses the ordinary activation prompts; XMage queries the native
ability on a game copy, and Forge queries a copied native spell ability. Both
engines run normal turn and untap processing. Initial, cast, activation,
completed-resolution, final and relevant phase-entry states also match. The
attacking scenario compares initial/postcombat state and availability, not every
combat priority boundary. Haste grants and control changes remain locally tested
only; these fixtures do not provide native qualification for those interactions.

All 122 new ordinary replay perspectives verify. Both native adapters passed
on their first attempts. Six new Python tests guard timing, tapped status,
off-turn activation, callbacks and receipt integrity; all 270 Python tests pass.
The fixture builder compiles and exports/re-verifies all three cases. Strict
Clippy and workspace formatting pass. Runtime sources, catalogue and existing
frozen binaries are unchanged, retaining the previous 577 Rust tests and
preservation audits. Native tracked sources remain unchanged.

The inventory now has 305 scenarios: 290 exact within their recorded bounds and
15 retained discrepancy scenarios. The separate XMage skip-choice finding stays
outside those counts. No whole card or deck is certified. Evidence:
`artifacts/dauthi-readiness-evidence.json`,
`artifacts/dauthi-readiness-combined-native.json`,
`artifacts/dauthi-readiness-comparison/first/comparison.json` and
`data/references/dauthi-readiness-fixtures.json`.

Next: reconcile Dauthi's stale unsupported/unverified card-matrix entry into a
bounded mechanic review, retaining the explicit native haste/control gaps and
other unqualified card/deck interactions. Then continue remaining upstream
mill-watcher/Zulaport translations and the full M1–M7 acceptance contract.

## Previous checkpoint — Dauthi competing replacements and departed sources (schema 38)

Six new ordinary scenarios match both pinned native engines. Four compare
choosing Dauthi or Rest in Peace/Leyline for an opponent's creature: every choice
exiles it, but only selecting Dauthi adds a void counter. A fifth shows that
exiling the sacrificed Dauthi through an opponent's replacement does not stop
its ability from granting permission to cast the chosen opponent-owned card.
The chooser excludes the player's own void-counter cards.

The sixth scenario uses ordinary Shadow combat between opposing Dauthis. Both
deal damage and leave together; each departing source still exiles the other
with a void counter. The combat comparison covers initial and postcombat states,
with native attack/block legality and phase processing, rather than all combat
priority boundaries. Other scenarios compare initial, cast, activation,
completed-resolution and final states. Native replacement callbacks additionally
bind the affected player, candidate set and selected source, retaining Forge's
single-option callbacks explicitly.

All 106 new ordinary replay perspectives verify, including eight views around
replacement choices. Both native adapters passed on their first attempts. Six
additional Python tests guard choice-dependent counters, source lifetime, combat
results and receipts; all 264 Python tests pass. The initial focused run had a
test-only optional-field lookup error; its failed log and the corrected run are
preserved. The fixture builder compiles and exports/re-verifies all six cases;
strict Clippy and workspace formatting pass. Runtime sources, catalogue and
existing frozen binaries remain unchanged, retaining the 577 Rust tests and
prior preservation audits. Native tracked sources are unchanged.

The inventory now contains 302 scenarios: 287 exact within their recorded bounds
and 15 retained discrepancy scenarios. The separate XMage skip-choice finding
remains outside the counts. No whole card or deck is certified, and the card
matrix remains unchanged. Evidence: `artifacts/dauthi-replacement-evidence.json`,
`artifacts/dauthi-replacement-combined-native.json`,
`artifacts/dauthi-replacement-comparison/first/comparison.json` and
`data/references/dauthi-replacement-fixtures.json`.

Next: native Dauthi tap-readiness, haste, control-change and off-turn activation
boundaries; then remaining upstream mill-watcher/Zulaport translations and the
full M1–M7 acceptance contract.

## Previous checkpoint — Dauthi permission and resolution boundaries (schema 38)

Four new ordinary scenarios match both pinned native engines. They show that
Dauthi's permission lasts through the end step and expires by the next upkeep;
a borrowed creature reexiled by Swords loses its old counter and permission;
Stifle counters the ability without refunding its sacrifice; and activation
with no eligible card still pays costs and resolves without a selection. Swords
gives life to the borrowed creature's controller, while the card remains owned
by the opponent. The Rust fixture also checks its fresh zone identity.

The comparisons include initial, cast, activation, completed-resolution, final
and relevant phase-entry states: life, mana, zones, library sizes, ownership and
control, void counters, permissions and target/choice candidate sets. Both native
engines use their actual chooser when no card is eligible. The native range
difference and the previously confirmed XMage skip finding remain explicit.

All 108 new ordinary replay perspectives verify. Six additional Python tests
guard these boundaries and reject altered native receipts and duplicate executed
cases; the full suite passes 258 tests. The fixture builder compiles, its export
executes and re-verifies all four cases, strict Clippy passes, and workspace
formatting passes. Runtime sources, catalogue and existing frozen binaries are
unchanged, retaining the previous 577 Rust tests and preservation audits. No
native tracked source was edited. Failed adapter attempts remain preserved:
XMage's original wait prevented Stifle from responding, and Forge's first
assertion incorrectly demanded a selection from an empty candidate set.

The inventory now contains 296 scenarios: 281 exact within their recorded bounds
and 15 retained discrepancy scenarios. The separate XMage chooser finding is
outside these counts. No whole card or deck is certified, and the card matrix
remains unchanged. Evidence: `artifacts/dauthi-boundary-evidence.json`,
`artifacts/dauthi-boundary-combined-native.json`,
`artifacts/dauthi-boundary-comparison/first/comparison.json` and
`data/references/dauthi-boundary-fixtures.json`.

Next: native Dauthi tests for competing replacements, simultaneous source
departure and tap-readiness across turns/control changes; then remaining upstream
mill-watcher/Zulaport translations and the full M1–M7 acceptance contract.

## Previous checkpoint — Dauthi native comparisons (schema 38)

All three existing Dauthi translations now match both pinned native engines at
initial, cast, activation, completed-resolution and final checkpoints. The
comparisons include life, mana, zones, library sizes, owners/controllers, void
counters, temporary play permissions, and target/choice candidate sets. The
creature and countered-spell cases both preserve the opponent's ownership while
casting under the choosing player's control. Dauthi in hand adds no replacement.
These are bounded scenario comparisons, not full-priority or whole-card coverage.

A separate two-case XMage probe confirms a chooser discrepancy: its native
TestPlayer accepts skipping with one eligible void-counter card, resolving the
ability without a play permission. Choosing that card grants permission. The
pinned implementation uses a zero-to-one range. Forge's ordinary callbacks
require one card (minimum one, maximum one, optional false), and Rust rejects
Pass while the mandatory resolution choice is pending. The printed instruction
makes choosing mandatory and playing later optional. No Forge forced-empty
controller or native GUI skip test was used. This finding is recorded separately
from the scenario inventory rather than hidden by normalizing chooser ranges.

The runtime, catalogue and frozen binaries are unchanged from the local Dauthi
checkpoint. Its 577 passing Rust tests, strict Clippy, formatting, builds and
289-trajectory/three-game preservation audit remain bound to this checkpoint.
All 88 ordinary replay perspectives remain verified. Six new Python tests guard
counters, permissions, ownership, candidate sets, native receipts and the chooser
finding; the full suite passes 252 tests. Failed native compile/setup attempts,
the terminated XMage priority-loop attempt and an invalid first Rust diagnostic
fixture are preserved alongside successful runs. Neither native engine's tracked
sources changed.

The schema-38 inventory now contains 292 scenarios: 277 exact within their
recorded comparison bounds and 15 retained discrepancy scenarios, plus the
separate chooser finding above. No whole card or deck is certified. The card
matrix remains unchanged. Evidence: `artifacts/dauthi-native-evidence.json`,
`artifacts/dauthi-combined-native.json`,
`artifacts/dauthi-comparison/first/comparison.json` and
`artifacts/dauthi-native-design/finding.json`.

Next: extend native Dauthi permission, replacement and readiness boundary
coverage, then continue the remaining upstream mill-watcher/Zulaport translations
and the full M1–M7 acceptance contract.

## Previous local checkpoint — Dauthi Voidwalker (schema 38)

Dauthi now exiles opponent-owned cards with a void counter, including cards
leaving the stack. Only the selected replacement adds the counter; a departing
Dauthi still applies to the same simultaneous death event. Its tap-and-sacrifice
ability makes a mandatory choice on resolution when an eligible card exists,
then grants that player permission to play that exile identity until cleanup.
The permission does not depend on the Dauthi that originally exiled the card.

Free casting uses the existing timing, target, payment and resolution paths.
The card keeps its owner while its spell and permanent are controlled by the
player casting it. Printed mana value and colors are unchanged. Alternative
costs and Phyrexian life payments cannot replace the free cost; named taxes and
replicate costs still apply. Lands retain the normal turn and land-play limits.
Counters and permissions do not follow a card to a new zone identity. Shadow
uses the shared blocker restrictions. Tap-cost readiness tracks both players
across entries, control changes and untap steps, including off-turn activation.

All three pinned original XMage Dauthi tests passed and have ordinary Rust
translations: a destroyed creature is exiled and recast, a countered Bolt is
exiled and recast, and Dauthi in hand supplies no replacement. The translations
reexecute deterministically and all 88 ordinary player replay perspectives
verify with inspection disabled. The observation-only policy can choose and
cast the opponent-owned card; the player form requires one explicit selection.

All 577 Rust tests and 246 Python tests pass. Strict all-target/all-feature
Clippy, formatting, and workspace binary/example builds pass. The bounded
schema upgrade independently reconstructs tap readiness and proves that all
289 previous trajectories retain every other state field, prompt, observation
and decision. Three autonomous games retain all 1,819 checkpoints, policy budgets
and match outcomes. Five altered historical inputs are rejected by the new
audit. Earlier failed test/compile attempts remain preserved.

This is local validation, not a completed Dauthi native comparison. The prior
native inventory remains 289 scenarios, with 274 exact comparisons and 15
retained discrepancies; no Dauthi scenario is added to that inventory yet.
Reference inspection found XMage's chooser accepts a zero-to-one range while
Forge marks the choice mandatory. That is an open adapter test, not a confirmed
native discrepancy. The card matrix and whole-card/deck certification remain
unchanged. General continuous layers, unsupported card faces/costs and the
full M1–M7 acceptance contract remain open.

Evidence: `artifacts/dauthi-local-evidence.json`,
`artifacts/dauthi-upgrade-regression/first/verification.json`,
`artifacts/dauthi-views/verification.json` and
`data/references/dauthi-fixtures.json`. Sources before this implementation and
before its resumed validation are preserved under `artifacts/checkpoint-archives/`.

Next: build Dauthi adapters for both pinned native engines, compare the three
translations and the permission/replacement/readiness boundaries, then continue
the remaining upstream mill-watcher/Zulaport translations and M1–M7 work.

## Previous checkpoint — Witch Hunt phase comparisons (schema 37)

All four existing Witch Hunt phase fixtures now match both pinned native engines.
The comparisons cover first priority states in upkeep, draw, precombat main and
end step; each newly stacked trigger; casts; completed resolutions; and final
state. They include life, mana, zones, library sizes, permanent ownership and
control, stack kinds and targets. Native target diagnostics verify that the
end-step ability retains its random-target flag and selects the sole legal
opponent. This two-player evidence does not qualify multiplayer randomness.

The complete cycle transfers Witch Hunt from One to Two, damages Two in the
next upkeep, transfers it back and damages One in the following upkeep. Stifle
counters the end-step trigger without changing control. Gust can destroy Witch
Hunt in response to either trigger: the control transfer then does nothing, while
the upkeep trigger still damages its captured controller. Gust gains life after
the departed Witch Hunt's prohibition stops applying.

XMage uses its normal test-player scheduling and Forge its existing native
phase-advance API. The fixture starts at turn-one precombat main; XMage defers
Witch Hunt's initial battlefield placement to that boundary so it does not add
an upkeep before the fixture begins. The initial states match before any scripted
decisions. The first XMage adapter run queried legal targets after selection,
when the chosen opponent was excluded from the query. The successful second run
queries a cleared copy and checks the live ability's selected target. Both attempts
are preserved. Forge's first run passes. Neither native engine's tracked sources
were modified.

The Rust runtime, catalogue and frozen binaries are unchanged from the Gust
checkpoint. Its 556 passing Rust tests, strict Clippy, formatting, builds and
270-trajectory/three-game preservation audit remain bound to this checkpoint.
The four fixtures retain all 204 ordinary replay perspectives from that audit.
Five new Python tests verify both native runs and reject altered targets, phase
order, controller/owner labels, life totals, source-departure behavior and native
receipts. The full Python suite passes 243 tests.

The combined native inventory is 289 scenarios: 274 exact comparisons within
the recorded bounds and 15 retained discrepancies. No whole card or deck is
certified. Evidence: `artifacts/witch-phase-evidence.json`,
`artifacts/witch-phase-comparison/first/comparison.json`,
`artifacts/witch-phase-combined-native.json` and
`data/references/witch-phase-fixtures.json`.

Next: Dauthi Voidwalker's void-counter tracking and exile-play permission;
remaining upstream mill-watcher/Zulaport translations and the full M1–M7
acceptance contract remain open.

## Previous checkpoint — Fracturing Gust (schema 37)

Fracturing Gust destroys artifacts and enchantments in one batch, counting each
successfully destroyed permanent once. Indestructible permanents survive. Zone
replacements are selected before any permanent leaves, so a departing Rest in
Peace exiles itself and the other destroyed permanents. Life gain happens after
the departures and before queued death triggers resolve. A destroyed Witch Hunt
therefore stops prohibiting Gust's life gain. Existing targeted destruction and
life-gain effects use the same shared interfaces.

Five printed definitions were added: Fracturing Gust, Guardian Automaton,
Darksteel Gargoyle, Ornithopter and Witch Hunt. Artifact creatures have both card
types. Witch Hunt prevents life gain, damages its captured controller on upkeep,
and transfers control to the sole opponent through a targeted end-step trigger.
The supported two-player setting has only one opponent; multiplayer random target
selection and player targeting protection remain unsupported.

All 556 Rust workspace tests and 238 Python tests pass. Strict Clippy, formatting
and all GUI/binary/example builds pass. Nineteen ordinary fixtures reexecute
deterministically; all 526 player replay perspectives verify with inspection
disabled. Tests cover batch replacement rollback, destroyed counts, indestructible
survivors, life-gain prohibition, death-trigger ordering, normal casting, policy
payment and phase-trigger lifetime. Initial compilation/test failures remain
preserved with the corrected successful runs.

Fifteen Gust scenarios match both pinned native engines at cast, completed
resolution and final checkpoints, including mana, zones, life, stack/target kinds
and replacement callbacks. These include all four preserved upstream Gust tests:
departing Witch Hunt, Guardian Automaton's death trigger, Darksteel Gargoyle's
indestructibility and Rest in Peace's departure. Additional cases cover mixed
permanents, overlapping replacements, both players' death triggers, all four W/G
hybrid splits, Counterspell, Stifle and a target leaving before Gust resolves.
The pinned native engines' tracked sources are unchanged. Native receipt tests
reject altered results, callbacks, inputs, adapter sources and JUnit reports.

Frozen binaries preserve all 270 prior trajectories and all three autonomous
games (1,819 checkpoints), apart from validated schema/source/catalogue headers.
The combined native inventory is 285 scenarios: 270 exact comparisons within the
recorded projection bounds and 15 retained discrepancies. The three existing
Forge affected-controller discrepancies for controlled Supplier remain open.
The card matrix now contains 67 reviewed identities out of 1,309, plus 119 entries
with metadata only; no complete card or deck is certified.

Evidence: `artifacts/fracturing-gust-evidence.json`,
`artifacts/gust-comparison/first/comparison.json`,
`artifacts/gust-combined-native.json`,
`artifacts/gust-upgrade-regression/verification.json` and
`data/references/gust-fixtures.json`. Previous sources are preserved in
`artifacts/checkpoint-archives/before-fracturing-gust/`; this checkpoint has a
separate source archive and frozen binaries.

Next: compare the four local Witch Hunt phase fixtures with native scheduling:
the full control/damage cycle, a Stifled end-step trigger, destruction in response
to that trigger and destruction in response to its upkeep trigger. These four
have local coverage only and are excluded from the native count. Dauthi exile-play
permissions and the remaining upstream mill-watcher/Zulaport translations remain
pending. Regeneration, destruction-specific replacements, general continuous
layers, copied abilities and full M1–M7 acceptance remain open.

## Previous local checkpoint — hybrid payments (schema 36)

Ordinary two-colored hybrid symbols now share one payment validator and witness
selector across the engine, policy and editable desktop form. The ten color-pair
counts serialize only when nonzero, preserving every existing card definition.
A fixed-size capacitated matching algorithm can reassign earlier hybrid choices
to satisfy later symbols. It reserves required and generic mana, then minimizes
life paid for ordinary Phyrexian symbols. All other legal exact payments remain
available to the player. Both hybrid component colors contribute to printed color;
each supported hybrid symbol contributes one to mana value. Replicate totals use
checked hybrid counts. Policy funding chooses colors that reduce the unmet cost,
with work charged before matching; existing nonhybrid choices and budgets remain
unchanged.

All 541 Rust workspace tests and 230 Python tests pass. Strict Clippy, formatting,
and all GUI/binary/example builds pass. New checks compare the solver against an
independent exhaustive enumerator for all ten color-pair combinations and mixed
hybrid/Phyrexian payments. They also cover large counts, required/generic mana,
replicate overflow, invalid-cast rollback, policy funding/budget exhaustion and
all four W/G payment splits in the editable desktop form. The first form test
mistakenly expected its numeric widget to reject an out-of-range value instead
of clamping it; the corrected test uses an in-range invalid payment. A historical
audit test's expected output schema was advanced to 36. Failed attempts remain
preserved alongside passing logs.

Frozen binaries reexecute all 270 prior trajectories and three autonomous games
(1,819 game checkpoints), preserving every state hash, decision, observation,
prompt and outcome apart from validated schema/source headers. Catalogue hashes
are unchanged. The retained native inventory is still 255 exact normalized
comparisons and 15 explicit discrepancies; no new hybrid-native comparison or
card qualification is claimed. Original sources are preserved in the pre-change
archive, and the new checkpoint has its own archive and evidence manifest.

Evidence: `artifacts/hybrid-mana-evidence.json`,
`artifacts/hybrid-upgrade-regression/verification.json`,
`artifacts/hybrid-combined-native.json` and
`artifacts/hybrid-mana-design/implementation.json`.

Next: implement batch artifact/enchantment destruction and destroyed-count life
gain for Fracturing Gust, including Rest in Peace departing in the same batch.
All four preserved Fracturing Gust upstream translations remain pending. The
Witch Hunt case also needs life-gain prevention to stop applying after departure;
the Guardian Automaton and Darksteel Gargoyle cases need artifact-creature types.
Monocolored, colorless and Phyrexian hybrid symbols, variable costs and color-
specific cost reductions remain unsupported. The full M1–M7 goal stays active.

## Latest shared-native checkpoint — simultaneous deaths

Nine new ordinary Pyrokinesis scenarios kill Pashalik Mons alongside another
controlled Goblin token, an opponent's token, or the opponent's Pashalik. The cases
cover Rest in Peace, Leyline of the Void, overlapping replacements and both active-
player orders. A departing Pashalik observes another controlled Goblin's death
even when Leyline exiles Pashalik itself. Rest in Peace prevents both deaths; an
opponent's Goblin does not trigger the other player's Pashalik. Triggers are stacked
in active-player/nonactive-player order, with the nonactive player's resolving first.
Dead creatures are absent from target choices, and wrong-player choices roll back.

All nine cases match both pinned native engines at casts, completed resolutions
and final states, including mana, zones, creature/token identity, controller labels,
damage assignments, trigger target sets and replacement callbacks. A direct Rust
helper reexecutes the fixtures and exports the actual divided-damage prompts because
the existing recording format omits those incremental prompts. Native engines
report a four-target damage cap; Rust reports the two available distinct targets.
The comparison preserves the raw native cap and compares the feasible choice set.
The first Forge adapter read its damage total before native target initialization;
the corrected adapter initializes targets first and verifies all damage is assigned.
Both runs and the source-level explanation remain archived.

All 254 ordinary replay perspectives pass, including two trigger-order, 18 trigger-
target and two replacement-choice views. The new Rust integration test checks all
nine fixtures, deterministic repeat, actor rejection and replay tampering. Strict
Clippy and formatting pass. The complete Python suite passes 227 tests, including
five new checks binding APNAP, last-known sources, direct prompt limits, assignments,
replacement callbacks and every native execution receipt. The Rust runtime and
tracked native sources are unchanged; the previous 531-test workspace result and
GUI evidence remain applicable alongside this additional integration test.

The combined native inventory is 270 scenarios: 255 exact normalized comparisons
in both engines and the same 15 documented discrepancies. No card/deck or M1–M7
gate is certified. These cases do not establish ordering between distinguishable
same-controller triggers or simultaneous departure of a replacement source.

Evidence: `artifacts/simultaneous-deaths-evidence.json`,
`artifacts/simultaneous-deaths-comparison/second/comparison.json`,
`artifacts/simultaneous-deaths-design/implementation.json`,
`artifacts/simultaneous-deaths-combined-native.json` and
`data/references/simultaneous-deaths-fixtures.json`.

Next: implement the batch artifact/enchantment destruction, destroyed-count life
gain and hybrid mana needed for the preserved Fracturing Gust reference cases,
including Rest in Peace leaving in the same batch. Dauthi permissions and the
remaining upstream interaction translations/full M1–M7 gates remain outstanding.

## Previous shared-native checkpoint — Pashalik Mons

All 14 local Pashalik scenarios now pass in both pinned native engines and match
the Rust projections at casts, activations, completed resolutions and final states.
The comparisons include life, mana, zones, creature stats, permanent ownership,
tokens, legal target sets, sacrifice candidates and selections, card-name choices,
replacement callbacks, and distinct spell/trigger/activated-ability stack labels.
Native tokens are independently checked as red 1/1 Goblin creature tokens. Self-
sacrifice still leaves the activated ability on the stack; its death trigger goes
above it. Countering either ability produces the distinct expected result.

The Flute case checks that the named activation is forbidden while the death
trigger remains active. Forge separates cost payability from activation restrictions:
the adapter verifies that the cost remains payable and the restriction check denies
activation. Its custom sacrifice decision selects only from native eligible
permanents; native cost payment performs the actual mana payment and sacrifice.
XMage uses its normal test-player choices and captures states after native trigger
preparation. Initial adapter failures and the source-level corrections are preserved.
Neither Rust runtime sources nor tracked native engine sources changed.

Five new Python checks bind the complete 14-case execution receipts, distinct stack
abilities, sacrifice costs/candidates, token identity, naming and replacement choices.
The complete Python suite passes 222 tests. Existing evidence for 531 Rust tests,
strict Clippy, formatting, GUI builds and all 302 local replay perspectives remains
bound to the unchanged runtime. The combined native inventory is now 261 scenarios:
246 exact in both engines and 15 retained discrepancies. These 14 cases introduce
no new discrepancy. The matrix remains at 66 bounded mechanic reviews among 1,309
identities; no whole card or deck is certified.

Evidence: `artifacts/pashalik-native-evidence.json`,
`artifacts/pashalik-comparison/first/comparison.json`,
`artifacts/pashalik-native-design/adapter-notes.json`,
`artifacts/pashalik-shared-combined-native.json` and
`data/references/pashalik-fixtures.json`.

Next: simultaneous departing death watchers and replacement sources, Dauthi
permissions, remaining upstream interaction translations and the full M1–M7 gates.
Complete priority scheduling, copied/general continuous abilities and noncreature
Kindred interactions are not established by this comparison.

## Latest local checkpoint — Pashalik Mons (schema 35)

Pashalik Mons now has its targeted death trigger and mana-plus-sacrifice activation.
The trigger uses pre-event subtypes and the source's last battlefield controller;
self-death is independent of the Goblin filter for other controlled permanents.
The activation pays {3}{R} and sacrifices one controlled Goblin permanent. It has
no tap cost or targeting requirement, so it can be used immediately after casting.
The activated ability is on the stack before costs are paid; a resulting death
trigger goes above it, and either ability can resolve after Pashalik leaves play.

The shared sacrifice interface validates mana, controller and subtype, stages
replacement choices through the existing transaction mechanism, and rolls back
invalid payment, selection or identity allocation. Policy funding/selection,
human session queries, desktop forms and replay prompts use the same interface.
Disruptor Flute prevents the named nonmana activation while leaving death triggers
active. The interface currently supports one printed ordinary-mana, selected-
subtype sacrifice ability per definition. General type/ability changes, copied
abilities, noncreature Kindred representation and phyrexian activation costs are
outside this change.

Fourteen ordinary-action scenarios cover casting and immediate activation,
self/token sacrifice, source death, controller/subtype exclusions, Rest in Peace,
Leyline of the Void, overlapping replacement choices, separately countering the
activation or death trigger, and Flute suppression. Recordings repeat exactly and
verify. All 302 ordinary desktop perspectives pass, including 20 activation,
16 trigger-target, two replacement-choice and two card-name perspectives. This is
automated replay evidence, not manual GUI acceptance.

All 531 workspace Rust tests with all features, 217 Python tests, strict Clippy,
formatting and all GUI/bin/example builds pass. Frozen binaries and source hashes
bind these checks. The schema-35 upgrade reexecutes all 247 prior trajectories and
three autonomous games with 1,819 checkpoints. Every previous state, observation,
prompt, decision and match outcome is unchanged after validating the permitted
schema/source/content header changes. The native inventory remains 247 scenarios:
232 exact in both engines and 15 explicit discrepancies. The 14 local Pashalik
cases are not yet included in native coverage. The card matrix contains 66 bounded
mechanic reviews among 1,309 identities; this is not whole-card certification.

The interrupted audit had already completed; its existing results and the updated
matrix were checked rather than regenerated. Prior changed sources and metadata
remain in `artifacts/checkpoint-archives/before-pashalik/`. Fatal Push/revolt and its
original-reference inspection were completed in an earlier checkpoint below.

Evidence: `artifacts/pashalik-local-evidence.json`,
`artifacts/pashalik-views/verification.json`,
`artifacts/pashalik-upgrade-regression/verification.json`,
`artifacts/pashalik-design/implementation.json` and
`artifacts/pashalik-combined-native.json`.

Next: compare all 14 Pashalik cases in both pinned native engines; extend coverage
to simultaneous departing death watchers and replacement sources; continue Dauthi
permissions, upstream interaction translations and the full M1–M7 acceptance plan.

## Previous shared-native checkpoint — transferred Supplier and replacement decider

The four control-exchange scenarios below now run in both pinned native engines,
along with a fifth case combining Rest in Peace and Leyline of the Void. All five
match Rust's selected cast, completed-resolution and final state/target projections:
control exchange, last-controller death triggers, actual milled cards, stack source
and controller labels, mana, zones and legal target sets. The original owner's
library remains intact. Native initial library order is independently checked.

Strict callback comparison found a Forge discrepancy in three cases. Supplier is
owned by Two and controlled by One when it would leave the battlefield. Rust and
XMage give the replacement choice to One; Forge invokes Two's controller. Two
cases have a compulsory single replacement. The added overlap case confirms the
same disagreement with two actual replacement options. Both options lead to exile,
so the resulting state still matches; the actor mismatch is retained explicitly.
Only two of these five cases count as exact in both engines including callbacks.

Forge's zone-change path constructs a new card copy owned by Two before passing it
as the affected object to replacement handling. The replacement handler chooses
that copy's controller, which defaults to its owner, rather than the separately
saved last-known controller. This source-level explanation and the native callback
records are archived. Rust agrees with rule 616.1 and XMage; neither the Rust
runtime nor the pinned reference engine sources were changed to hide the difference.

The additional overlap fixture records ordinary actions, rejects a choice by the
wrong actor without changing state, repeats exactly, and passes all 32 desktop
perspectives, including four replacement-choice views. Together with the previous
four fixtures, this gives 152 ordinary views. Thirteen relevant Rust tests, strict
Clippy for the new test/example, workspace formatting and all 214 Python tests
pass. The Python checks require the precise recorded discrepancies and detect
altered controllers, target sets, replacement sources, missing callbacks and native
execution receipts. The initial failing callback assertions remain archived.

The shared-native inventory is now 247 scenarios: 232 exact in both engines and
15 explicit discrepancies (the previous 12 plus these three callback differences).
Schema 34, runtime sources, content and engine identities remain unchanged. No
whole card or deck is certified. Pashalik Mons's filtered death trigger and complete
sacrifice activation, token/death-watcher comparisons, simultaneous departing
replacement sources, Dauthi permissions and the full M1–M7 gates remain next work.

Evidence: `artifacts/supplier-control-native-evidence.json`,
`artifacts/supplier-control-comparison/second/comparison.json`,
`artifacts/supplier-control-diagnosis/finding.json` and
`data/references/supplier-control-fixtures.json`.

## Latest additional acceptance — transferred death-trigger source (schema 34)

Four new real-card scenarios exchange Gilded Drake for an opponent-owned
Stitcher's Supplier, then kill Supplier. Its death ability belongs to its last
battlefield controller and mills that player's library, while Leyline of the Void
checks card ownership. A Leyline controlled by Supplier's owner allows Supplier
to die but exiles the new controller's milled cards. A Leyline controlled by
Supplier's new controller exiles Supplier and prevents the death trigger. Rest in
Peace also prevents the death trigger. The original owner's library stays intact.

The cases use ordinary casts, trigger targets, control exchange and damage;
they do not inject controllers into snapshots. All four portable fixtures repeat
exactly and verify, including a rejection check for changing the death trigger's
recorded controller to its card owner. All 120 ordinary desktop perspectives
match, including eight views of the exchange target decision and its actor-only
visibility. The two new tests and ten existing Supplier/control tests pass, as do
strict Clippy for the new test/example and workspace formatting. Runtime sources,
schema, content and engine hashes are unchanged. The previous full runtime suite
remains applicable; these four cases have not yet been compared in both native
engines and do not increase the shared-native count.

All 209 Python tests pass, including two new receipt/source/report guards for
the original upstream runs. The shared-native inventory remains 242 cases,
230 matching both engines and the same 12 explicit discrepancies.

Five previously unarchived original XMage tests now pass: both Zulaport Cutthroat
death/devour tests and Fracturing Gust's departing life-gain prohibition, death
trigger and indestructible tests. The already verified Gust/Rest in Peace method
was reused without rerunning it. Exact sources, logs, reports, bounded searches,
rule references and per-method translation gaps are archived. Neither set is
claimed as a complete Rust translation. In particular, the original Gust/Rest in
Peace test does not explicitly assert Rest in Peace's final zone; a shared case
must add that assertion.

The inspected next candidate is Pashalik Mons: keep self-death separate from the
other-Goblin filter and implement its mana-plus-Goblin-sacrifice activation before
registering the card. Native token/death-watcher and simultaneous departing
replacement-source comparisons remain pending. Haywire Mite additionally needs
artifact-creature types and noncreature artifact/enchantment targets.

Evidence: `artifacts/supplier-control-views/verification.json`,
`artifacts/death-boundary-design/inspection.json` and
`artifacts/death-boundaries-evidence.json`. Prior status text is preserved in
`artifacts/checkpoint-archives/before-death-boundaries/manifest.json`.

## Latest shared-native checkpoint — Stitcher's Supplier (schema 34)

All ten Supplier scenarios now pass in both pinned native engines and match Rust's
selected cast, completed-resolution and final projections exactly. They cover
entry and death milling, short/empty libraries, Rest in Peace, both Leyline owners,
overlapping replacements, Torpor Orb suppressing entry but not death, countering
Supplier itself and countering its entry trigger while retaining the later death
trigger. Both adapters run the real card abilities and native zone/replacement
handling; tracked reference engine and card sources are unchanged.

The comparison includes the top-first stack's card/source/controller and
spell-versus-trigger labels at every selected checkpoint, not just its size.
It also checks actual milled names, remaining library sizes, hands and public
zones, creature state, life/mana, permanent owners/controllers, legal target sets
and selected targets. Initial library order is independently read from each native
engine and checked against the fixture. XMage's per-card overlapping replacement
callbacks and Forge's additional single-source callbacks retain their actual
counts, candidates, selected sources and affected actors.

All 207 Python tests pass, including four new guards for altered trigger stacks,
missing resolution states, library order, replacement choices, native receipts
and duplicate/skipped test cases. Runtime sources, schema 34, content/engine
identities and frozen binaries are unchanged from the local checkpoint, retaining
its 520-test all-features run, strict Clippy, GUI builds, ten repeated recordings,
268 ordinary desktop perspectives and complete prior-trajectory audit.

The native inventory is now 242 scenarios: 230 exact in both engines and the same
12 explicit discrepancies. The mechanic matrix remains 65 bounded reviews among
1309 candidate identities, with 119 reference-only identities and no whole-card
or deck certification. The four original Supplier-using XMage methods still
reverify unchanged; their Glowing One and Infesting Radroach mill-watcher behavior
is not translated by these independently authored shared scenarios.

Evidence: `artifacts/supplier-native-evidence.json`,
`artifacts/supplier-comparison/first/comparison.json` and
`data/references/supplier-fixtures.json`. All 1,471 preceding evidence entries
remain intact or resolve to exact archived copies of updated documentation and
metadata. These comparisons do not qualify full priority scheduling, physical
copy identities, mill-specific watchers or complete games/decks.

Next: shared token/death-watcher and simultaneous departing replacement-source
coverage, Dauthi's counters/exile permissions, remaining upstream interactions
and the full M1–M7 acceptance gates.

## Previous local implementation — death events and Stitcher's Supplier (schema 34)

The zone-event module now detects actual creature deaths after replacement
destinations are decided. Death abilities inspect the entire pre-event battlefield,
including sources that leave simultaneously, and capture source identity and
controller before the move. Tokens can cause death triggers before they cease to
exist; a battlefield-to-exile replacement does not count as dying. Abilities enter
the existing SBA, APNAP ordering and target-selection sequence. Invalid actions
and exhausted identity allocation still roll back the whole action.

Definition metadata supports battlefield death watchers for this creature,
another creature or any creature, with controller and nontoken filters. It does
not imply optional, intervening-if, one-or-more, delayed or graveyard-active
watchers, nor general continuous-layer/copy behavior. Empty metadata is omitted
from serialization. Removing the new Supplier definition and its metadata restores
the exact schema-33 catalogue hash; the damage catalogue is unchanged.

Stitcher's Supplier is now a controlled development definition: {B}, 1/1 Zombie,
with separate entry and death triggers that mill three cards. Milling uses the
actual top library identities, moves as many cards as possible through the shared
replacement path, and does not set failed-draw state on an empty library. Overlapping
replacements suspend the batch without moving or milling a card twice. Entry
suppression does not suppress death triggers. Mill-specific, discard and sacrifice
watchers remain separate unimplemented event work.

Five core tests cover simultaneous departing watchers, APNAP ordering, replacement
destinations, token cleanup, last-controller filters, nondeath zones, target timing,
allocation rollback and metadata round trips. Seven runner tests cover Supplier,
top-card milling, short/empty libraries, entry suppression, replacement continuation,
catalogue preservation and ten exact repeatable fixtures with replay tamper checks.
The fixtures also counter Supplier itself and its entry trigger separately.

Four original XMage methods using Supplier passed before implementation. They
exercise Glowing One's mill-life watcher and Infesting Radroach's graveyard trigger;
their exact interaction translations remain pending. Relevant native sources,
licenses, pinned rules, the bounded Forge search and method dispositions are
preserved in `artifacts/death-events-design/implementation.json`. The initial three
Rust unsupported-card failures remain in `artifacts/supplier-red-tests.log`.

All 520 Rust tests pass with all features, along with strict Clippy, formatting,
the GUI builds and all 203 Python tests. The first workspace run exposed a historical
catalogue-delta test that needed to exclude Supplier before checking its old hash.
The first Python run exposed one current-output schema assertion still expecting
33. Those failed logs and pre-change files are retained. Recordings now use schema
34, and the engine source identity includes the new death-event module.

All ten local Supplier recordings repeat byte-for-byte and verify. All 268 ordinary
desktop perspectives match, including eight replacement-choice views. New shared
XMage/Forge Supplier, token/death-watcher and simultaneous departing replacement
comparisons remain pending; these local fixtures are not counted as new native
matches. The mechanic inventory now has 65 bounded reviews among 1309 candidate
identities and 119 reference-only identities. No whole card or deck is certified.

Local evidence: `artifacts/death-events-local/verification.json` and
`data/references/supplier-fixtures.json`. The schema-upgrade audit and consolidated
checkpoint are `artifacts/death-events-upgrade-regression/verification.json` and
`artifacts/death-events-local-evidence.json`. All 232 previous scenarios and all
1,819 checkpoints of the three-game autonomous match retain every full-state hash,
observation, prompt, action and result. Only validated schema/engine/catalogue and
match-source headers differ. The prior native inventory remains 220 exact matches
and 12 explicit discrepancies. All prior inputs, recordings and frozen binaries
remain preserved; modified sources and metadata have explicit pre-change archives.

Next: run the shared Supplier scenarios through both native engines, then cover
native token/death-watcher and simultaneous departing replacement-source cases.
Dauthi's counters/exile permissions, untranslated upstream interactions and all
M1–M7 acceptance gates remain open.

## Previous shared-native checkpoint — Leyline opening actions (schema 33)

Eight additional opening scenarios match both pinned native engines. They cover
both starting seats, multiple Leylines, declining all copies, an opponent-only
Leyline, no eligible cards, bottoming the only Leyline, and retaining a Leyline
after bottoming a Swamp. Comparisons bind each player's observed mulligan hands
and decisions, bottom candidates/selections, opening candidates/selections in
starting-player order, and final hands, battlefield, graveyards, exile, life,
mana, stack size and library sizes.

These fixtures use seven-card libraries containing only Leyline and Swamp, making
hand composition invariant under native shuffling. They do not qualify legal
constructed decks, shuffle entropy, physical-copy order or hidden library identity.
Raw native library lists remain archived; the shared projection explicitly uses
their sizes rather than inventing Rust library contents from bottom decisions.

XMage runs real Game.start, London mulligans and OpeningHandAction abilities,
stopping before turns. Forge runs real GameAction.startGame and opening abilities,
stopping at its first-turn hook after untap initialization and before priority.
Rust reaches first upkeep. These cases compare the selected phase-independent
state, not identical phase boundaries. XMage's per-copy opening asks and Forge's
per-player menus remain counted in native diagnostics. Mulligan decisions are
compared per player: Forge redraws/bottoms a player before querying the next,
whereas XMage and Rust collect declarations first. Global callback timing is
outside this comparison.

All eight fixtures regenerate exactly, repeat and verify; removing any recorded
opening prompt fails replay verification. All 94 ordinary desktop perspectives
match their recordings and preserve actor privacy, including 38 mulligan, six
bottom and 34 Leyline-placement views. The first XMage attempt is preserved: its
StubPlayer helper queried bottom targets with a null controller; the adapter now
queries real legal candidates with the player's identity. No tracked native
engine/card source or Rust runtime source changed.

Seven original XMage LondonMulliganTest methods pass without modification. Their
source, reports, licenses, relevant opening implementations and pinned CR 103.5–6
are archived. Their larger decks, repeated/free mulligans and physical-identity
assertions remain pending full method translation. The bounded Forge tracked-test
search found AI opening-hand strategy tests, which are not counted as dedicated
Leyline pregame rules tests. The new shared fixtures are independently authored.

The new Rust integration test passes with all features, as do formatting, strict
Clippy and all 198 Python tests, including five new evidence mutation guards.
Schema 33, engine/content hashes and frozen binaries are unchanged, retaining the
previous 506-test all-features runtime run and prior shared-fixture test. The native
inventory is now 232 scenarios: 220 exact in both engines and the same 12 explicit
discrepancies. The matrix remains 64 reviewed of 1309 candidate identities, with
119 referenced metadata identities and no whole-card/deck certification.

Evidence: `artifacts/leyline-opening-evidence.json`,
`artifacts/leyline-opening-comparison/first/comparison.json`,
`artifacts/leyline-opening-shared-local/verification.json`, and
`data/references/leyline-opening-fixtures.json`. All 1,238 previous evidence entries
remain intact or resolve to exact archived copies of updated documentation and
review metadata. Fatal Push/revolt and its original-test inspection were already
completed earlier; their checkpoint is retained below.

Next: shared token/death-watcher and simultaneous departing replacement-source
scenarios, Dauthi Voidwalker's counters/exile-play permission, remaining upstream
interaction translations and the full M1–M7 acceptance gates.

## Previous shared-native checkpoint — graveyard replacements (schema 33)

Ten shared scenarios now pass in both pinned native engines and match Rust's
selected projections exactly. They cover Rest in Peace replacing both players'
deaths and resolving spells, Leyline replacing only opposing cards, Rest in Peace's
entry trigger and its separate counterability, removal of the static source,
Thoughtseize's discarded card and life loss, overlapping replacement choices,
Lotus Petal's sacrifice/mana ability, and a countered spell. Comparisons include
cast, completed-resolution and final states, both players' zones/life/mana,
creature state, permanent ownership/controller, legal targets and selected targets.

The adapters record native replacement and discard callbacks independently.
Overlapping replacements choose the same source for the same affected player as
Rust, including the switch from Thoughtseize's target to its caster. Forge also
invokes its controller for a single applicable replacement; those calls remain
in the trace and their source and affected-player counts are checked. XMage's
single-source automatic application is preserved as such. Full priority timing,
opening actions and hidden physical-copy ordering are not compared by these cases.

All ten Rust fixtures regenerate exactly, repeat and verify. All 140 ordinary
desktop views match their recordings, including six replacement-choice and two
private discard-choice perspectives. The first collection's builder hash changed
during formatting; a separate verifier rechecked every unchanged recording/view
and bound the formatted builder plus its fixture-agreement test. Initial native
attempts are retained: an XMage adapter guard delayed its stack wait past Rest in
Peace's resolution, and Forge rejected an unused import. Both adapter issues were
fixed; no tracked native engine or card source changed.

All 193 Python tests pass, including four new native/projection mutation guards.
The new Rust shared-fixture test, formatting and strict Clippy pass. Runtime sources,
engine/content hashes, schema and frozen executables are unchanged from the local
checkpoint, retaining its 506-test all-features run, GUI build and complete replay
regression evidence. The native inventory is now 224 scenarios: 212 exact in both
engines and the same 12 documented discrepancies. Rest in Peace and Leyline have
bounded mechanic reviews, bringing the matrix to 64 of 1309 candidate identities;
119 referenced metadata identities remain unchanged. No whole card/deck is certified.

Evidence: `artifacts/graveyard-replacement-native-evidence.json`,
`artifacts/graveyard-replacement-comparison/verified/comparison.json`,
`artifacts/graveyard-replacement-shared-local-reverified.json`, and
`data/references/graveyard-replacement-fixtures.json`. The 23 inspected original
reference tests remain hash-bound; the new shared cases are independently authored
and do not claim complete method-by-method translation.

Next: add native opening-hand and token/death-watcher comparisons, extend shared
simultaneous-departure coverage, and continue Dauthi Voidwalker's counters and exile
play permission. General replacement/layer interactions and the full M1–M7 gates
remain open. The current initial-setup limitation is described in the local
checkpoint below; normal gameplay supports resumable replacement decisions.

## Previous local checkpoint — graveyard replacements and opening Leyline (schema 33)

Rest in Peace and Leyline of the Void now have controlled development definitions.
A shared zone-event module replaces applicable graveyard destinations with exile.
It plans simultaneous moves against the same battlefield, including departing
replacement sources. Opponent-only applicability uses the destination card's
owner; the affected controller/owner chooses between overlapping effects in APNAP
order. Rest in Peace includes tokens; Leyline excludes them. Spell copies do not
become cards through this mechanism.

Replacement choices suspend costs, resolution and state-based actions without
opening priority. A serialized continuation reexecutes the original action with
validated prior choices, so a sacrifice, mana payment or life loss happens exactly
once in the committed state. Invalid actors, choices and capacity failures leave
the current game unchanged. The snapshot, replay checkpoint, policy, live-session
prompt and human controls all carry the typed replacement choice. Ordinary player
views expose the prompt only to its actor and do not add hidden card faces.

Rest in Peace's entry trigger exiles both graveyards and can be countered separately
from its static effect. Leyline may begin on the battlefield after mulligans and
bottom choices, in starting-player order. Each player may place eligible copies
or decline; cards already bottomed are ineligible. Normal opening sequences with
no such cards retain their prior trajectories. Human controls and the development
policy support these choices.

Four core tests cover simultaneous departing sources, APNAP ordering, source-zone,
controller/owner and token applicability, invalid transitions, serialized
continuations and definition metadata. Eight integration tests cover both owners'
deaths and resolving spells, opponent-only replacement, source removal, countering
the entry trigger, opening order/privacy, mulligan bottoming, sacrificed mana
sources and switching actors during Thoughtseize's resolution. Two portable local
fixtures additionally exercise replay and human controls. All 16 ordinary desktop
perspectives verify, including replacement and opening-placement prompts. Replay
mutation tests reject missing or altered choices and changed decision actors.

All 506 Rust tests with every feature enabled and all 189 Python tests pass.
Formatting, strict Clippy and the GUI build pass. Frozen binaries reexecute all
214 previous scenarios and the three-game autonomous match, preserving every
state hash, observation, prompt, decision and result, including all 1,819 game
checkpoints. Only validated schema/engine/catalogue/match-source headers differ.
Removing exactly the two new cards restores the prior catalogue hash; the damage
catalogue is unchanged. All 1,505 preceding checkpoint evidence entries remain
available, with 44 changed originals resolved to exact archived copies.

The original pinned reference reports remain intact and reverify: 21 selected
XMage tests and two Forge tests passed unmodified. This is reference inspection,
not yet a shared native comparison of the new Rust behavior. The 214-case native
baseline remains 202 exact cases and 12 documented discrepancies; no new native
case or card-review qualification is claimed here. Evidence:
`artifacts/graveyard-replacement-local-evidence.json`,
`artifacts/graveyard-replacement-upgrade-regression/verification.json`, and
`artifacts/graveyard-replacement-local/verification.json`.

Next: translate shared replacement scenarios into both pinned native adapters,
then continue Dauthi Voidwalker's void counters and exile-play permission. Dauthi
remains unregistered. Broader death/discard/sacrifice watchers, layered/type-changing
interactions and the method-by-method upstream translations remain pending in
`artifacts/graveyard-replacement-design/implementation.json`. Controlled setups
requiring replacement choices during initial state-based actions are rejected;
normal gameplay actions support resumable choices. No replacement card, whole
deck or M1–M7 completion gate is certified by this local checkpoint.

## Previous shared-native checkpoint — Bowmasters turn boundaries and retained Army types (schema 32)

Six additional scenarios match both pinned native engines exactly. They cover the
first draw in the opponent's own draw step, preceding upkeep draws, Bowmasters
entering after that first draw, its controller's own draws, opponent draws during
another player's draw step, and an existing Zombie Army retaining Zombie while
gaining Orc. The phase transitions and normal draws run through the actual rules
engines. Comparisons include the first priority state in each upkeep, draw step
and precombat main phase, cast/completed-resolution/final states, legal target
sets, mana, counters, subtypes and independently observed choices. Draw counts are
compared during Draw; native internal counters have different lifetimes outside
that step. Rust's reset to zero is independently asserted at the boundaries.

Lazotep Reaver and its black Zombie Army token are justified out-of-pool fixtures
that create the existing Army through normal card play. Removing exactly those
two definitions restores the prior catalogue hash. The core engine source hash
and rules schema remain unchanged. Neither card is added to the candidate release
pool or certified as a complete implementation.

All 208 previous scenarios and the three-game autonomous match preserve their
complete trajectories, including all 1,819 game checkpoints. Only validated
catalogue and match-source headers change. The six new cases have 366 ordinary
desktop perspectives, including eight private Brainstorm perspectives; each view
is checked against its replay observation. Six prior desktop regression frames
also pass, including both draw-history and private-search perspectives.

All 473 Rust workspace tests and 184 Python tests pass. The new tests reject
changed draw history, lost Zombie/Orc types, altered native callbacks, forged
receipts and omitted/duplicate/skipped native test cases. Formatting, strict
Clippy, five GUI regressions and the GUI build are checked for this checkpoint.
An initial Forge adapter advanced out of declare-attackers too early; its phase
mapping was fixed without changing native rules sources. The initial desktop
collector had a copied count assertion, and Cargo replaced its live executables;
the original outputs remain preserved and every frame was revalidated with frozen
current binaries. Failed attempts and exact adapter/collector sources are retained.

The combined native inventory is 214 scenarios: 202 exact in both engines and the
same 12 explicitly documented discrepancies. The matrix remains 62 of 1309
candidate identities reviewed, with 119 reference metadata identities. Evidence:
`artifacts/bowmasters-boundaries-evidence.json`,
`artifacts/bowmasters-boundaries-comparison/verified/comparison.json`, and
`data/references/bowmasters-boundaries-fixtures.json`.

Next: continue the broader mechanics and M1–M7 acceptance work. Draw replacements,
general type-changing layers, broader counter/damage effects, the untranslated
original Bolg/Sphinx/ending-turn/Persist-AI behaviors and complete card/deck
qualification remain open. No full-plan completion is claimed.

## Previous checkpoint — shared Bowmasters native comparisons (rules schema 32)

All ten local Bowmasters fixtures now execute on both pinned native engines and
match their Rust projections exactly. The comparison checks cast, completed
resolution and final states, six-slot mana pools, legal target candidates and
selected targets, Army counters and subtypes, owners/controllers, non-target
Army choices and private Brainstorm returns. Native callbacks complete some
choices inside resolution; Rust exposes those as separate decisions. The common
checkpoints wait for those choices and trigger placement to finish. Complete
priority/prompt timing and hidden physical-copy order are not compared.

Both native adapter suites pass ten tests. An initial Forge adapter compile error
used the wrong color-query method. An initial XMage adapter run passed nine cases
but scheduled Drake before the opponent's Army existed; its separate player
queues now keep the active player passing through the opponent's flash sequence.
Both failed attempts, exact adapter sources, logs and reports remain preserved.
No tracked native engine source or card definition was changed.

All 177 Python tests pass, including new guards for altered native receipts,
missing/duplicate/skipped test reports, changed counters/types/targets and omitted
or altered callback choices. The Rust runtime is unchanged from the local
checkpoint, retaining its 472-test, GUI, Clippy, formatting and replay evidence.
The combined native inventory is now 208 scenarios: 196 exact in both engines and
12 previously documented discrepancy cases. Bowmasters is a reviewed controlled
slice, bringing the matrix to 62 of 1309 candidate identities; 119 reference
identities remain in the metadata inventory. No whole card/deck is certified.

Evidence: `artifacts/bowmasters-native-evidence.json`,
`artifacts/bowmasters-comparison/verified/comparison.json`, and
`data/references/bowmasters-fixtures.json`. Earlier local evidence and runtime
binaries remain unchanged in their checkpoint archive. Next: translate shared
first-draw-step timing/exemption scenarios and existing non-Orc Army subtype
scenarios, currently covered by core tests and XMage boundary probes. Draw
replacements, general type-changing layers, broader counters and damage effects,
native AI strategy and the full M1–M7 acceptance contract remain open.

## Previous checkpoint — local Bowmasters and amass (rules schema 32)

Orcish Bowmasters is registered with flash, its entry trigger and its opponent-draw
watcher. Each targeted trigger deals one damage and amasses Orcs 1 within the same
resolution. An illegal target prevents both instructions. Removing Bowmasters
before a draw prevents detection; removing it after detection preserves the queued
abilities. Torpor Orb suppresses the entry trigger but leaves draw triggers active.

Amass creates its black 0/0 Orc Army token when necessary, then places counters
before state-based actions. With multiple controlled Armies it suspends resolution
for one mandatory, non-targeting choice. Existing Army subtypes are retained and
Orc is added when absent. Added subtypes and counters survive control changes and
are discarded on zone changes. Damage followed by growth can save an Army from
lethal damage. Invalid choices and capacity errors preserve transactional state.
Printed creature subtypes are separate definition metadata, included in the
content hash. Removing Bowmasters and its token restores the prior catalogue hash
exactly; the damage catalogue is unchanged.

Ten local card fixtures cover entry, damage before growth, three Brainstorm draws,
own draws, source removal before/after detection, Torpor Orb, illegal targets and
multiple Armies created through Bowmasters plus Gilded Drake. The policy targets
the opponent from either seat and chooses a legal Army. Human radio controls
require one Army; choices display its stats, damage and identity. Board and detail
views display counters and gained subtypes. These are legal development-policy
choices, not a claim of complete strategic play.

All 472 workspace tests, 173 Python tests, the clickable Army-choice test, five
existing GUI regressions, strict Clippy and formatting pass. The schema-32 audit
reexecutes all 198 previous complete scenarios and three autonomous games,
preserving all 1,819 game checkpoints after validating only the changed
schema/source/content headers. All 300 ordinary desktop perspectives for the ten
new scenarios match their recorded views, including both Army-choice perspectives
and ten private Brainstorm perspectives. Six prior desktop checks also pass,
including both draw-history and Surgical private-search views. Evidence is indexed
in `artifacts/bowmasters-local-evidence.json`; the complete current sources and
diagnostic binaries are archived under `artifacts/checkpoint-archives/bowmasters-local/`.
The earlier draw, counter and Surgical evidence
remain preserved with exact archived sources. Historical draw-upgrade tests now
use the archived schema-31 auditor, while fresh current playback still rejects
forged or missing draw history.

This is a local implementation checkpoint. Existing native coverage remains 186
exact comparisons and 12 explicit discrepancies; none of the new Bowmasters
fixtures has yet been compared on both native engines. The preserved 20 original
reference passes and nine project-authored XMage probes have been rechecked.
Next: shared Bowmasters adapters and projections for pinned XMage and Forge,
followed by discrepancy review. No support-matrix promotion, whole-card/deck
certification or M1–M7 completion is claimed. General type-changing layers, draw
replacements, noncreature draw watchers, planeswalker/battle damage targets and
broader counter mechanics remain open.

## Previous checkpoint — draw history and draw watchers (rules schema 31)

Successful in-game draws now update public per-player history for the current
draw step, whether or not any watcher is present. That history resets at draw-step
boundaries. The first draw is exempt only during the drawing player's own draw
step; upkeep draws and draws during another player's draw step do not receive
that exemption. Opening-hand generation, failed draws and non-draw library-to-hand
selections do not emit these events.

Creature and token definitions can register draw watchers for their controller,
an opponent or either player. Each successful card draw captures matching source
identities and controllers immediately. The ordinary trigger machinery handles
post-resolution state-based actions, APNAP ordering and targeting. Removing a
source before the draw prevents detection; removing it afterward preserves its
waiting abilities. Targeted triggers now use shared legal-target enumeration,
including player targets for damage. The development policy prefers the opponent
for damage triggers instead of damaging itself from seat one.

Ten core regressions and one two-seat policy/replay regression cover draw timing,
private resolution, source lifetime, control changes, token watchers, APNAP,
non-draw selections, failed-draw loss and transactional capacity errors. All
461 workspace tests, 170 Python tests, five GUI regressions, formatting and strict
Clippy pass. The unchanged card catalogue retains its exact previous content hash.
The schema-31 audit reexecutes all 198 prior scenarios and the three autonomous
games, preserving every earlier decision and checkpoint after removing only the
new history field and validating source/schema headers. It independently derives
the history at 164 draw-step checkpoints and restores all earlier full-state
hashes. Existing native results remain 186 exact comparisons and 12 explicit
discrepancy cases; no new native Bowmasters comparison is claimed.

Evidence is indexed in `artifacts/draws-evidence.json`. The earlier counter and
Surgical checkpoints remain archived. Bowmasters is not registered yet. Next:
Army creature subtypes, non-target amass choices, damage-then-amass resolution,
then the card's native shared fixtures, policy and human-control integration.
Draw replacements, noncreature draw watchers, optional/intervening-if triggers,
planeswalker/battle damage targets and complete card/deck qualification remain
outside this increment.

## Previous checkpoint — permanent counters and Bowmasters reference inspection

The next Bowmasters prerequisite now has persistent, typed +1/+1 counters on
permanents. Counters contribute to derived creature stats and lethal-damage
checks, appear in both players' public observations, and survive cleanup and
control changes. Successful zone changes discard them; failed changes preserve
them. Adding zero is a no-op, and count overflow rejects the operation atomically.
The bounded count is `u16`; other counter kinds, counter removal/replacement
effects, and counters outside the battlefield are not implemented by this API.

Six new regressions and an expanded control-change test cover serialization,
visibility, derived stats, lethal damage, cleanup, zone changes and capacity.
The workspace passed 450 tests. After a test-only formatting adjustment, all
112 core tests passed again. Strict Clippy, formatting, 168 Python tests and five
GUI regressions pass. Empty counter maps are omitted from serialization, so the
rules schema remains 30. All 198 earlier complete scenarios and three autonomous
games (1,819 game checkpoints) reexecute identically except for the engine source
fingerprint. Content and match-source hashes are unchanged. The earlier native
comparison results remain 186 exact and 12 explicit discrepancies; this adds no
new native comparison or playable card. Evidence is in
`artifacts/counters-evidence.json`, with replay audit details in
`artifacts/counters-upgrade-regression/verification.json`.

Before these Rust changes, 20 selected original XMage/Forge tests and nine
project-authored XMage Bowmasters probes passed. The probes verify draw-step
timing, individual draw events, own-draw exclusion, non-target amass choices,
retained/added Army subtypes, damage-before-growth sequencing and Torpor Orb.
The first probe run failed in our adapter's source-less setup choice; that run
is preserved and the adapter correction passes. Native tracked sources were
unchanged. `tools/verify_bowmasters_reference.py` checks the preserved reports,
sources and original test dispositions. The receipt is
`artifacts/bowmasters-reference-inspection.json`.

Next: global draw-step history and draw-trigger detection, followed by creature
subtypes, resumable non-target amass selection and Bowmasters integration. No
Bowmasters definition, counter-placing card, native shared Bowmasters fixture,
counter-specific human control, or full card/deck certification is claimed.
The Surgical runtime, recordings and evidence remain preserved in their existing
archives; `game.rs` and the dual-land implementation were not edited here.

## Previous checkpoint — Surgical Extraction (rules schema 30)

Surgical Extraction uses shared Phyrexian payment and a resumable named-card
search. The caster may select zero, some or all matching cards in the target
owner's graveyard, hand and library. The target is optional within that selection;
the owner's library shuffles even when no cards are selected. Exiled cards receive
fresh identities. Invalid choices, capacity errors and exhausted randomness roll
back the complete choice. A target that leaves its graveyard causes no search or
shuffle, even when another card has the same name.

Only the caster receives the searched private cards through the resolution prompt.
Policy targeting uses public graveyard information; human checkbox controls permit
zero and partial selection. Shared Phyrexian payment retains printed symbol
identity, supports exact mana/life choices and applies Flute's additional mana tax.
Paying the last two life is legal and then causes the ordinary loss check.

All nine shared fixtures ran on both pinned native engines. Three have exact
cast/resolution/final, target and mana projections in both. Five preserve Forge's
compulsory graveyard exile as an explicit discrepancy. The remaining last-life
case records terminal cleanup differences: XMage clears the losing graveyard and
Forge removes the losing player's spell from the stack. Outcomes agree. XMage
matches eight projections overall; Forge matches three. Actual private search
callbacks, optional selections, searched-card visibility, owner shuffle counts
and Forge's adjusted mana/life payments pass independent checks. Native shuffle
order and complete priority/prompt timing are not controlled or compared.

The selected original tests passed before implementation: 29 passes. Additional
reference diagnostics retain seven passes and three precisely checked Forge
optionality failures. No native definition or tracked source was modified. The
Forge adapter uses the ordinary controller payment interface to choose the legal
last-life payment that its AI conservatively declines. These scripted cases do not
qualify native AI strategy or translate all original tests.

The unchanged runtime passes 444 default workspace tests, the clickable human
search-control test, five GUI regressions, formatting and strict Clippy. All 163
Python tests pass, including evidence-corruption, private-choice and discrepancy
guards. All 112 diagnostic frames match both player observations, including 16
private-search perspectives with inspection disabled. The schema-30 audit
preserves all 189 earlier complete trajectories and three autonomous games across
1,830 desktop frames; only validated schema/source/content headers differ.
Removing Surgical restores the previous content hash exactly. Combined native
coverage is 198 scenarios: 186 exact projections and 12 explicit discrepancy cases.
The matrix reviews 61 of 1309 candidate identities; 119 referenced identities remain
metadata. Evidence is indexed in `artifacts/surgical-evidence.json`. The earlier
local-only checkpoint remains in `artifacts/surgical-local-progress.json`.

Split/interchangeable names and copied characteristics, other spell/activation
life-choice paths, hybrid Phyrexian costs, general cost reductions/payment windows,
controlled native shuffle outcomes and broader policy strategy remain open. No
complete card, deck or M1–M7 gate is certified.

## Previous checkpoint — Fatal Push and revolt

Fatal Push now uses a shared conditional destruction effect. Any creature is a
legal target; mana value and revolt are evaluated at resolution. Successful
battlefield departures record the departing permanent's last controller, including
tokens and sacrifices; failed moves and moves between other zones do not count.
This public per-player history clears when the next turn begins. Indestructible
continues to prevent destruction. Recordings now use schema 29 for the new state.

Six focused integration tests and three history/turn-boundary tests pass.
Eight shared input scenarios reexecute deterministically and reject forged public
departure history. All eight match pinned XMage and Forge at cast, resolution
and final checkpoints, including mana, revolt history, battlefield target
candidates and selected targets. All 100 diagnostic frames match both player observations with inspection disabled.
XMage queries the real cast ability because its
explicit-target test helper bypasses the choice callback.
Policy funding and targeting use public revolt history and printed mana values. The
selected original tests passed before implementation: four XMage and eight Forge.
Their reports are preserved in `artifacts/reference-tests/revolt-original-receipt.json`.
The original red Rust run is preserved in `artifacts/revolt-red-tests.log`.
The bounded schema-29 audit preserves all 181 prior trajectories and all three
featured-match games, including every old full-state hash after removing only the
new history field. The new history is independently derived from state changes.
Every other observation, prompt and decision remains equal. Featured playback
verifies across 1,830 frames. Combined native coverage is 189 scenarios: 183 exact
projections and six unchanged terminal-cleanup discrepancies.

The full Rust suite passed 436 tests; the subsequent zone-only replay identifier
change passed 26 library tests, including its new incompatibility regression.
All 148 Python tests and strict Clippy pass. Zone-only recordings now identify
engine `zone-scenario-v3`. The matrix reviews 60 of 1309 candidate identities.
Evidence is indexed in `artifacts/revolt-evidence.json`.

Face-down/copied characteristics, regeneration and zone replacements, complete
upstream test intent, broader policy strategy and full card/deck qualification
remain open. No M1–M7 gate or complete card/deck is certified.

## Previous checkpoint — Disruptor Flute

Disruptor Flute has a mandatory as-entry card-name choice, artifact flash,
additive spell-cost increases, and a shared restriction on nonmana activations.
Alternative costs pay the same additional mana; existing stack objects retain
their independent lifetime. The name is public and clears on zone changes.
Policy funding and human name/payment controls use the same engine interfaces.

The pinned complete Oracle snapshot supplies 36,291 name choices, including face
names and names outside the playable pool. This catalogue grants no card support.
Interchangeable-name equivalence and complete Oracle membership review remain open.
Initial battlefield setup and other entry paths requiring an unresolved naming
choice fail closed; general simultaneous entry choices are not implemented.

Twelve shared scenarios match both pinned native engines at cast, as-entry choice,
entry and final checkpoints. They cover both players' taxed casts, stacked taxes,
alternative-cost Force of Will, an unpayable Bolt, removal of Flute, unsupported
and face names, Orb/Thrull entry suppression, Wasteland's nonmana restriction and
Lotus Petal's mana exemption. Actual native name callbacks and activation legality
are recorded. The original tests passed before implementation: nine XMage and two
Forge. Failed adapter attempts and their diagnoses are preserved; native engine
sources remain unchanged.

Rules recordings use schema 28. **427 Rust tests and 145 Python tests pass**, with
strict Clippy and formatting. The expanded twelve-fixture Rust replay test also
passes. The bounded audit preserves all 169 prior complete scenario trajectories
and the featured three-game match across 1,830 frames. The combined shared set is
181 scenarios: 175 exact native projections and six unchanged terminal-cleanup
differences. All 244 new diagnostic frames match both players' observations with
inspection disabled. Evidence is indexed in `artifacts/flute-evidence.json`.

The matrix reviews 59 of 1309 candidate identities, with 119 referenced identities
tracked as metadata. Continuous ability/name changes, general cost reductions and
payment windows, full policy strategy and manual-client qualification remain open.
No whole card, deck or M1–M7 gate is certified.

## Previous checkpoint — Thoughtseize and public hand reveals

Thoughtseize now resolves through shared reveal/discard and life-loss instructions.
The target player's entire hand is visible to both players while the caster chooses
one nonland card. A lands-only hand still appears for acknowledgment; an empty hand
continues immediately. Both cases lose two caster life. The spell remains on the
stack until the choice and life loss finish, and invalid choices or capacity errors
roll back atomically. Discarded objects receive fresh graveyard identities.

The bot and human form use the same typed choice. Replay/live boards show public
reveals without private inspection and close them after resolution. Eight shared
scenarios pass both pinned native engines with exact cast/final and reveal/choice
projections. Original-test dispositions include the still-unsupported Smiter discard
replacement, Cryptic Command/Remand interactions and native AI strategy. The matrix
now reviews 58 of 1309 candidate identities; no whole card or deck is certified.

Rules recordings use schema 27. **413 Rust tests and 138 Python tests pass**, with
strict all-target/all-feature Clippy and formatting. The bounded schema audit
preserves all 161 prior complete trajectories and the three-game featured match
across 1,830 frames. The combined shared set is 169 scenarios: 163 exact native
projections and six unchanged terminal-cleanup differences. Twenty-eight new
diagnostic frames verify, including both players' public reveal observations.
Evidence is indexed in `artifacts/thoughtseize-evidence.json`.

Discard triggers/replacements, targeting restrictions, continuous type changes,
policy strategy/retained hand knowledge, manual-client and full M1–M7 qualification
remain open.

## Previous checkpoint — mana abilities, Lotus Petal and Ancient Tomb

A shared mana module now validates and executes immediate production from supported
permanents. Definitions specify colors, amount, tap/sacrifice costs and controller
damage. Basic and typed lands use this same interface. Lotus Petal supplies one
chosen color and sacrifices itself; Ancient Tomb supplies two colorless mana and
deals two damage to its current controller. Mana abilities do not create stack
objects or grant an intervening response. Costs and production roll back together
on invalid choices or capacity errors.

Both priority actions and a resolving payment request use this module. State-based
actions run at the existing priority boundary, so lethal Tomb damage during Daze's
payment remains pending until resolution finishes. Prompts expose production,
sacrifice and damage to the shared policy and human form. The policy avoids lethal
mana sources and prefers reusable sources when available. The legacy `TapLand`
action name now accepts supported nonland mana sources as well.

Eight shared scenarios match pinned XMage and Forge: all five Petal colors,
Tomb production/damage, casting and sacrificing Petal to fund Bolt, and Tomb paying
for Orb. The native observations include exact six-slot mana pools at activation
and spending prefixes. Rust additionally tests payment-resolution timing, loss,
controller versus owner, rollback, policy funding and prompt-metadata tampering.
The two original XMage Harvest Mage tests pass, but their replacement effects remain
untranslated. Casting/activation payment windows, mana restrictions/replacements,
damage prevention/source triggers, continuous effects and full policy/manual-client
qualification remain open. No complete card/deck or M1–M7 gate is certified.

Rules recordings use schema 26. Ordinary one-mana land prompt defaults retain their
previous serialized shape. `tools/verify_mana_upgrade.py` preserves all 153 prior
complete trajectories and the featured three-game match across 1,830 frames, using
explicitly checked version/source/definition headers. The combined shared set is
161 scenarios, with 155 exact selected native projections and six unchanged
terminal-cleanup differences. Sixteen new diagnostic frames verify. Historical
schema-25 evidence is retained. **403 Rust tests and 135 Python tests pass**, with
strict all-target/all-feature Clippy and formatting. Current evidence is indexed
in `artifacts/mana-evidence.json`.

## Previous checkpoint — ordinary enchantments and mana-value cast triggers

Up the Beanstalk now uses an ordinary enchantment definition with entry and cast
triggers. Printed fixed-symbol mana costs supply the shared mana-value calculation;
alternative and additional payments do not change it. The cast event captures
matching battlefield sources and their current controllers after costs are paid.
Existing trigger ordering, draw resolution, source lifetime and sorcery timing
apply through the same engine and policy interfaces as other permanents.

Eight shared scenarios match both pinned native engines: entry normally and under
Orb/Thrull, paid and alternate Force of Will, two Beanstalk sources, an opponent's
cast and below-threshold Force of Negation. Rust tests cover cost boundaries,
creature/noncreature casts, colorless/wide sums, invalid-payment/target atomicity,
replicate copies, queued draws after source removal or a countered triggering
spell, ordinary-enchantment policy funding, and deterministic/tamper-checked replay.

The two original Forge Wurm/Beanstalk priority tests pass. Their search/replacement
chains, untap casting and repeated cleanup priority remain untranslated. The Forge
AI scenario for playing Beanstalk before a large creature is inventoried but not
run or implemented. Variable, hybrid, Phyrexian and split-card costs, broader casting
zones, cast copies and continuous ability changes remain unfinished. No complete
card/deck or M1–M7 gate is certified.

Recordings use schema 25. The bounded audit in `tools/verify_beanstalk_upgrade.py`
re-executes all 145 prior scenarios and preserves their complete trajectories; the
featured three-game match retains every decision/checkpoint across 1,830 frames.
The combined shared set is 153 scenarios, with 147 exact selected native projections
and the same six terminal-cleanup differences. Sixteen new diagnostic frames verify.
Historical schema-24 evidence remains preserved. **395 Rust tests and 132 Python
tests pass**, with strict all-target/all-feature Clippy and formatting. Current
verification evidence is indexed in `artifacts/beanstalk-evidence.json`.

## Previous checkpoint — entry watchers and simultaneous token creation

The entry-event module now detects per-permanent triggers on other battlefield
creatures, with type, controller and "another" filters. All newcomers exist before
detection. A newcomer can therefore observe other members of its simultaneous
entry batch, and a newcomer suppressor applies across the batch regardless of
input order. Suppression tests the entering permanent's type, rather than the
watcher's type. Queued triggers retain their original controller and survive the
source leaving after detection. Existing APNAP and controller ordering prompts
remain the decision interface.

Essence Warden, present in the selected pool, exercises the new watcher and life
gain instructions. Raise the Alarm and its Soldier tokens are explicitly out-of-pool
development fixtures retained from the original Soul Warden test. They exercise
one simultaneous two-token event, producing two separately orderable Warden
triggers. They do not expand or redefine the release pool.

Eleven shared scenarios pass in both native engines and match Rust: own/opponent
entry, no self-trigger, source death before/after detection, Orb/Thrull suppression,
an entering Thrull, simultaneous token entries and APNAP stack controller order.
The original XMage Soul Warden and Torpor Orb suites pass separately. Rust tests
also cover newcomers observing the full batch, suppression independent of input
order, current controller versus owner, event-type filtering and transactional
life overflow. Rules recordings use schema 24; the previous schema-23 evidence is
preserved. `tools/verify_entry_upgrade.py` compares complete prior trajectories
using explicitly checked version/source/definition headers.

Watcher definitions currently live on creatures/tokens and trigger once for each
matching permanent. "One or more" granularity, intervening-if conditions, watcher
definitions on other permanent types, replacements and continuous ability/type
changes remain unfinished. No complete card/deck or M1–M7 gate is certified.

**386 Rust tests and 129 Python tests pass**, with strict all-target/all-feature
Clippy and formatting. The schema-24 audit re-executes all 134 prior scenarios,
verifies their diagnostic replay frames and preserves every complete trajectory.
The featured three-game match also retains all decisions/checkpoints across 1,830
frames. With the eleven new cases, the checked shared set is 145 scenarios with
139 exact selected native projections and the same six terminal-cleanup differences.
New entry/final diagnostic frames verify as well. Evidence is indexed in
`artifacts/entry-evidence.json`. Original schema-23 evidence remains untouched.

## Previous checkpoint — creature flash and Doorkeeper Thrull

Doorkeeper Thrull now has a development definition backed by shared creature flash
timing and entry-trigger suppression. Priority candidates and cast validation use
the same cost/timing gate; the controlled bot can fund and cast a flash creature
on the opponent's turn. Creature static abilities participate in entry suppression
after the newcomer exists. Artifacts can carry entry instructions, allowing real
draw-trigger regression tests rather than vacuous suppression checks.

Seven new shared scenarios match both pinned native engines: either controller's
creature entry, suppression removed before/after entry, enchantment entry unaffected,
and flashing Thrull before entry or after Drake's trigger is already created. The
adapters execute original engine rules; Forge also checks native cast legality.
The original XMage Torpor Orb suite passes. Synthetic Rust coverage distinguishes
artifact/creature/enchantment/land entries, suppressor zones and controllers, token
self-entry, normal/flash timing, payment, pending decisions and summoning sickness.

Rules recordings use schema 23. The desktop loader shares the rules library's
version constant. Schema-22 recordings stay preserved and are rejected by the new
build; `tools/verify_flash_upgrade.py` independently generates and verifies fresh
records, then compares complete trajectories with explicitly bounded header changes.
The original release gates remain open. General entry watchers, simultaneous entry
batches, granted/removed abilities, non-hand casting and full card/deck qualification
remain unfinished. Artifact-entry suppression has synthetic Rust coverage; native
artifact-entry differential scenarios remain required.

Verification passes: 378 tests in the full Rust workspace suite, followed by all
four flash integration tests including one final added artifact-entry regression
(379 distinct Rust tests); 126 Python tests; strict all-target/all-feature Clippy;
and formatting. Fresh schema-23 execution preserves all 127 previous complete
scenario trajectories and the featured three-game match's decisions/checkpoints
across 1,830 replay frames. The existing six terminal-cleanup differences remain
unchanged. Together with the seven new native matches, the checked shared set is
134 scenarios with 128 exact selected projections. Final diagnostic desktop frames
also verify for all seven new recordings. Evidence is indexed in
`artifacts/flash-evidence.json`; this does not constitute new manual GUI acceptance.

## Previous checkpoint — authoritative-zone reference projection

The remaining discrepancies were checked against the pinned rules and native
source. The terminal cleanup differences do not justify changing live Rust rules.
One separate replicate discrepancy had a concrete projection error: XMage's exile
container retains a copied-card entry after its authoritative zone becomes STACK,
then OUTSIDE. The original adapter counted that entry as an exiled card.

A versioned XMage adapter now includes exile entries only when the native zone map
says EXILED. It logs all raw entries and fails on unexpected stale entries. It does
not deduplicate names or exclude all copies. The physical exiled original remains
counted. All eight original-engine executions pass and all eight complete selected
projections match Rust and the unchanged Forge evidence. Only the two affected
exile lists change. Original adapters, receipts, comparisons and diagnosis remain
unchanged and hash-verifiable. See
`artifacts/differential/replicate-zone-resolution.json` for the rules/source/runtime
chain, and [the scenario contract](SCENARIOS.md#consign-to-memory-and-targeted-replicate-schema-21).

Four added Python regressions verify the new receipt chain, retained raw UUID/zone
entries, exact field changes and rejection of missing real cards, extra stale
copies and changed targets. **123 Python tests pass**. The prior **371 Rust tests**
remain evidence for identical runtime sources; this slice changes development
adapters and verification tooling only. No Rust rules, card implementations,
policies, runner, client or dependency lockfile changed.

The broader audit re-executes and replays all 127 Rust scenarios with this
projection explicitly selected: 121 exact native projections and six retained
terminal-cleanup discrepancies. It also verifies the complete three-game featured
match and all 1,830 replay frames. The eight XMage replicate executions are fresh;
other native results remain source-bound retained evidence. No post-game fields
are ignored or rewritten.
Evidence is indexed in `artifacts/replicate-zones-evidence.json`. This correction
does not repair upstream exile-container bookkeeping, qualify other effects that
query that container, certify a complete card/deck, or complete any M1–M7 gate.

## Previous checkpoint — text-deck admission and match selection

`mtg-play` without arguments now opens a native selection screen. It accepts both
text deck files, a play-admission catalog, an optional bot sideboard plan, human
seat and seed. Loading happens off the UI thread. The existing parser and strict
catalog/engine admission reject syntax errors, unknown or unqualified cards,
unverified/illegal Legacy legality, excessive copies, invalid pools and missing
runtime definitions. Each bot sideboard rule is checked against the registered
pool before play. A separate explicitly labeled mode loads development fixtures.

Review shows loaded lists, sizes, seat, seed and file hashes. Start consumes the
owned reviewed snapshot; it never rereads mutable source files. Editing a field
invalidates readiness. The session worker repeats strict admission against the
same owned catalog. Returning to selection waits for the prior worker to stop.
The finished-match screen now labels final decks and shows a visible filename
field with a path hint.

**371 Rust tests and 119 Python tests pass**, with formatting and strict Clippy
across all targets/features. Four new input/worker tests and three native UI tests
pass. They exercise strict
rejection and successful admission with synthetic test catalogs, unchanged reviewed
contents after source-file edits, both seats, invalid bot plans, explicit fixture
mode, review invalidation and session return. No production support flags or
qualification evidence were changed. The actual X11/WGPU startup and live opening
viewports were captured in a private display and inspected along with wide/narrow
review and rejection screens. Current evidence is indexed in
`artifacts/import-client-evidence.json`. The existing two-game complete UI match
still exports byte-for-byte identical recording content and independently verifies
and loads in the diagnostic replay client. Core, cards, policy, runner, replay
rules and the dependency lockfile remain unchanged.

No qualified release play catalog is shipped. The archived Oracle metadata has a
different schema and is explicitly rejected as an admission catalog. The screen
connects the strict import path, but does not establish M1/M4 card qualification or
full-roster acceptance. Reviewed catalog hashes are not a persisted qualification
certificate in match recordings. Full featured/manual acceptance, interruption
robustness, card rules display, accessibility/Wayland acceptance, polish and
packaging remain required. All M1–M7 completion gates remain open.

## Previous checkpoint — native human/bot development client

`mtg-play` now connects the native board to the shared incremental match controller.
A worker owns the session and compiled bot; bounded commands and coalesced snapshots
keep engine work off the UI thread. Human controls cover the current typed prompts:
opening choices, targets, mana/alternative payments, resolution choices, combat,
triggers and sideboarding. Revisions reject stale input. Explicit private inspection
stays separate from bot observations. Cancellation is cooperative between engine
steps; an external interactive watchdog remains unfinished.

Completed matches can be saved without overwriting an existing file. The worker
verifies the full recording before atomic publication, and the replay viewer can
open that saved recording. This CLI requires explicit `--development` admission;
validated deck import/selection and full roster qualification are still open.
See [the live client guide](LIVE_CLIENT.md) for commands, controls and limitations.

**364 Rust tests and 119 Python tests pass**, with formatting and strict Clippy
across all targets/features. Seven new tests cover the worker, complete UI match
flow, inspection/cancellation and advanced decision forms. The automated UI match
completed two games through 606 accessibility-driven choices, including three
creature casts, 15 combat-damage choices, a mulligan and a sideboard exchange.
Its exported recording independently passes the runner verifier and loads game 2
in the diagnostic replay client. Separate UI tests validate Force of Will and
Pyrokinesis alternative costs, divided damage, Consign replicate payment, surveil
and ordered Ponder choices against actual engine actions.

The real X11/WGPU native viewport also rendered the live opening-hand prompt in a
private Xvfb display. Native, wide/narrow, payment and finished-match captures were
visually inspected. This establishes automated interaction and native rendering;
it is not a complete manual acceptance run or runtime Wayland qualification.
Evidence is pinned in `artifacts/live-client-evidence.json`.

Only desktop runtime sources and its package manifest changed in this slice.
Core rules, cards, policies, runner/session, replay rules, workspace manifest and
lockfile are unchanged. The prior 127-scenario/native comparison evidence in
`artifacts/session-evidence.json` remains evidence for those identical engine and
runner sources: 120 exact projections and seven diagnosed unresolved differences.
No new native differential execution or performance claim is made here.

All M1–M7 gates remain open. Remaining M6 work includes validated import/selection,
complete featured/manual matches, interruption robustness, readable card rules,
polish, accessibility/Wayland acceptance and Linux packaging. No complete deck is
certified playable.

## Previous checkpoint — shared incremental human/bot match controller

`mtg_runner::session::Session` now hosts human and bot seats through the same
engine, policy routing and match rules. Headless development matches use this
controller too. Actor-specific owned frames expose the current prompt; read-only
staged queries obtain source/mode/target/payment choices. Typed human responses
carry a revision number, rejecting stale clicks, wrong actors and illegal actions
without changing state. `advance()` handles one bot decision or game transition
and waits at a human choice. Deterministic limits and bot/verification failures
latch a technical error and publish no completed match recording.

Opening choices, mulligans, private resolution decisions, combat and between-game
sideboarding pass through the existing engine interfaces. A shared game log now
serves standalone self-play and live matches. It exports consumed randomness,
re-executes every accepted choice and checks all observed checkpoints before a
completed game can affect the match score. Human-seat recordings have explicit
human/bot provenance. The separate inspector never feeds bot decisions. Strict
catalog admission remains available through `Session::new`; development fixtures
use the explicitly named development constructor.

**357 Rust tests and 119 Python tests pass**, with formatting and strict Clippy
across all targets/features. Four new controller tests exercise both human seats,
complete matches, staged queries, inspection independence, invalid/stale responses,
production admission and latched technical limits. The controlled three-game
matches submit 600 and 601 human responses, including four and eight mulligans.
The featured three-game match submits 901 responses, three mulligans and 106 staged
queries, with identical resulting bytes when inspection is enabled or disabled.
These are automated submissions of recorded legal choices through the human
interface, not a manual native UI acceptance run.

Archived-versus-current runner comparisons preserve complete standalone featured
and combat game bytes. Controlled and featured complete match trajectories agree
after excluding only `match_source_hash`. All 127 shared scenarios also re-execute
and replay successfully; their 120 exact native projections and seven diagnosed
differences are unchanged. All four saved human-interface matches pass independent
CLI verification, and the replay client loads their between-game/game timelines.
Evidence, command logs, recordings, source hashes and executable archives are
indexed in `artifacts/session-evidence.json`.

Core rules, cards, policy implementation, the dependency lockfile and rules
fingerprint `b29632dfd627add802a84cd006c7d819b48c716a60ef53c235621fe0b6438418`
are unchanged. The match-source fingerprint is now
`4a0bed36cf31eec6d29a2e677a0c46fc68ee673231adfe7eeb98b9ddc6c93ceb`.
Earlier same-engine standalone game recordings remain valid; earlier match
recordings fail the explicit match compatibility check. Their original files and
executables remain archived. No new throughput or whole-campaign equivalence
claim is made for this runner.

At this checkpoint the native application was a replay viewer. The worker/channel
host and live human controls are now connected as described above; validated deck
import/selection, complete manual matches, polish and packaging remain required for M6. Full roster qualification,
generalist policies and the other M1–M7 gates remain open; no deck is certified.
See [incremental sessions](MATCHES.md#incremental-live-sessions) for the interface
and its limits.

## Previous checkpoint — native visual replay viewer

The optional `mtg-replay-viewer` now displays verified game and complete match
recordings in a native Linux window. It provides a readable board, life/mana,
controller-correct battlefields, hidden opposing hands, public graveyard/exile,
stack, card state, match score and recorded decision context. Controls include
stepping, playback, keyboard shortcuts, timeline seeking and game selection.
Files load and verify asynchronously; invalid or incompatible files report an
error while preserving the previous verified replay. Private inspection is
explicit, clears selected private cards when disabled, and never changes policy
observations. Construction resets inherited inspection state to the visible
checkbox's safe default.

The board/interaction spike retains **eframe/egui 0.37.0** as the presentation
toolkit. The same UI code runs in accessibility-driven input tests and the native
viewport. The `gui` feature remains optional; core rules and headless policy code
have no toolkit dependency. At narrow widths the details pane moves below the
board and selected zones/cards scroll into view; the exact layout breakpoint is
covered. `cargo run -p mtg-desktop` keeps its diagnostic JSON behavior; the viewer
is selected explicitly with `--features gui --bin mtg-replay-viewer`.

**353 Rust tests and 119 Python tests pass**, with formatting and strict Clippy
across all targets/features. After the final GUI edge-case fixes, all 12 desktop
tests were rerun successfully. Four GUI tests exercise controls, perspective and
private-card visibility, timeline/game seeking, file loading and invalid inputs,
card/zone inspection, featured stack/board states and narrow layouts. Rendered
captures were inspected. A real X11/WGPU viewport also rendered and closed
successfully on a private Xvfb display. Wayland support compiles but its runtime,
screen-reader acceptance, full desktop interaction and packaging remain unverified.

`artifacts/gui-evidence.json` pins sources, executable archives, check logs,
rendered images and native smoke evidence. The fresh replay audit again verifies
all **127 shared scenarios** and a **three-game, 1,830-frame featured match**.
The 120 exact native projections and seven previously diagnosed differences are
unchanged. Full featured-match trajectories agree with the previous checkpoint
after excluding only the top-level and embedded-game engine fingerprints.

Rules/cards/policy implementation and turn-definition hashes are unchanged.
GUI dependencies update `Cargo.lock`, advancing the existing rules fingerprint to
`b29632dfd627add802a84cd006c7d819b48c716a60ef53c235621fe0b6438418`.
Old recordings and their evidence remain preserved; incompatible recordings are
rejected. Prior performance and worker-campaign results remain tied to their older
builds, with no new timing or campaign-equivalence claim.

This completes the visual replay spike, not M6. Live human choices (including
payment/targets, mulligans and sideboarding), validated deck import/selection,
complete human matches, Oracle-text inspection, polish and Linux packaging remain.
The full all-variants card/mechanic roster, independent qualification, generalist
policies and release performance gates also remain unfinished. All M1–M7 gates
remain open; no complete deck is certified playable.

## Previous checkpoint — verified game and match replay presentation

`mtg-desktop` now loads real rules games and complete development matches through
their deterministic verifiers. Its read-only timeline includes opening choices,
every game checkpoint, starter/sideboard decisions, score changes and final match
state. It supports bounded seeking, forward/backward navigation and player
perspectives. Normal frames expose only the selected actor's observation and
prompt; another player's raw private decision payload is withheld. A separate
explicit inspector exposes privileged recorded data. Inspector and perspective
changes preserve actor observations and the compiled policy's choices.

The `mtg-desktop RECORDING.json` command exercises this interface as JSON output.
It is a diagnostic client, not the graphical application. Toolkit selection,
readable visual board/stack/zones, live human decisions, deck selection and Linux
packaging remain unfinished. See
[replay presentation](SCENARIOS.md#verified-replay-presentation) for the interface,
commands, privacy rules and compatibility behavior.

**349 Rust tests and 119 Python tests pass**, with formatting and strict workspace
Clippy. Eight new tests cover complete navigation, private library choices,
policy-observation independence, tampered/incompatible inputs, all 127 shared
scenarios, controlled and featured complete matches, and the diagnostic executable.
`artifacts/desktop-replay/verification.json` re-executes the 127 archived scenarios,
checks current native receipt chains and projections, and verifies rendered actor
views. All recording fields match the prior build except the explicitly excluded
top-level engine fingerprint. The 120 exact native projections and seven diagnosed
differences are unchanged. A fresh featured match has three games and 1,830 timeline
frames; its complete trajectory also agrees with the prior match after excluding
only top-level and embedded-game engine fingerprints.

No rules, cards or policy implementation changed. Adding the desktop's card/runner
dependencies changes `Cargo.lock`, which is part of the existing engine fingerprint
contract. Old recordings are preserved and correctly rejected by the new build.
Prior worker and timing indexes remain evidence for their recorded older builds;
no refreshed performance or full campaign claim is made here. The new evidence
and build-change audit are indexed in `artifacts/desktop-evidence.json`.

Current rules fingerprint:
`d278133c94007af6ee70085dd1a1e5d8c7cd95830855897e18109cdb6d558403`.
Current runner executable:
`e2da74ec448cdb66f209b3efbf66d11bee9c2dcb2771d1576f1f671bc86739a8`.
Current diagnostic desktop executable:
`e2ecdf81b7bdbc31fb2819878423cdbaafd37b3e24be98ff856751bf9f63a3a0`.
Turn definitions remain `2001e3e6e650e9ea33c398a758ed0d5487b5f7256a3148d326256753d761c66b`.
All M1–M7 acceptance gates remain open.

## Previous checkpoint — policy routing and warm performance diagnostics

The runner now exposes `choose_decision` separately from applying an action.
`policy_step` uses that same selection path and then calls `Game::act`. Complete
main-deck and post-board regression games verify that selection leaves game state
unchanged and preserves decisions, work budgets, random outcomes and snapshots.
Core rules, definition fingerprints and replay schema 22 are unchanged.

Both pinned reference engines completed three discarded warmups and five measured
runs of all **127 shared scenarios across 23 families**. A release Rust profiler
measures the same scripted cases and two seeded featured-deck games, separating
policy selection, engine actions, observation hashes, replay construction,
encoding/decoding and replay verification. Every iteration checks its canonical
correctness baseline. The seven known cross-engine differences remain recorded.
The measurement boundaries differ between engines, so these results establish no
Java/Rust speedup or numerical release gate. See [PERFORMANCE.md](PERFORMANCE.md)
and `artifacts/performance/warm-all/audit.json` for methodology and raw evidence.

**341 Rust tests and 119 Python tests pass**, along with formatting and strict
workspace Clippy. All 127 scripted recordings were re-executed and verified.
Sixteen main-deck games, four controlled matches and eight featured registered-75
matches repeat and replay successfully with the current runner. Their complete
canonical bytes are identical to the archived previous executable checkpoint,
without normalization or excluded fields; `artifacts/profile-regression.json`
records that comparison. Fresh single-game and controlled-match worker campaigns
also preserve complete bytes and committed receipts across worker counts and
cancellation/recovery. Their directories are `artifacts/gauntlet-profile-games`
and `artifacts/gauntlet-profile-matches`.

The featured registered-75 campaign also completes all eight matches and 20 games
with identical whole recordings across standalone trials, one worker, two workers
and cancellation/resume with three workers. One committed receipt is preserved;
all eight completed receipts verify on a subsequent resume without new games.
The current evidence is `artifacts/gauntlet-profile-featured-matches/equivalence.json`
and `artifacts/featured-match-evidence.json`. No campaign reports technical failures.

Current runner executable:
`2eae977695cacc6ec351bae3cce104f3e540333bf586cdb997286def5019e2c5`.
Logs are `artifacts/profile-{rust-tests,python-tests,clippy,format,evidence-audit}.log`.
Earlier runtime indexes are preserved under
`artifacts/checkpoint-archives/5617b66efb43829ca87136f5b19436e1121cf269fe193805e48ff821a828b8a1`.
Representative full-roster game/match measurements, comparable reference timing
boundaries, process memory, durable output costs and all M1–M7 gates remain open.

## Previous checkpoint — cross-source corpus event reconciliation

The corpus now reconciles exact original-event links from archived primary
widgets and MTGTop8's labeled source fields. Sixteen shared paper events have
consistent dates and archived platform evidence, covering 967 primary lists.
Six additional shared links retain conflicting dates and are not merged. Deck
Scout remains unlinked; player/date or deck similarity cannot supply an event ID.

Matching event, casefolded player and complete Oracle-normalized main/sideboard
merge 110 cross-publisher pairs. The union has **4,641 submission groups**, while
preserving **all 4,778 source observations and all 2,577 variants**. Original
publisher/event/player/platform fields remain on each observation. Taxonomy label
reports now preserve those publishers when a submission has a shared event ID.
Unverified primary-list platforms fall from 1,147 to 180. One linked player's
differing sideboards remain separate variants in an explicit review queue.

The reconciliation rechecks all primary widget/roster evidence, archive hashes and
MTGTop8's original index date/platform fields. Consumers rebuild it before accepting
aliases; modified or stale evidence fails closed. Seven new regressions cover
ambiguity, conflicts, corrupted archives, forged aliases, distinct decklists and
publisher provenance. The full Python suite passes **116 tests**. Engine code and
the runner binary are unchanged from the 340-Rust-test featured-match checkpoint.
See [CORPUS.md](CORPUS.md) and
`artifacts/corpus-event-reconciliation/audit.json` for the conservation audit and
archived prior inventories. Corpus availability at the original capture, historical
legality, unresolved events, source anomalies, semantic dependencies and complete
mechanic qualification still prevent an M1 gate or a release-scope freeze.

## Previous checkpoint — complete featured Izzet development matches

The exact featured 60+15 registration now runs complete first-to-two-wins matches
with an observed-card sideboard plan. After seeing an opposing Channeler, Cutter
or Talent, the plan exchanges nine cards for blasts, removal, Consign to Memory
and Gilded Drake. Both players choose to play first when given the choice. The
plan is fixed integration coverage, not a claim of competitive strength.

Eight matches (seeds 1–4, both initial choosers) contain **20 games, 11,716 game
decisions and 44 match decisions**. All eight repeat byte-identically and pass
complete match replay verification. Of 24 sideboard submissions, 22 make the
nine-card exchange. Two keep the registered main deck because the acting player
has not publicly observed any configured trigger card. Post-board games cast
Pyroblast eight times, Hydroblast six, Abrade six, Unholy Heat 18, Consign to Memory
16 and Gilded Drake eight. Unholy Heat was already present as one main-deck copy;
these counts establish exercised behavior, not attribution to a particular copy.

Whole match recordings agree byte-for-byte across standalone repetitions, one
persistent worker, two workers, and a cancelled campaign resumed with three
workers. One committed match receipt survives cancellation unchanged. Resuming
an already complete campaign verifies all eight receipts without new games.
The campaigns report no technical failures. Evidence is in
`artifacts/featured-matches/manifest.json` and
`artifacts/gauntlet-featured-matches/equivalence.json`; reproduction commands and
the exact exchange are documented in [MATCHES.md](MATCHES.md).

**340 Rust tests and 109 Python tests pass**, with formatting and strict workspace
Clippy. A new full-match regression verifies exact registration, public evidence
for the plan, private first sideboard submissions, conserved 60/15 partitions and
issued game requests. Four evidence tests reject missing/duplicate pairs, invalid
seeds, altered sideboard inputs, forged exchange summaries, corrupt recordings,
stale binaries and technical failures carrying results. Logs are
`artifacts/featured-match-{rust-tests,python-tests,clippy,campaign-audit}.log`.

The engine, definitions and runner executable retain the schema-22 hashes below.
The prior 127-scenario differential audit remains applicable to those unchanged
sources. This adds complete featured match integration; it does not complete
individual-card interaction qualification, independent match-oracle validation,
the remaining Legacy roster, human presentation or any full M1–M7 gate.

## Previous checkpoint — Karakas and the legend rule, schema 22

Karakas now has its white mana ability and a separate tap-only ability returning
any targeted legendary creature to its owner's hand. Its source stays on the
battlefield when activated. Removing the source, losing the target or countering
the ability follows ordinary stack rules. Wasteland uses the same land-ability
implementation with a tap-and-sacrifice cost.

Printed legendary status is stored separately from mechanical definitions and
included in the content fingerprint. The state-based-action loop now pauses for
explicit `KeepLegend` choices, grouped by controller and name in APNAP order.
Earlier choices are visible in later prompts, and all choices complete before
any affected permanent moves. Keeping a creature for the legend rule does not
save it from simultaneous lethal damage. Indestructible does not prevent the
legend-rule move. Waiting entry triggers remain off the stack until these choices
finish; no choice interrupts a resolving instruction sequence. Continuous name,
type and supertype changes and permanent-copy rules remain unfinished.

Schema 22 records legend choices and actual targeted land-activation prompts;
verification rejects changed candidates and incompatible definition metadata.
The development policy selects an untapped legend when available and uses
Karakas against legal opposing creatures. Defensive bounce and complete sideboard
strategy remain unimplemented. Isamaru, Hound of Konda is an explicitly documented
vanilla legendary reference fixture from the original XMage legend-rule test;
it does not change the selected Legacy corpus.

Verification: **339 Rust tests and 105 Python tests pass**, with formatting and
strict workspace Clippy. Eight card tests, seven core tests and three runner tests
cover the implementation. Both pinned original engines execute all ten Karakas/
legend scenarios without failures or skips. All ten projections match exactly,
including actual land-activation targets, mana, legend candidates, older/newer
selected identities, pre-choice state, after-activation state and final state.
Shared evidence is indexed in `artifacts/karakas-replays/manifest.json`.
The original
XMage AbilityPickerTest and LegendRuleTest suites passed seven cases with no
failures or skips. Their source, log and XML receipts are pinned in
`artifacts/reference-tests/xmage-karakas-baseline-result.json`. Sharkey's activation
restrictions and unrelated ability-picker cases retain explicit pending review.
The ledger now contains 108 XMage cases (99 passed, nine skipped) and 138 Forge cases.
There are 52 controlled mechanic reviews; none is whole-card certification.

All names in the featured 60+15 list now have development definitions, and the
match fixture admission test accepts that registered list. Strict catalog-based
release admission and full deck qualification remain separate and unfinished.
The source-bound audit in `artifacts/differential/evidence-audit.json` re-executes
and verifies all **127 scenarios across 23 families**, with 120 exact three-engine
matches and 18 replay manifests. Six terminal-cleanup differences and the XMage
Consign stale exile-container discrepancy remain explicitly diagnosed.

All 16 featured main-deck games repeat and replay with 9,204 decisions. Four
controlled matches contain ten games and 4,040 game decisions (4,062 including
match choices). Eight game jobs and four match jobs are byte-identical across
one worker, two workers, cancelled campaigns resumed with three workers, and
independent standalone runs. Two game receipts and one match receipt survived
cancellation unchanged. See `artifacts/gauntlet-karakas-{games,matches}`.
Compared with schema 21, all remaining decisions, observations, state hashes,
random outcomes and results match after excluding version/content fingerprints
and newly recorded activation prompts. Current re-execution verifies those full
prompts independently; `artifacts/karakas-regression-projections.json` records
the exact comparison limits.

At this checkpoint, broader card interactions, complete featured matches with
meaningful sideboard plans, full deck qualification, corpus-wide support and the
remaining M1–M7 requirements were unfinished. The featured-match integration
above advances that work. Earlier executable-bound evidence is retained
in checkpoint archives and its original campaign directories.

Rules source fingerprint at the Karakas/profile checkpoint: `c64a93e6b4dbe270e4cce71f4b559af6af9c613eb744cf9d85603746d97f2eda`.
Turn definitions: `2001e3e6e650e9ea33c398a758ed0d5487b5f7256a3148d326256753d761c66b`.
Karakas checkpoint runner executable: `5617b66efb43829ca87136f5b19436e1121cf269fe193805e48ff821a828b8a1`.
Logs: `artifacts/karakas-{rust-tests,python-tests,clippy,recordings,evidence-audit}.log`.

## Previous fully refreshed checkpoint — Consign to Memory, schema 21

Consign to Memory is now in the development definitions with its blue casting
cost and repeatable generic {1} replicate cost. The engine records paid counts,
queues an independently counterable trigger, retains the original casting
choices after the original leaves, and requests new targets for each copy.
Copies have distinct public identities, are not cast, and cease to exist outside
the stack. Only triggered abilities and colorless spells are legal Consign targets.

The new copy choices exposed and fixed an older resolution-model error: resolving
spells and abilities now remain on the stack through their final resolution step
(CR 608.2n). A Consign copy can target its currently resolving replicate trigger;
that target then disappears before the copy resolves. Daze's intermediate fixture
assertions now count the resolving Daze. Both original Daze adapters were rerun
against the updated input hashes; their two final projections still agree.

Verification for this checkpoint: **321 Rust tests and 102 Python tests pass**,
along with formatting and strict workspace Clippy. Eleven card tests, two core
tests and three runner tests exercise replicate, rollback, copy targets, policy
and replay. Actual targeted cast prompts are now recorded and checked during
replay, including each legal Consign target.

Both pinned engines execute all eight shared Consign scenarios without failures
or skips. Seven complete projections agree across all three engines; all eight
agree between Rust and Forge. In `consignOriginalGone`, XMage enumerates the copy
in its exile container even while that same copy's authoritative zone is STACK,
then OUTSIDE. The raw extra exile entry remains in the comparison. Source and
runtime evidence are pinned in
`artifacts/differential/replicate-exile-diagnosis.json`; upstream was not patched.
Cast/copy candidate sets, choices, paid counts and committed copy targets agree.
The shared replay manifest is `artifacts/replicate-replays/manifest.json`.

The full current-source audit re-executes and verifies **117 scenarios across 22
families**, audits 17 replay manifests, and confirms 110 exact three-engine
matches. Six previously diagnosed terminal-cleanup differences and the new XMage
exile-container discrepancy remain explicit. Original pinned XMage Replicate and
Isochron Scepter suites have 15 passes and one upstream-disabled AI case; all 16
retain pending Rust-translation dispositions. The baseline ledger contains 101
XMage cases (92 passed, nine skipped) and 138 Forge cases.

All 16 featured main-deck trials repeat and replay with 9,204 decisions. Four
controlled matches contain ten games and 4,040 game decisions. Eight game jobs and
four match jobs have identical full recordings across one worker, two workers,
cancellation/resume with three workers, and independent standalone runs. The
cancelled campaigns preserve two game receipts and one match receipt. Compared
with schema 20, decisions, results and remaining observations are unchanged after
checking/removing the restored resolving stack entry at 364 checkpoints and the
newly recorded cast prompts at 276 checkpoints. State hashes outside these
intentional resolving-stack changes agree exactly. See
`artifacts/replicate-regression-projections.json` for the precise comparison limits.

The source-bound audit is `artifacts/differential/evidence-audit.json`.
Engine source: `5d68edaae77d65dd3a2237c15e13e73020eda776a1ee3a9195d8328efa19a2f7`.
Turn definitions: `16b6c93872b0304b35517109de375303c0c6ad694b05d124afe1af91ff4148b5`.
Runner executable: `e313b3c57af7275de109d83986cd4c8ac21220778ab9d3258c21ecb6d443ac0a`.
Current campaigns are in `artifacts/gauntlet-replicate-{games,matches}`;
logs include `artifacts/replicate-{rust-tests,python-tests,clippy,evidence-audit}.log`.
Earlier executable-bound evidence is preserved in checkpoint archives and its
original campaign directories.

**Full qualification remains unfinished.** There are 51 controlled mechanic
reviews, with no whole-card certification. Karakas remains absent from the
featured-sideboard development definitions. Consign qualification remains pending.
Multiple/granted replicate instances, copying or casting card copies, nonmana
replicate costs, permanent copies and general continuous color effects remain
unsupported. The development policy uses already available mana for useful
counter copies; strategic mana planning for extra replicate payments remains open.

## Previous fully refreshed checkpoint — schema 20

- Pyrokinesis now supports its normal or red-card-exile cost, zero through four
  unique creature targets, fixed damage allocation and partial/all target loss.
  Nine card tests and three runner tests cover rules, policy, privacy and replay.
  Eleven shared scenarios match both pinned engines, including original amount/
  candidate requests and committed allocations. The inventory now contains 50
  controlled mechanic reviews. Seven upstream lifelink tests remain disabled and
  explicitly pending alongside seven passing baseline damage-trigger cases.
  Consign to Memory and Karakas remain absent from the featured sideboard's
  development definitions; full-card interactions and qualification remain open.

- Price of Progress now counts current nonbasic-land controllers at resolution,
  damages both players before loss checks, and permits simultaneous-loss draws.
  Six card tests, one core test and two runner tests cover rules, policy and replay;
  two additional synthetic entry-trigger tests fix counter-unless-pay resolution.
  Nine shared scenarios execute in both pinned engines: seven final projections
  match exactly, and two retain explained XMage terminal graveyard cleanup.
  All cast/pre-loss states, life totals and outcomes agree.

- Gilded Drake and Torpor Orb now cover optional entry targets, control exchange,
  sacrifice after a failed exchange, and creature-entry trigger suppression.
  Eleven shared scenarios match both pinned engines, with owner/controller and
  nonempty target-request comparisons. Four core, eight card and three runner
  tests cover identity, combat/readiness, token entry, policy and replay.
  An original XMage copied-Drake
  test remains disabled upstream and unimplemented here; whole-card qualification
  is still open.

- Abrade, Pyroblast and Hydroblast now use incremental mode/target/payment prompts
  and committed stack modes. Eleven shared scenarios agree with both pinned
  reference engines, including legal wrong-color blast targets and Abrade losing
  its target. Seven card tests and four runner tests cover atomicity, indestructible,
  tokens, cast triggers, policy budgets, privacy and replay. The mechanic inventory
  records these controlled entries; whole-card and full-sideboard validation
  remain open.

- Force of Negation now supports its opponent-turn blue-card alternate cost,
  normal payment, noncreature spell targets and counter-to-exile result. Five
  shared scenarios agree with both pinned reference engines; five card tests and
  three replay/policy tests cover cost timing, atomic rejection, ineligible targets
  and policy behavior.
  Whole-card validation and the other featured sideboard mechanics remain open.

- Untimed first-to-two-wins matches now support private sideboarding, loser/draw
  play-choice rules, registered-pool validation and seed-bound game replay.
  Four controlled creature matches (ten games, 4,040 decisions) replay and repeat
  byte-for-byte. Seven integration tests and two match unit tests cover legal
  outcomes, privacy, tampering and technical failures; two deck tests cover pool
  partitioning. The full featured Izzet sideboard is still rejected as unsupported.
  Corpus plans and reference-engine match qualification remain open. See
  [the match contract](MATCHES.md).

- The Rust runner now has persistent workers for both games and complete matches,
  paired seed/seat or initial-chooser jobs, an OS-held
  campaign lock, atomic completion receipts, cancellation and verified resume.
  Eight featured games have byte-identical recordings with one worker, two workers,
  cancellation/resume with three workers, and the independent seeded CLI. Five
  process tests cover corruption, watchdogs, supervisor death and interrupted
  publication. Six additional match process tests cover whole-match recovery,
  job/config binding, typed outcomes and replacement of the executable during
  resume. Four matches and all ten constituent games are byte-identical across
  worker counts, interrupted/resumed campaigns and repeated standalone runs.
  Full-roster support, strategy and qualification still prevent M5 completion.

- Eight Ponder/Brainstorm fixtures now execute through both original Java engines.
  Private choices, controlled shuffle outcomes and game results agree; five complete
  projections match, with three explained XMage post-loss cleanup differences kept
  in the report. Two integration tests verify replay, exact library order and atomic
  rejection of illegal private choices. No runtime engine change was needed.

- The exact featured 60-card Izzet mirror finishes across eight seeds and both
  starting seats. All 16 runs replay and reproduce byte-for-byte from their seeds.
  The 9,204 decisions exercise all 12 nonland card names, including Class levels,
  targeted returns, equip, prowess, mulligans and cantrip choices. A regression
  found and fixed premature sorcery mana generation during upkeep/opponent turns.
  These are development main-deck trials; M3 qualification remains under review.

- Stormchaser's Talent now has all three Class levels in controlled scenarios:
  entry Otter, a paid level 2 ability with a separately targeted graveyard-return
  trigger, and level 3 instant/sorcery token creation. Six shared scenarios agree
  with both reference engines. Five core, six card, one replay and one policy
  test were added. This covers controlled mechanics, not complete deck support.

- Cori-Steel Cutter now has controlled token creation, optional attachment, equip,
  prowess and per-player turn cast counts. Ten card tests, five core tests, six
  Rust replay fixtures and two self-play scenarios pass. All six Cutter cases
  also agree with XMage and Forge; full-deck certification is unchanged.

- Boomerang Basics and Flow State now run in controlled scenarios, with six
  Rust replay fixtures. Targeted sorcery timing, controller-at-resolution bounce,
  conditional draw, and private one/two-card selection are tested. All six
  comparisons agree with XMage and Forge; no complete Izzet deck is certified.
- Acquired 1,493 published MTGO lists from 55 Deck Scout events and 740 paper
  lists from 115 MTGTop8 events for October 16–November 14, 2026. Archived paper
  pages re-parse offline with matching deck identities and card counts.
- Acquired and offline-audited all 2,545 primary-source lists for the 20 exact
  selected archetype URLs. Every widget hash and roster identity matches; no
  membership mismatches. One published 57-card main deck remains flagged.
- Expanded union: 4,751 source submissions and 2,577 normalized variants, with no
  normalization failures or acquisition gaps. Cross-source duplicates are still
  retained until event/submission identity review. Full release scope is not frozen.
- Added provisional content-based taxonomy and a full unresolved-variant queue.
  All 20 featured lists match their intended signatures. Content classification
  never substitutes for verified primary-source membership.
- 1,319 published card names resolve to 1,309 Oracle identities plus 119 referenced
  identities. Historical legality and semantic dependency closure remain unverified.
- Original XMage LightningBoltTest: six tests passed; FirstStrikeTest and
  LifelinkInCombatTest: 22 tests passed. Original Forge
  GameSimulationTest and ManaCostBeingPaidTest: 125 tests passed. Both pinned
  engines also pass one hundred nine project-owned adapter cases, with no failures or skips.
  One hundred three complete Rust/reference projections agree. Six preserve explained
  terminal cleanup differences: last-life Force in Forge and three empty-library
  cantrip losses and two Price of Progress terminal states in XMage. Pre-loss states and outcomes agree for the cantrip and Price cases.
- The six damage scenarios agree across Rust, XMage and Forge on final life,
  hand, graveyard, battlefield/tapped status, creature stats/damage and stack size.
  Rust replay verification passes. This does not compare every intermediate legal
  decision or certify the full cards. Evidence is in artifacts/differential.
- Typed priority and casting prompts separate source/spell selection from targets
  and explicit payment. The development damage policy uses only actor observations,
  prompts and deterministic work budgets. Rules recordings include priority prompts.
- Verification: 305 Rust tests pass, including 256 generated vanilla combats;
  strict workspace Clippy passes. 98 Python tests pass (see `artifacts/python-tests.log`).

## M1 — primary-source acquisition audited; freeze unfinished

The original ranking, 20 featured lists and 301-name inventory remain unchanged
as provenance. They are not the full release pool. Source response hashes, fixed
corpus dates, Oracle bulk metadata, official November 6 rules text and reference
engine revisions are pinned. Source acquisition completeness does not establish
that every selected variant from the original ranking source has been reconciled.

Remaining: reviewed taxonomy and ranking-window reconciliation, event identity
review, historical legality, semantic reference closure, and the card/mechanic/test
matrix. Full-catalog metadata remains separate from playable implementations.

## M2 — limited shared harness works

Original Java test results, licenses, source inventories and initial dispositions
are retained under data/references and artifacts/reference-tests. Inventories cover
2,295 tracked XMage and 268 tracked Forge Java test-source files; these file counts
are not counts of applicable tests. Applicability and disabled cases need review.

The shared Java adapters consume 127 scenario inputs across 23 families. The comparison command
validates pinned revisions, adapter/input/output hashes, execution logs and JUnit
reports before running and verifying Rust. It rejects stale or incomplete evidence.
Remaining: broader intermediate decision/state comparisons and controlled randomness,
more applicable upstream cases, and warm equivalent-workload Java benchmarks.

## M3 — controlled scenarios, not a complete matchup

The core implements object identity and hidden-information filtering, priority,
explicit mana costs, stack resolution, player/creature damage, lethal/zero-toughness
state-based actions and graveyard-type-derived creature stats. Unsupported actions
fail. The original damage scenario flow still stops at the beginning-of-combat boundary.

A separate controlled `Turns` setup now continues through main phases, attack/block
choices, first-strike and regular damage, end/cleanup, untap and ordered library draws.
It uses the same authoritative Game and transaction validation. Creature casting,
one land per turn, summoning sickness, basic combat keywords, simultaneous damage
and lifelink, discard-to-seven and library-exhaustion loss are implemented for this
restricted slice. Damage-only creature fixtures cannot enter this flow.

The original `firstStrikeBoth` intent runs through all three engines with matching
final projections and verified Rust replay. Rust also checks its intermediate
creature damage and step assertions. Recording schema 22 binds opening/turn/combat/resolution/trigger/Class/copy/legend sources
and records opening, resolution, priority, targeted cast and turn-decision prompts.
Selected families compare original Java legal choices and intermediate states;
arbitrary interactions remain unqualified.

Opening hands and London mulligans now run through the authoritative Game with
explicit shuffle outcomes, private prompts, atomic redraws and bottom choices, and
the first-upkeep/draw-skip transition. The opening policy submits core actions;
Rust-only opening replay verifies. Original XMage LondonMulliganTest (7) and Forge
OpeningHandTest (13) pass; their cases are recorded separately from differential
evidence.

Resumable resolution now supports Brainstorm, Ponder and Stock Up in controlled
fixtures, with private library choices, explicit shuffles and failed-draw SBAs after
resolution. Counterspell validates stack targets and supports counter/counter
interactions. Rust replay verifies the Ponder scenario; the Counterspell/Lightning Bolt final projection agrees across all three engines.
Eight cantrip scenarios now compare private choices and controlled shuffle outcomes
against both engines; three XMage terminal-cleanup differences remain documented.

Pregame card abilities, triggers, replacement/prevention effects and full scoped
decks remain unfinished. No opening differential comparison is claimed yet.
The damage policy is a development policy for this slice, not the release bot.

## Controlled self-play continuation

A staged development policy now covers opening, land play, mana payment, targeted
and untargeted casting, creature casting, combat declarations/damage, cleanup and
private resolution choices. It accepts actor observations and engine prompts only.
The runner validates each action and enforces per-decision work and game decision
limits. Budget exhaustion returns an error rather than a fabricated game result.

`controlled-self-play` replaces a controlled fixture's script with policy choices,
then records and verifies the resulting game. Generated final assertions are labelled
as observed outcomes, not independent rules evidence. Tests cover 28 combat setups,
cantrips, opening-to-game-end repeatability, hidden opponent hands and atomic failure
when a casting decision exhausts its budget. A CLI smoke run of `firstStrikeBoth`
completed in 26 decisions and its replay verifies. This simple policy attacks with
all eligible creatures, uses fixed ordering and does not constitute the release bot.
No M3 gate or whole-card validation is claimed.

## M4–M7 — unfinished

No card has been promoted to validated whole-card support. Persistent game and match
workers now provide atomic receipts, cancellation and verified resume. Development
best-of-three play and sideboarding are integrated with whole-match jobs;
full-roster plans and qualification remain. Desktop has a zone-replay
presentation model, not a Linux GUI. No performance qualification or release claim
is made.

## Next work

1. Reconcile event identities, historical legality, ranking capture availability and
   remaining scope-matrix reviews using the completed primary corpus.
2. Expand shared scenarios and compare intermediate states and legal choices.
3. Expand reusable rules and scoped cards into a complete headless matchup;
   extend the connected development policy into the generalist strategy.
4. Expand scoped cards, generalist policy, workers, Linux client and benchmarks.

Earlier acquisition interruptions and superseded checkpoints are preserved in
[history](HISTORY.md). Current reproducible commands are in README.md and
[scenario contracts](SCENARIOS.md).

Primary collector session 91954 completed with exit 0. All 2,545 lists are in
`data/corpus/goldfish/inventory.json`; no collector restart is needed. Complete
archive audit: `artifacts/goldfish-audit.json`. The collector's original 57-card
source anomaly is retained. See [corpus workflow](CORPUS.md).

The complete offline primary-source audit re-parsed all 2,545 lists, checking
response hashes, roster identity/date/player/event, exact archetype membership,
retrieval timestamps and anomaly flags. The artifact binds the final inventory hash.
Counterspell comparison adds an eighth passing three-engine final projection.
Original XMage CounterspellTest adds four passing baseline cases with pending Rust
applicability/implementation dispositions.

The regenerated card work matrix covers 1,309 candidate Oracle identities and
119 referenced metadata identities. Taxonomy assigns 2,046 variants selected,
198 excluded and 333 needing review; content classifications remain provisional
except exact primary roster/deck memberships. There are 1,147 primary lists whose
paper/MTGO platform needs verification. Original-capture availability, duplicate
events/submissions, the short published main deck, historical legality, semantic
closure and mechanic/test review still block scope freeze.

The typed-land build is restored and verified. Controlled original dual-land
fixtures expose legal intrinsic mana colors through `mana_prompt` and `TapLand`;
new tests exercise all twenty color choices and cantrip payment. Generalist mana
planning, fetchlands and full scoped-card validation remain unfinished.

Controlled self-play now routes mana source selection through an actor-visible
color prompt for both basic lands and duals. A deterministic own-hand cost
heuristic chooses missing colors. Repeated blue-dual/cantrip games verify replay;
a budget failure before activation leaves the game unchanged. These are controlled
fixture games; real scoped-deck support remains incomplete.


Primary scope and initial mechanic review are saved in
[the acquisition checkpoint](CORPUS_CHECKPOINT_2026_11_15.md). Exact primary
memberships cover 1,709 variants and 756 Oracle identities; the broader candidate
matrix remains intact. Twenty-one reviewed mechanic/test entries explicitly preserve
missing interactions and do not certify whole-card support.

The old native implementation session is paused after a confirmed handoff. It had
continued autonomous goal turns while its T3 thread displayed failed, producing
concurrent edits in this checkout. Continue exclusively from the replacement
thread; do not restart the old goal alongside it.


Fetchland activation now pays tap/life/sacrifice costs and creates an independent
ability identity on the stack. All ten original fetchlands search either printed
basic land type, including typed duals, through a private resolution prompt. Choosing
nothing is legal; shuffling still occurs using explicit random outcomes. The game
rejects stale sources and wrong-type choices atomically, and loses at zero life
before the ability can resolve. A fetched land does not consume a land play.
Counterspell rejects ability targets; controlled Stifle handles activated abilities
without refunding costs or creating a phantom card in the graveyard.

Recording schema 7 records fetch candidates and private search choices; the new
fetch fixture and autonomous fetch-to-cantrip game verify on replay. All 92 Rust
tests and strict Clippy pass; eight existing three-engine comparisons were refreshed.
Original XMage SearchShuffleTest passed one baseline case, with its search-prohibition
and shuffle-trigger interactions explicitly pending in Rust. Triggered abilities, search restrictions, entry effects and replacement effects
remain unfinished; the fetchland/Stifle comparisons below cover selected checkpoints. No whole-card support certification changed.


Three fetch-family cases now agree across Rust, XMage and Forge: fetching Tundra,
failing to find despite eligible cards, and Stifle countering the fetch ability.
Both the after-activation public state (paid life, sacrificed source, pending stack)
and final public state/library sizes agree. Eleven total cross-engine cases pass.
Java library order and shuffle outcomes, full intermediate decision sets and
whole-card validation remain outside this evidence. The adapters validate exact
fixture hashes and use scripted player choices; tracked reference sources remain
unchanged. A regression confirms matching final states cannot hide a changed
activation checkpoint. Current checks: 93 Rust tests, 56 Python tests and Clippy.


## Targeted land abilities and Wasteland

Wasteland now has colorless mana and an independently resolving, targeted
tap-and-sacrifice ability in the controlled turn flow. Targets are chosen before
costs, so self-targeting is legal; the land is sacrificed immediately and its
ability survives independently. Basic lands are excluded, while original duals
remain nonbasic despite their basic land subtypes. Targets are checked again on
resolution. Fetching in response leaves the new land untouched. Stifle counters
the ability without refunding its cost; Counterspell cannot target it.

Staged activation prompts route through the development policy and authoritative
Game actions. The policy uses public observations to choose opposing nonbasic
lands, and budget failure cannot commit a partial activation. Recording schema 8
binds targeted ability sources and stack targets; earlier recordings must be
regenerated. Three Rust land scenarios, including fetch and Stifle responses,
have verified content-addressed recordings in artifacts/land-replays/manifest.json.
All nineteen Java differential scenarios match against the current Rust source,
including three Wasteland cases. Both pinned Java engines run their unmodified
card implementations with project-owned scripted choices. The Wasteland evidence
compares life, hand, graveyard, battlefield/tapped state, creature stats/damage,
library sizes and stack size immediately after activation and after resolution.
Intermediate legal-decision sets and stack targets are not compared. The report
is artifacts/differential/lands-comparison.json; receipts bind the exact inputs,
adapter sources, engine revisions, outputs, logs and successful test reports.

The mechanic review now contains 41 controlled-slice entries. Land animation,
continuous type/supertype/ability changes, targeting restrictions, regeneration,
indestructible/replacement effects on lands, and tap/sacrifice triggers remain
unsupported. This does not certify a complete card or deck or pass an M3 gate.


## Swords to Plowshares and targeted exile

Swords to Plowshares now resolves through the authoritative targeted-instant path.
It checks that the target is still a battlefield creature, captures its current
power and controller, exiles it with a fresh identity, then gives that controller
life equal to its nonnegative power. Its own move to the graveyard happens after
the effect, so that instant does not prematurely affect graveyard-type-derived
power. Exiled attackers are removed from combat. Indestructible does not prevent
exile. Failed targeting, payment and life-capacity checks leave state unchanged.

Rust tests cover fixed and changing power, zero/negative power, self-targeting,
controller versus owner (via a controlled internal setup), indestructible, target
removal in response and combat pruning. Replay checks bind public exile zones and
life totals. The policy prefers opposing creatures, retains friendly creatures,
and can continue to another playable card when removal has no desired target.
It receives only actor observations, immutable card metadata and engine prompts.

Three shared scenarios agree in Rust, XMage and Forge immediately after casting
and at final resolution: opposing Bears, one's own Craw Wurm, and Bears killed by
Bolt in response. The removal comparison includes public exile by owner, unlike
the earlier damage-only projections. Evidence and Rust recordings are indexed in
artifacts/differential/removal-comparison.json. All nineteen existing shared
scenarios have current source-bound Rust replay evidence.

This remains controlled-slice support: replacement effects, life-gain triggers,
ward/protection/targeting restrictions, general token/copy interactions, face-down objects and general
continuous control/power changes are not complete. No complete deck or M3 gate
is certified by these scenarios.


## Daze, alternative costs and payment during resolution

Targeted instant casting now lives in game/casting.rs and exposes ordinary mana
payment separately from optional return-land costs. Daze can be cast for {1}{U}
or by returning an Island controlled by the caster to its owner's hand. A tapped
Island or a dual land with the Island subtype is eligible; fetchlands without
that subtype are not. Returning the land changes its identity and does not refund
floating mana. Countering Daze does not undo that paid cost.

Counter-unless-pay resolution has a separate decision actor: the targeted spell's
controller. That player can pay the requested generic mana, decline, or activate
supported land mana abilities while the resolution remains pending. No player
has priority in this window; ordinary spells and nonmana activated abilities are
unavailable. The target survives payment and is countered on refusal. If it has
already left the stack, Daze finishes without requesting payment. The policy uses
these same staged prompts and authoritative actions for both payment outcomes.

Recording schema 9 adds the resolution decision actor, binds the new casting
module, and invalidates earlier recordings. Paid/unpaid Daze recordings are in
artifacts/daze-replays/manifest.json. All nineteen Java differential scenarios match the current Rust source, including
both Daze outcomes. The Daze comparison checks state after the alternative cast,
the requested tax actor/cost during resolution, and final state. It confirms the
Island is returned before resolution, the targeted spell controller receives the
choice, and the Forest is tapped only in the paid case. Receipts and the report
are in artifacts/differential/daze-comparison.json. Complete legal-action sets,
intermediate mana amounts, and arbitrary stack states are not compared. General cost modification,
uncounterable spells, arbitrary mana abilities during casting, and zone-change
triggers remain unsupported. The full M1–M7 acceptance gates remain open.


## Force of Will and compound alternative costs

Force of Will now supports its ordinary {3}{U}{U} cost or the combined payment of
one life and another blue card exiled from the caster's hand. Eligibility excludes
the spell being cast, opponent cards, and blue-producing colorless lands. A second
Force of Will is a valid card to exile. Colors are derived from the mana costs of
the currently supported ordinary card definitions; this is not a complete color
layer for indicators, devoid or continuous changes.

Life payment and exile occur before priority is returned and remain paid if Force
is countered. Paying the last life loses after casting, before the counter effect
resolves. Failed card selection or an identity-capacity failure between exile and
stack entry restores the entire state. The normal mana payment leaves life and
the would-be exile card untouched. Only spells are valid counter targets.

Rules tests cover eligibility, multicolor blue fixtures, self-exclusion, normal and
alternative costs, insufficient/last life, counter responses and transactional
capacity rollback. Deterministic policy and replay tests cover the same public
costs. Three recordings are indexed in artifacts/force-replays/manifest.json.
Both Java adapters pass all three Force cases. Successful countering and countering
Force itself match the complete projected states. In the last-life case, all three
engines agree on the after-cast state and final winner; Forge removes the losing
player's Force stack instance during game-over cleanup, while Rust and XMage retain
both spells. The strict comparison preserves this sole `/stack_size` mismatch and
exits nonzero. Tests require exactly that difference and reject changed cost or
outcome evidence. See the source-level diagnosis in SCENARIOS.md and the report in
artifacts/differential/force-comparison.json. The nineteen earlier comparisons still
agree, giving twenty-one exact matches out of twenty-two cases. No complete card,
deck or M3 gate is certified by this controlled slice.


## Entry triggers and surveil dual lands

All ten surveil dual lands now have their printed basic land subtypes, enter
battlefield tapped, and create an independent surveil ability. Entry during a
fetch resolution queues the trigger: the search and shuffle finish before it
is put on the stack. Players can then respond. Stifle counters the trigger;
Counterspell cannot target it. Destroying the source with Wasteland leaves the
trigger intact. These features directly support Thundering Falls and Meticulous
Archive in the featured scoped decks, without certifying a complete matchup.

The new trigger module queues targetless entry abilities, checks state-based
actions at the priority boundary, and places controller groups in active-player,
nonactive-player order. Multiple abilities controlled by one player require an
explicit bottom-to-top ordering choice. No priority is granted midway through
that process. Abilities already triggered survive their source leaving; queued
abilities cannot rescue a player who loses to an SBA before receiving priority.
Capacity errors during entry/trigger creation and random-tape exhaustion during
a fetch restore the entire prior state.

Surveil exposes looked-at cards only through the controller's resolution prompt.
That player partitions them between graveyard and an ordered library top. Invalid,
duplicate, missing, or foreign identities are rejected atomically. Empty and short
libraries work without an attempted draw. Putting a card in the graveyard gives
it a new identity and makes it public. The development policy keeps the viewed
cards on top; it uses no privileged library information and routes ordering and
surveil through the authoritative engine.

Schema 11 binds trigger and characteristic source code and records ordering prompts. Four current
scenarios (keep, mill, fetch/shuffle then surveil, Stifle) agree across Rust, XMage
and Forge after entry, at the actual private surveil request, and at the final
projected state. Recordings are indexed in artifacts/surveil-replays/manifest.json.
The fetch case supplies an explicit shuffle outcome and checks that surveil sees
Island after the shuffle, not the previously topmost Bolt. Mutation regressions
reject changed entry stack/tapped state and wrong private choice cards even when
the final state is unchanged. Seven original XMage SurveilTest cases also pass;
their Curate/Desmond Miles scenarios remain separate upstream baseline evidence.
All forty-eight Java comparisons have current Rust recordings: forty-seven exact
matches and the documented Force terminal cleanup difference. All 205 Rust tests,
77 Python tests and strict Clippy pass. The mechanic review covers 41 controlled
slices. The other nine surveil lands have Rust card tests and shared-mechanic
evidence; direct Java scenarios for each remain pending. Targeted/modal triggers,
intervening-if conditions, trigger suppression/multiplication, general entry
replacement effects, and surveil-event observers remain unfinished. The full
M1–M7 acceptance gates are still open.


## Dragon's Rage Channeler and cast-triggered surveil

Dragon's Rage Channeler now costs {R} and starts as a 1/1. Each supported
noncreature spell its controller casts queues a separate surveil trigger after
costs are paid and casting is complete. The trigger goes above the spell before
priority returns. Creatures, land plays, mana/nonmana activations and opponents'
spells do not trigger it. Multiple Channelers require the controller to order
their triggers; each surveil resolves separately. Removing the source does not
remove an existing trigger, and Stifle can counter the trigger independently.

Printed card types and supported creature self-modifiers now live in a dedicated
characteristic module. Delirium counts distinct types in the current controller's
graveyard, including multiple types on one card, and grants +2/+2, flying and an
attack requirement at four types. The condition is reevaluated from current
state for combat, removal and SBAs. A resolved instant enters the graveyard before
post-resolution SBAs; a damaged Channeler can therefore survive when that instant
supplies the fourth type. Losing the condition removes the bonuses immediately
and can make marked damage lethal. Control/graveyard changes used to test that
transition are explicit internal fixtures, not new playable control/exile cards.

Attack prompts identify eligible required attackers. Declarations that omit them
are rejected without mutation, while tapped, summoning-sick and defender creatures
remain ineligible. Flying and reach affect blocker legality through the same
characteristic evaluation. Attack costs, coupled restrictions and a general
continuous-effect layer/dependency engine remain unfinished.

Nine card tests, core rollback/lifecycle tests and controlled self-play cover these
paths. Three Rust recordings are indexed in artifacts/channeler-replays/manifest.json.
Schema 11 records required attackers and hashes the characteristic module. Three
shared Channeler scenarios now agree with pinned XMage and Forge: cast and
post-trigger states, the actual private surveil request, final state, required
attackers and blocker legality. All 48 comparisons have current recordings; 47
match exactly and the known Force terminal cleanup difference remains explicit.
Five original XMage DeliriumTest cases pass as separate baseline evidence. Checks: 205 Rust tests, 77 Python tests,
formatting and strict Clippy. There are 41 reviewed controlled-slice entries;
no whole card/deck certification or M1–M7 gate has been promoted.


## Unholy Heat conditional damage

Unholy Heat now supports creature targets for {R}. Its shared condition evaluator
checks the resolving spell controller's graveyard at resolution: two damage
normally, six with four distinct types. The resolving spell is still on the
stack at that check and cannot supply its own instant type. Channeler's pending
surveil can enable delirium; Stifle can prevent that transition. The spell's
controller, rather than active player or target controller, determines whose
graveyard is counted. An illegal target causes no damage when the spell resolves.

Six card tests cover exact two/six damage, controller and zone distinctions,
duplicate types, own-spell exclusion, both surveil choices, Stifle, targeting,
payment rollback and target removal. Core fixtures verify a condition becoming
false after casting, changed stack controller and damage-overflow rollback.
Replay tampering is rejected, and the controlled policy casts at opposing
creatures while retaining Heat when only friendly targets exist.

Three shared scenarios in fixtures/heat match pinned XMage and Forge on final
state, after-cast state, after-trigger state where applicable, and the actual
private surveil request. All 48 differential recordings use the
current engine/content hashes: 47 match exactly and the known Force terminal
stack-cleanup discrepancy remains. Checks: 205 Rust tests, 77 Python tests,
formatting and strict Clippy. Planeswalker objects/loyalty and general damage
replacement/prevention remain unsupported; this is not whole-card or deck
certification. The full M1–M7 plan remains unfinished.


## Mishra's Bauble and delayed upkeep triggers

Mishra's Bauble can now be cast as a zero-cost artifact at sorcery timing,
triggering Channeler as a noncreature spell, and enters the battlefield on
resolution. Its noncreature tap ability may be used immediately. Tapping and
sacrificing are paid before the ability goes on the stack; the new graveyard
artifact type can enable delirium immediately. Counterspell can counter the
artifact spell; Stifle can counter its activation or later delayed trigger.

The activation privately shows the current top card of the targeted library to
its controller without moving it. An acknowledgement records that private look;
no player has priority during resolution. Empty libraries skip the look and
still create the delayed draw. Public observations carry pending delayed-trigger
metadata but never the looked-at card. At the next turn's upkeep, the delayed
trigger is queued once with its captured controller and source identity, survives
source departure, and uses normal APNAP ordering. It draws for that controller
before the active player's normal draw step. Activation during upkeep waits for
the following turn, and an empty draw loses only when the delayed trigger resolves.

Eight card tests cover casting, immediate activation, targeting, privacy, empty
libraries, both Stifle timings, multiple-controller ordering and one-shot timing.
Two core tests verify rollback across sacrifice/ability allocation and across
turn advancement/delayed-trigger allocation. Four Rust recordings are indexed in
artifacts/bauble-replays/manifest.json; all four agree with pinned XMage and Forge
on activation, post-resolution, pending-upkeep and final state, including the
actual private look callback and pending trigger controller.
The controlled policy completes and replays a game using casting, activation,
private look and delayed draw. Replay schema 12 adds public delayed effects and
artifact-ability sources and hashes the artifact module; schema 11 is rejected.
All 48 Java comparison recordings use current hashes: 47 exact matches and the
documented Force terminal stack-cleanup difference. Checks: 205 Rust tests, 77 Python tests, formatting and strict Clippy.
There are 41 reviewed controlled slices, with no whole-card/deck certification.

General artifact animation, extra/skipped upkeeps, target-player protection and
draw replacement remain unfinished; the full M1–M7 plan remains active.


Bauble's Java adapters observe the original private-look callbacks and reject
any such callback delivered to the opponent. Empty callbacks carry no cards and
normalize to no private request, matching Rust's skipped acknowledgement; the
subsequent delayed draw is still compared. XMage runs through turn 2 upkeep using
its ordinary test scheduler. Forge uses its original `devAdvanceThroughTurnEnd`
phase helper, including cleanup registration, untap and upkeep triggers. Neither
adapter fabricates a delayed draw or advances to the normal draw step. Regression
checks reject changed sacrifice state, phase timing, pending controller and
private recipient even if final hands happen to match.

## Boomerang Basics and Flow State — controlled differential slices

Targeted spells now carry timing independently of their target/effect. Boomerang
Basics validates a nonland battlefield target, captures its controller before the
zone change, returns it with a fresh identity to its owner's hand, and draws only
if the caster controlled it at resolution. A target removed in response prevents
the entire effect. Controller changes and allocation failure during resolution
are covered by core tests; no playable control-changing card is implied.

Flow State checks for both an instant and a sorcery in its controller's graveyard
when resolving. It then reuses the private library selection protocol to put one
or two of the top three cards into hand and order the rest underneath the library.
Its own spell on the stack does not satisfy the condition. Channeler surveil can
change the branch before resolution. Short and empty libraries do not cause a
failed draw because this effect puts cards into hand.

Ten new card tests, one core controller/rollback test, one six-fixture replay
test and two policy tests bring the workspace to 187 passing tests. The Flow State
policy test completes and reproduces a controlled game; this is not a full-deck
matchup. Recording schema 13 accounts for targeted spell kinds and conditional
instructions. All 36 previous differential records were regenerated: 35 agree,
with only the existing Force/Forge terminal cleanup discrepancy retained.

Evidence: `artifacts/lesson-replays/manifest.json` and
`data/references/lesson-fixtures.json`. Boomerang's general permanent/token,
protection, replacement and draw interactions remain incomplete. Flow State's
continuous type and zone-change replacement interactions remain incomplete.
All six shared inputs now agree with pinned XMage and Forge. Both engines ran six
original-card scenarios with zero failures or skips. Comparisons include public
state after casting and after the Bolt response or Channeler trigger, plus actual
private selection actor, candidates and required count. Bottom order is asserted
in each Java adapter and Rust card tests; it is not a cross-engine hidden-state
projection. Evidence-integrity tests bring Python coverage to 75 tests. The total
is now 48 comparisons, 47 exact matches and the known Force terminal difference.
Full-deck interaction and qualification gaps still prevent M3; Cutter and Talent now have the controlled implementations described below.


## Cori-Steel Cutter — tokens, prowess and Equipment

Cutter detects its controller's second spell on either player's turn, including
creature spells. Counts include spells cast before Cutter entered and reset only
when the turn changes; activating abilities does not increment them. Casting
Cutter itself cannot trigger its battlefield ability. Flurry creates a white 1/1
Monk token and offers an optional attachment during resolution. The newly created
Monk was absent when that spell was cast, so it does not gain prowess from it.

Subsequent noncreature casts queue independent prowess abilities tied to the
original Monk identity. They resolve to +1/+1 until cleanup; removing the source
prevents that ability from boosting a different object. Boost expiration and
combat-damage removal happen together. Tokens carry fixed characteristics and a
public token marker, change identity on leaving the battlefield, cannot change
zones again, cease to exist during SBAs and never count as graveyard cards.
Bounce still performs its conditional draw and Swords uses the token's last
battlefield power before its disappearance.

Equip is a paid sorcery-speed targeted ability. Its original source and target
are revalidated on resolution; its target must still be controlled by the ability
controller. An attachment supplies +1/+1, trample and haste while valid. Moving
it removes the old bonus; leaving the battlefield or losing the attached creature
clears the link. A removed Cutter's flurry trigger still creates its Monk but
cannot attach a returned Cutter with a different identity.

The policy handles optional attachment and equip, including generating mana for
an equip cost with no cards in hand. Two complete controlled games replay
identically: one creates a Monk that gains prowess and tramples over a blocker,
and one equips an existing creature. These are development fixtures, not a
certified Izzet matchup. Recording schema 14 binds the Equipment module and the
new token/attachment, cast-count and resolution state. All 42 previous comparison
records and linked manifests were refreshed; 41 match and the documented Force
terminal-cleanup discrepancy remains.

Evidence is in `artifacts/cutter-replays/manifest.json` and
`data/references/cutter-fixture.json`. Checks: 205 Rust tests, 77 Python tests,
formatting and strict Clippy. General continuous
layers, protection, animation, token copying/replacement and zone-change event
observers remain unfinished. Talent's Class and targeted graveyard-return support
is described in the subsequent checkpoint.


Cutter's six shared scenarios now agree with both pinned reference engines. Each
adapter executes the original Cutter, Monk token, prowess, equip, Bolt, Boomerang
and Stifle implementations. Public projections include token markers, attachment
pairs, per-player spell counts and states after the second cast, after flurry,
and before/after the later prowess trigger. Original optional-attachment callbacks
supply the requesting actor and actual source/token names. Both engines report six
passes, zero failures/errors and zero skips. The total is 48 differential cases:
47 exact matches and the existing Force/Forge terminal-stack discrepancy.

Python regression tests reject tampered counts, token markers, attachments,
optional-choice actor and intermediate prowess power, as well as mismatched
input/adapter/log/result receipts. All 77 Python tests pass. Current evidence is
`artifacts/differential/cutter-comparison.json`; full combat/legal-choice sets,
continuous layers and replacement interactions remain outside these six cases.


## Stormchaser’s Talent — Class levels and targeted triggers

The Class enters at level 1 and its Otter creation is a separate triggered ability.
The {3}{U} and {5}{U} level bars are paid activated abilities available only at
sorcery timing and only from the preceding level. They change the original
permanent's level on resolution; Stifle can prevent that change. A zone change
resets the level and identity. A control change before the level ability resolves
makes the level 2 trigger belong to the Class's new controller.

Level 2 queues a graveyard-return trigger whose controller chooses an instant or
sorcery from their own graveyard before priority resumes. Trigger ordering and
target selection are separate decisions, preserving APNAP order. No legal target
removes the trigger. A countered trigger leaves the Class at level 2. Resolution
checks the target's original identity, zone and owner; source removal does not
prevent an already stacked return. Token creation uses the original ability's
controller. Level 3 triggers on instants and sorceries, while each existing Otter's
prowess triggers on all noncreature spells; a newly created Otter misses the cast
that created it.

Six independently executed XMage/Forge fixtures match Rust on selected public
states: entry versus Stifled entry, graveyard return, Stifled level activation,
Stifled return, and level 3 creation followed by an artifact cast triggering
prowess. Projections include Class levels, token markers, entry/activation/level-2
checkpoints, and the original graveyard-target callback's actor, legal candidates
and chosen card. The adapters use original card, Class, token and target logic;
fixture policy selects legal actions and explicitly pays with the prescribed lands.

Recording schema 15 includes Class state and targeted-trigger prompts and binds
the Class module. All 54 comparison recordings and ten replay manifests use the
current source/content hashes: 53 exact matches and the existing Force/Forge
terminal-stack discrepancy. Evidence is in `artifacts/talent-replays/manifest.json`,
`data/references/talent-fixture.json` and `artifacts/differential/talent-comparison.json`.
The mechanic inventory contains 42 controlled slices. Checks: 218 Rust tests,
79 Python tests, formatting and strict Clippy. Copying, continuous type/ability
changes, target restrictions, replacement effects, exhaustive interactions and
full-deck/match qualification remain unfinished; no M1–M7 gate is complete.


## Featured Izzet integration — seeded games and a mana-window policy repair

`fixtures/self-play/featured-izzet-mirror.json` preserves both exact main decks
from the featured source. The runner validates every submitted action and produces
a rules-defined result within its fixed 10,000-decision / 10,000-work-unit limits.
The seeded entry point uses a domain-separated SHA-256 counter stream with
little-endian 64-bit seed/counter words and rejection sampling. Game outcomes are
recorded separately from the deterministic policy, exported into an explicit tape,
and replayed with matching actor observations at every checkpoint. Portable test
vectors cover rejection sampling, serialization continuation and atomic failure.

The initial complete games exposed a policy integration defect: holding a sorcery
could cause the bot to tap lands during upkeep or the opponent's turn. The pool
emptied at the step boundary, leaving those lands tapped in main phase. The
minimal regression first failed on an opponent-turn tap. Mana funding now filters
sorcery timing and requires an opposing stack target for counters and an opposing
creature for creature removal. Existing own-target avoidance now also preserves
the unused land. Independent game rules and legal actions were not relaxed.

Eight seeds in both starting seats now complete in 9–32 turns, with 9,204 total
decisions. All twelve nonland card names are cast: among the recorded decisions
are eight Class activations, six graveyard-trigger target choices, two equips and
64 trigger-order choices. Each seed is independently rerun and the entire canonical
recording must be byte-identical; ordinary explicit-tape verification also passes.
Compressed archives retain complete checkpoints. Source and compiled-runner hashes
are checked before and after verification, and duplicate/missing seed-seat jobs,
corrupt inputs/summaries and technical failures carrying game results are rejected.

Evidence: `artifacts/featured-self-play/manifest.json`, preserved
`before-mana-window-fix.json`, `policy-before-mana-window-fix.rs.txt` and
`mana-window-diagnosis.json`. The latter points to the old seed-1 turn-18 upkeep
checkpoint whose hand contains only sorcery-speed spells. The trial harness is
`tools/run_featured_self_play.py`; it is not the resumable M5 gauntlet.

Checks: 224 Rust tests, 83 Python tests, formatting and strict Clippy. All 54
reference comparison recordings were refreshed for the new engine source hash;
53 match exactly and the documented Force/Forge terminal-stack difference remains.
Recording schema remains 15 because seeded runs export the existing explicit-tape
contract. Full matchup interaction qualification, supported-deck admission,
sideboarding, policy quality, worker/resume equivalence and performance gates are
still unfinished. No M1–M7 gate is marked complete by these development trials.

## Cantrip reference coverage — 2026-11-15

Eight `fixtures/cantrips` cases now have original XMage and Forge executions:
Ponder reordering, two explicitly controlled shuffle permutations, a one-card
library and an empty library; Brainstorm returning a previously held card plus a
newly drawn card, and finishing with only one or two cards available to return.
The original `ponderExplicitShuffle` fixture is preserved.

The adapters intercept original private decision callbacks, recording the actual
looked-at cards, initial hand candidates, selected top-first order and shuffle
decision. XMage's one-card-at-a-time Brainstorm decisions are aggregated into the
same ordered selection; Forge receives scripted controller responses. Original
engine code performs all draws, moves, cost payments and state-based actions.
XMage's Fisher-Yates bounded outputs are matched explicitly; Forge's existing
shuffle hook supplies the same permutation and checks card identity preservation.
Both assert the exact remaining hidden library order. Rust independently asserts
those same orders, reexecutes all eight scenarios, and rejects wrong-actor,
priority and invalid-card choices without mutation. These tests also read the
inspector snapshot and private prompt and verify the opponent observation is unchanged.

Five full projections match across all three engines. In `brainstormOne`,
`brainstormShort` and `ponderEmpty`, all choices, resolved pre-loss state and winner
agree; XMage subsequently clears the losing player's graveyard and library.
`PlayerImpl.leave` clears those zones before `GameImpl.leave` checks whether the
duel is over. Rust and Forge retain them. The diagnosis links pinned source hashes
and rules 104.1, 104.3c, 704.5b and the multiplayer-only 800 section. No engine
change was justified by this terminal representation difference. The comparator
continues to return nonzero and records each raw difference; it does not count
these cases as exact matches.

Evidence: `artifacts/cantrip-replays/manifest.json`,
`artifacts/differential/cantrips-comparison.json`,
`artifacts/differential/cantrips-terminal-diagnosis.json`, and
`data/references/cantrip-fixtures.json`. Every adapter execution has a pinned-input,
source, log, JUnit and raw-result receipt. Python tests reject corrupted evidence
and altered private choices and check the exact terminal difference set.

Current checks: 226 Rust tests, 85 Python tests, formatting and strict Clippy pass.
All 62 current differential recordings reexecute from their fixture bytes and
verify under schema 15 and the unchanged engine source hash; 58 match completely.
Eleven replay manifests are current. The sixteen featured trials still match
current runtime source/binary fingerprints, preserving their previously verified
byte-identical seeded reruns. M1–M7 gates and whole-deck certification remain open.


## Persistent workers and verified resume — 2026-11-15

`mtg-runner::gauntlet` now provides the first durable single-game campaign runner.
A campaign pins its semantic input fixture, unique seeds, deterministic budgets,
compiled executable and engine/content hashes. Both starting seats are scheduled
for every seed. Persistent worker processes reuse the definitions and execute
individual policy decisions in-process. Their control channel carries whole jobs
and small digest responses, with ordinary canonical recordings written to staging.

The parent holds an OS file lock, checks job/result bindings and hashes, publishes
the recording, then atomically publishes a synced completion receipt. A missing
receipt means unfinished work. Resume rejects unknown, stale or corrupt receipts,
verifies ordinary reexecution, and repeats submitted decisions with the issued
seed to compare all observations and random outcomes. Resume verification itself
runs under an external worker watchdog. A replacement executable requires a new
campaign directory. Worker count and watchdog may change without changing games.

Cancellation records active attempts without assigning a game result, stops the
workers and leaves unfinished jobs for a later invocation. Worker control-pipe
EOF terminates the child even during game execution, preventing orphan workers
after the parent is killed. An interrupted attempt is reconciled on resume;
a committed receipt is preserved, whereas an uncommitted recording is retried.
Operational PID/time/attempt records remain separate from canonical game data.
Decision/work exhaustion, child exit and watchdog expiry are technical incidents,
never a rules-defined draw. Reports include completed, resumed and remaining jobs.

Five integration tests exercise real processes: repeated worker reuse, byte
identity across worker counts, verified resume without duplicate receipts,
interruption between recording and receipt publication, changed input rejection,
corrupt receipt/record rejection, a self-consistent recording bound to the wrong
seed, execution and verification watchdogs, explicit cancellation, concurrent
scheduler rejection, and supervisor death followed by worker exit and recovery.

The featured `fixtures/gauntlet/featured-izzet-mirror.json` config runs seeds 1–4 in
both starting seats. One- and two-worker executions each completed eight games
without technical failures. Reopening the first with three workers verified all
eight receipts without adding attempts. A separate campaign was cancelled between
jobs with two completions and six still pending; three-worker resume preserved
both receipts and completed the rest. All eight recordings are byte-identical
across these three campaigns and the independent seeded CLI trials. The process
tests separately exercise cancellation of active jobs and abrupt parent death.

Evidence: `artifacts/gauntlet-featured/equivalence.json`, the three campaign
subdirectories, `interruption.json`, and `artifacts/gauntlet-*.log`.
[The gauntlet contract](GAUNTLET.md) documents commands and recovery semantics.
The full 16-game featured trial set was regenerated and seed-repeated against the
new runner source/binary fingerprints; its 9,204 decisions and canonical game
bytes remain unchanged. All 62 differential recordings still reexecute under the
same engine hash: 58 exact matches and four documented terminal cleanup differences.
Checks now pass with 231 Rust tests, 85 Python tests, formatting and strict Clippy.

This is concrete progress on M5's scheduling/recovery contract, not completion of
M5 or M3. Best-of-three outcomes, sideboard decisions, supported-deck admission,
full roster qualification, desktop play and performance gates remain unfinished.

## Match decisions, sideboarding and replay — 2026-11-15

`mtg-runner::matches` now exposes a match state machine shared by manual decision
submission and the development policy. It tracks wins separately from drawn games,
requires two wins, gives the previous loser the next play/draw choice, and retains
the chooser after a draw. Game seeds derive from the match seed and game number;
accepted games must replay with the issued seed, main decks and starting player.
A game's technical failure cannot become a match result. Completed matches reject
further decisions and game submissions.

`Deck::sideboarded` preserves the registered pool, allows unequal exchanges and
checks the 60-card main minimum and 15-card sideboard maximum. Both private
submissions commit together. Policies receive their own partitions, public deck
sizes and previously observed public opponent cards, with deterministic work
budgets. They never receive the inspector, opponent deck identities or game seed.
The first matching sideboard rule starts from the registered partition each game.
A separate strict constructor retains catalog admission; the controlled fixture
constructor does not certify legality or complete card support.

The `controlled-match` command writes a schema-1 recording only after completion
and verification. `match-verify` checks the legal decision sequence, every ordinary
rules replay, the derived game seeds and the final score. Replay does not rerun
policy selection; the independently repeated trials establish policy determinism
for their pinned configurations. See `docs/MATCHES.md` for this distinction and
for excluded tournament procedures and unsupported mechanics.

Two deck tests, two match unit tests and seven integration tests cover pool
preservation, more than three games when draws occur, chooser rules, submission
privacy and public counts, invalid-action atomicity, plans driven by permitted
observations, repeated sideboarding, exact seeded repetition, altered records,
wrong game order, budget failure and CLI output. A regression explicitly rejects
the full featured Izzet deck while its sideboard has unsupported definitions.

Four controlled matches use `fixtures/matches/forest-creatures.json`, seeds 1–2
and each initial chooser. Player One elects to play, while Player Two elects to
draw, so these chooser variants start the first game with the same player. Two
matches finish 2–1 and two finish 2–0: ten games and 4,040 decisions. Each complete
match recording repeats byte-for-byte and independently passes `match-verify`.
Hashed configs, compressed recordings, logs and source/binary bindings are in
`artifacts/match-self-play/manifest.json`. This fixture does not replace the full
Legacy main-deck and sideboard scope.

All 242 Rust tests and 85 Python tests pass, along with formatting and strict
workspace Clippy. The 16 featured main-deck trials were regenerated and repeated
against the current runner; their 9,204 decisions and canonical game bytes remain
unchanged. A new `artifacts/gauntlet-match-foundation` campaign set preserves the
older executable-bound campaigns and proves eight identical games across one
worker, two workers, cancellation/resume with three workers and independent CLI
runs. Cancellation preserved two completed receipts; resume completed the other
six without replacing them. All 62 differential recordings still reexecute
byte-identically: 58 exact comparisons and the same four documented terminal
cleanup differences. The current audit is `artifacts/differential/evidence-audit.json`.

The official WPN-linked MTR PDF and extracted text are archived with source hashes
in `data/rules/tournament-manifest.json`. This implementation advances M5, but
whole-match campaign recovery, full sideboard mechanics, corpus archetype plans,
reference-engine match qualification, production admission, the Linux client and
performance gates remain open. No M1–M7 milestone is marked complete.

## Durable whole-match jobs — 2026-11-15

`match-gauntlet` now runs complete first-to-two-wins matches through the same
persistent worker, lock, cancellation, watchdog and recovery implementation as
single-game campaigns. Match configurations pin both registered decks, both
between-game plans, unique root seeds and deterministic budgets. Each seed is
paired with both initial play/draw choosers. The chooser's plan determines the
actual starting player, so chooser pairing is distinct from forcing opposite
starting seats.

Campaign schema 2 explicitly distinguishes game and match jobs. Receipts also
separate a single game's outcome from a complete match score and winner. Match
recordings retain all sideboard/play decisions and complete embedded game traces.
Resume binds the entire recorded configuration to the issued job and verifies
match progression, every game replay and every derived seed. Verification stays
inside watchdog-protected workers. Match receipt decision counts include game
decisions and match choices; operational timestamps and PIDs remain outside the
canonical recordings.

A match is the atomic unit of completion. An unfinished match restarts from its
registered decks and root seed, with no partial match result. A complete recording
without a completion receipt also retries. Committed receipts are preserved and
verified, never duplicated. The worker control-pipe EOF mechanism terminates
active matches when their supervisor dies. Both execution and resume-only runs
reject an executable replaced during the run; the latter closes a gap found while
adding match recovery.

Six process tests cover one-/two-worker byte equivalence and process reuse,
resume without duplicate receipts, interruption between publication and receipt,
corrupt match history with a recomputed digest, wrong-chooser recording
substitution, changed plans, game/match outcome confusion, decision summaries,
execution and verification watchdogs, game-limit failures, explicit cancellation,
concurrent schedulers, real supervisor death after one committed match, and
atomic executable replacement during resume. The existing five single-game
process tests continue to pass.

`fixtures/gauntlet/forest-creature-matches.json` schedules four controlled matches.
One-worker and two-worker campaigns complete with no technical failures. A
three-worker resume verifies all four receipts without new attempts. A separate
campaign was cancelled after one committed match; three-worker resume preserves
that receipt and finishes the other three. All four canonical match recordings
and all ten embedded game traces match the independently repeated standalone CLI
runs byte-for-byte: 4,040 game decisions plus 22 match choices. Evidence is in
`artifacts/gauntlet-matches/equivalence.json` and its campaign directories/logs.

The new single-game campaign set at `artifacts/gauntlet-game-match-jobs` proves the
same eight featured game recordings across one worker, two workers, cancellation
and resume, and independent CLI execution. The full 16-game featured trial set,
four standalone match trials and all 62 differential recordings were refreshed or
reverified against the current executable. All 248 Rust tests, 85 Python tests,
formatting and strict workspace Clippy pass. Previous campaign directories are
retained; the prior runner and small proof manifests were archived before refresh.

M5's development recovery path now includes full matches, but M5 is not complete:
full Legacy sideboard mechanics, generalist and archetype plans, supported-deck
admission and corpus-wide qualification remain. Independent match-rule comparison,
M1 reconciliation, complete M4 card support, the Linux client and performance
qualification also remain open. No M1–M7 gate is marked complete.

## Force of Negation and schema-16 evidence — 2026-11-15

Force of Negation now has its printed {1}{U}{U} cost and an alternate blue-card
exile cost available only outside its controller's turn. The condition uses the
active player, not priority. Paying the alternate cost spends no life and cannot
exile the casting spell itself. The counter targets noncreature spells, excluding
both creature spells and abilities, and sends a successfully countered spell to
exile. Countering Negation or removing its target leaves the alternate payment
spent but does not exile the original spell. The policy distinguishes ordinary,
noncreature and ability counters when deciding whether to generate mana.

Five card tests cover these costs, timing restrictions, invalid targets, color
eligibility, second-copy payment, atomic rejection and counter interactions.
Three runner tests verify/repeat the five shared fixtures and exercise policy
selection and avoidance of mana generation for an ineligible creature target.
The five project-owned scenarios execute through original pinned XMage and Forge:
alternate payment against Bolt, normal payment on the caster's own turn, Negation
being countered, its target being countered first, and an artifact-spell target.
Both after-cast and final public projections match exactly in all five cases.
Two new Python tests verify receipt integrity and the compared exile outcomes.

The mechanic review is tied to the pinned Oracle evidence, bringing reviewed
controlled slices to 43. It retains explicit gaps for uncounterable spells,
replacement effects, stack characteristic changes, copies, color changes,
additional costs, mana abilities during casting and full legal-choice comparison.
The full featured deck is still rejected because other sideboard cards are
unsupported. No whole-card or deck certification was added.

Rules recordings now use schema 16, with engine hash
`99229a534245a3db20e4fc2d5af5a559c6e14d5094d5bf056319cc6bfb34a9cd`
and turn-definition hash
`55d548d5fa80d8e9c2f2bade66c0348fbf26329bbb73677c79d9140d9554fd83`.
All 67 differential recordings and 12 replay manifests were regenerated and
verified: 63 exact comparisons and the same four explained terminal cleanup
differences. Evidence for this addition is under `artifacts/negation-replays`,
`artifacts/differential/negation` and `data/references/negation-fixtures.json`.

All 256 Rust tests, 87 Python tests, formatting and strict workspace Clippy pass.
The 16 featured single-game trials and four controlled matches were regenerated,
repeated and replay-verified with the new source/binary fingerprints. Their game
and match decisions, observations, random outcomes, state hashes and results are
identical to the archived prior checkpoint; only schema/source/content header
fields were excluded from that regression comparison. Canonical recording bytes
intentionally changed with the schema and definition set. The comparison is
recorded in `artifacts/negation-regression-projections.json`.

Fresh single-game and whole-match worker campaigns under
`artifacts/gauntlet-negation-games` and `artifacts/gauntlet-negation-matches` retain
byte equivalence across worker counts, cancellation/resume and standalone runs.
Earlier executable-bound campaign directories remain preserved. Full M1–M7 scope
is unchanged: other sideboard mechanics, corpus card support and plans, admission,
independent match qualification, the Linux client and performance gates remain
unfinished.

## Modal spells and schema-17 evidence — 2026-11-15

Abrade, Pyroblast and Hydroblast now use a staged casting interface: select a
payable spell, select a legal printed mode, then select its target and payment.
The action is validated transactionally, and the stack retains the committed
mode. Abrade deals three damage to a creature or destroys an artifact. The blasts
can legally target spells or permanents of any color; they check blue/red only
when resolving. Wrong-color targets remain unaffected. Lost targets, ordinary
indestructible creatures, cast triggers and blue/red token colors are covered.
Hydroblast can also pay the existing blue-card alternate cost for Negation.

Seven card tests cover mode legality, target separation, cost/target atomicity,
mode commitment, indestructible damage/destruction, ability exclusion, no-effect
cast triggers and multicolored token disappearance. Four runner tests verify all
eleven new fixtures, reject replay mode tampering, exercise policy selection,
prove hidden-hand noninterference, and exhaust policy budgets without committing
a partial action. The policy uses actor-visible information and avoids funding
no-effect blasts. Two Python tests check reference evidence integrity and selected
mode/actor projections.

Both original Java engines execute all eleven fixtures without failures or skips.
Their original mode-choice callbacks and after-cast/final public projections agree
with Rust. The mechanic inventory now has 46 controlled reviews bound to the pinned
Oracle evidence. These are not whole-card certifications: continuous color/type
changes, protection/hexproof, replacement/prevention, regeneration, uncounterable
spells, copies, cost changes and complete legal-choice comparisons remain open.
Multi-mode and non-targeted modal spell forms are not yet represented by this API.

Rules recordings now use schema 17. The refreshed engine hash is
`68a62ef197d66ed07f9ec71ba35a266d888d77a0d1f79f7724ce000073a4b275`,
the turn-definition hash is
`9f32ec0e0e65fd2f962ac10533351f17c651415130aac73864e27dff11dec6dc`,
and the runner executable hash is
`87b994a9145c09057b6edb929c0e1c8048dea4984f75a9aea56148d3a56226fe`.
All 78 shared recordings and 13 replay manifests were regenerated and verified:
74 exact comparisons and the four previously explained terminal cleanup
differences. The original Java receipt chains, input hashes, raw results and
tracked-source cleanliness were audited. New evidence is under
`artifacts/modals-replays`, `artifacts/differential/modals` and
`data/references/modals-fixtures.json`.

All 267 Rust tests, 89 Python tests, formatting and strict workspace Clippy pass.
The 16 featured main-deck games (9,204 decisions) and four controlled matches
(ten games, 4,040 game decisions) were repeated and replay-verified with the new
build. Fresh game and match campaigns under `artifacts/gauntlet-modals-games`
and `artifacts/gauntlet-modals-matches` match the standalone recordings byte for
byte across worker counts and cancellation/resume. Two committed game receipts
and one committed match receipt survived cancellation unchanged.

`artifacts/modals-regression-projections.json` compares those existing workloads
against the archived schema-16 checkpoint. It removes only recording version/
source/content headers and the new `priority_prompt.modal_spells` field after
asserting that field is empty. Every remaining field agrees, including decisions,
actor observations, random outcomes, state hashes and results. These decks contain
no modal cards; the separate eleven-fixture suite provides the modal evidence.
Previous executable-bound campaigns and proof manifests are preserved.

The full featured sideboard still needs Pyrokinesis, Torpor Orb, Karakas, Consign
to Memory, Gilded Drake and Price of Progress. No M1–M7 gate is marked complete.
Corpus reconciliation, complete card and interaction support, deck admission and
plans, independent match qualification, the Linux client and performance gates
remain open.

## Control exchange, entry suppression and schema-18 evidence — 2026-11-15

Gilded Drake now has its {1}{U} cost, 3/3 flying body and optional targeted entry
trigger. Selecting no target is legal even when an opposing creature is available.
The ability exchanges control when possible and otherwise sacrifices the original
Drake if the ability's controller still controls it. Unlike ordinary targeted
abilities, it still resolves after its target becomes illegal. Stifle can counter
it. A source that leaves and returns has a new identity and cannot be exchanged or
sacrificed by the old trigger.

Control exchange preserves object identity, owner, tapped state, damage, temporary
modifiers and attachments. It clears continuous-control attack readiness and removes
both permanents from combat. Gaining control back during the same turn does not
restore readiness. A stolen Channeler immediately evaluates its new controller's
graveyard and uses that controller for subsequent cast triggers.

Torpor Orb is a normal {2} artifact with a static creature-entry suppression
ability. Creature spells and tokens share the entry detector. Suppression prevents
trigger creation at the event; removing the Orb later does not restore a trigger.
Removing it before a creature enters allows the trigger. Orb affects both players
and does not stop Talent's noncreature entry or Channeler's cast trigger. General
entry watchers on other permanents, simultaneous entries and continuous
characteristic/ability changes remain unfinished.

Four core, eight card and three runner tests cover these behaviors, including
sacrifice through indestructible, invalid optional choices, no-target resolution,
source/target death, token entry, replay tampering and policy budgets. Eleven
shared scenarios pass in both original reference engines with no skips. The
selected nonempty target requests, owners/controllers, after-entry states and
final public states agree exactly. Empty-candidate prompt timing is not compared;
Rust still records an explicit optional-target choice.

The original XMage TorporOrbTest and ExchangeControlTest were also executed:
13 passed and one was disabled upstream. `testGildedDrakeCopyExchange` carries
`@Ignore` and references issue 8742, concerning control reverting after a copied
Drake leaves. The original source was not altered. The disabled case remains
unimplemented in the source-linked ledger and prevents whole-card qualification.
The baseline ledger now records 66 XMage cases, including that skip, and 138 Forge
cases. Original baseline tests remain distinct from project-owned adapter cases.

The mechanic inventory has 48 controlled reviews bound to the pinned Oracle text.
Rules recordings use schema 18 and fingerprint the new control module. The engine
hash is `a58e40fab2e3897713d9ad7ab8412084d25311809dd46bc0e6b971c45cae05f9`,
the turn-definition hash is
`e3f20f7cf78e935d1d2537332ced04177c57e6c88b182caa7b0fb35c92f34803`,
and the runner executable hash is
`28a94f5820e5052e73b6353d5205c7415c253730309d1381ca7eda6657906068`.
All 89 shared recordings and 14 replay manifests were refreshed and verified:
85 exact comparisons and the same four explained terminal cleanup differences.
The audit checks Java receipts, input/result hashes, unmodified reference sources,
replay manifests, baseline evidence and the retained disabled-case disposition.

All 282 Rust tests, 92 Python tests, formatting and strict workspace Clippy pass.
The 16 featured main-deck games and four controlled matches were repeated and
replay-verified against this build. Fresh game and match worker campaigns reproduce
the standalone bytes across worker counts and cancellation/resume. Two committed
game receipts and one committed match receipt survive cancellation unchanged.
The regression comparison in `artifacts/control-regression-projections.json`
removes only recording schema/source/content fields and the new
`trigger_target_prompt.minimum` field after verifying it is one in these existing
workloads. All remaining decisions, observations, random outcomes, state hashes
and results agree with the prior schema-17 checkpoint. The decks contain no Drake
or Orb; their interaction evidence comes from the separate shared fixtures.

Current artifacts include `artifacts/control-replays`,
`artifacts/differential/control`, `data/references/control-fixtures.json`,
`artifacts/gauntlet-control-games` and `artifacts/gauntlet-control-matches`.
Previous executable-bound campaigns and small proof manifests are preserved.
The full featured sideboard still requires Pyrokinesis, Karakas, Consign to Memory
and Price of Progress. General layers, copies, targeting restrictions and other
card interactions also remain open. No M1–M7 completion gate or complete-deck
certification has been granted; corpus reconciliation, full support/admission,
plans, independent match qualification, the Linux client and performance gates
remain unfinished.

## Price of Progress, counter-trigger payment and schema-19 evidence — 2026-11-15

Price of Progress now uses an untargeted instant instruction that snapshots each
player's controlled nonbasic-land count at resolution and applies both damage
amounts before checking for losses. A shared printed-land classification serves
Price, Wasteland and the development policy. Six card tests cover basic versus
nonbasic lands, land categories/zones, payment rejection, Daze returning a dual,
Wasteland responding, countering Price and simultaneous losses. A core test checks
controller rather than owner counting and transactional rollback on overflow.
Two runner tests verify nine fixture recordings, tampering and public-state policy
choices. The policy avoids Price when it would deal no damage to the opponent or
lethal damage to itself; those casts remain legal in the engine.

Two separate synthetic entry-trigger tests reproduced and fixed a panic in the
generic targeted counter-unless-pay path. These triggers now offer the targeted
spell's controller the same resumable mana-payment choice as counter spells and
activated abilities, and do not request payment for a removed target.

Both pinned Java engines execute all nine Price adapter cases. Seven complete
final projections agree. Two preserve XMage losing-player graveyard cleanup;
cast states, pre-loss states, life totals and outcomes agree in all nine cases.
The original Satyr Firedancer suite passes five tests; its multiplayer Price case
is retained with two-player damage-trigger support pending. The original-test
ledger now records 71 XMage cases (including the previously disabled copied-Drake
case) and 138 Forge cases. The inventory has 49 controlled mechanic reviews.

Verification passes 293 Rust tests, 95 Python tests, formatting and strict Clippy.
The refreshed differential suite contains 98 cases, 92 exact final matches and
six explained terminal-cleanup differences; 15 replay manifests bind schema 19.
The current engine source hash is
`5e86bb871a11ddb3c843c27b86fb4197ec7a1c3f114b1a07dd20139e17891292`,
turn-definition hash
`16d2e36ceedd8418b289ec4aa42314a03144c4568a35cc286c0cea68867e7ebf`,
and executable hash
`ae2dcde080040c1c4d2021ae2d616d0d81e57337eb0b2682a4fbc4539f51c3d3`.

All 16 featured main-deck games (9,204 decisions) and four controlled matches
(ten games, 4,040 game decisions) repeat and replay byte-for-byte. Eight game jobs
and four match jobs also agree across one worker, two workers, cancellation/resume
with three workers and standalone execution. Two completed game receipts and one
match receipt survived interruption unchanged. Historical schema-18 comparisons
match all remaining recording fields after excluding only version/source/content
headers; these workloads do not contain Price. Evidence is under
`artifacts/gauntlet-price-games`, `artifacts/gauntlet-price-matches`,
`artifacts/price-regression-projections.json` and
`artifacts/differential/evidence-audit.json`.

Pyrokinesis, Consign to Memory and Karakas still lack development implementations.
Damage prevention/replacement and damage-trigger interactions remain open, as do
full featured-sideboard qualification and all M1–M7 completion gates.

## Pyrokinesis and schema-20 evidence — 2026-11-15

Pyrokinesis now supports {4}{R}{R} payment or exiling another red hand card,
without a life payment and on either player's turn. Its divided-damage prompt
exposes candidates and bounds without enumerating target subsets or partitions.
The committed action and stack retain unique target identities and positive
allocations totaling four, or zero targets as permitted by "any number".
Resolution ignores illegal original targets without reallocating their damage.
The common cost helper also continues to serve existing targeted spells.

Nine card tests exercise normal/alternate costs, color/owner/zone restrictions,
self-pitch rejection, invalid divisions, zero through four targets, friendly and
indestructible targets, target loss, counter-to-exile and Channeler triggers.
Three runner tests verify all eleven fixtures, public-information policy choices,
bounded work, actor privacy, committed allocations, tamper rejection and repeated
schema-20 recordings. The simple policy assigns damage to affordable lethal enemy
targets and avoids friendly-only/zero-target casts.

All eleven shared scenarios execute in the original pinned Java engines and
match their complete selected projections, including nonempty candidate/amount
requests, committed damage allocations, cast state, exile payment and final state.
The original multi-damage suites record seven passed cases and seven upstream
`@Ignore` lifelink cases; all fourteen remain pending Rust interaction translation.
The baseline ledger contains 85 XMage cases (77 passed, eight skipped including
copied Drake) and 138 Forge cases. There are now 50 controlled mechanic reviews.

Verification passes 305 Rust tests, 98 Python tests, formatting and strict Clippy.
The complete differential suite has 109 cases, 103 exact final matches and the
same six explained terminal-cleanup differences. Sixteen replay manifests bind
schema 20. Current engine source hash:
`3111147e97e1fcbc9747a80abd91f3c9024c58556ba695aba07aae6c5ea7d3ba`;
turn-definition hash:
`11bc1e4ec32dbd1cf2cbba2e2aec0d9589fbc5def46a9543a857751d816f36e5`;
executable hash:
`d136c033c4a404e5ca2b7001b088370ba413ec6831d70a125a9be9344b0eeee0`.

All 16 featured games and four controlled matches re-execute and repeat
byte-for-byte. Eight game jobs and four match jobs agree across one worker, two
workers, cancellation/resume with three workers and standalone runs; two game
receipts and one match receipt survived interruption unchanged. Regression against
schema 19 preserves all other recording fields after removing version/hash headers
and the new `priority_prompt.divided_damage_spells` field only when it is empty.
These retained workloads contain no Pyrokinesis; its new cases are separate
mechanic evidence. Proofs are in `artifacts/gauntlet-divided-games`,
`artifacts/gauntlet-divided-matches`, `artifacts/divided-regression-projections.json`
and `artifacts/differential/evidence-audit.json`.

Consign to Memory and Karakas still lack development implementations. Prevention,
replacement, source-dependent damage/lifelink, protection/ward/hexproof/shroud,
changed targets and spell copies still require implementation/qualification.
No complete deck is certified and no M1–M7 completion gate has passed.
