# M07 replacement choices during staged funding

This continuation starts from `567ce53c`. A staged cast or activation at
priority can pause for mandatory replacement choices when the payer
taps and sacrifices a mana source and competing effects would exile it instead
of sending it to the graveyard. The shared replacement prompt identifies the
public source, affected player and sacrifice cost.

Before opening the prompt, the engine tries each offered answer on a private
copy of the pre-action snapshot. The bounds are eight options per choice and
128 branch projections per proof. Each branch must allow the exact submitted
allocation to complete. A failed branch rejects the submission before either
seat observes a partial payment. Each subsequent funding prompt is proved from
the same saved snapshot and the journal choices already submitted.
While waiting, both board views remain at the pre-action state and only the
chooser receives the prompt. A valid reply reexecutes the original submission
from the saved snapshot using the chosen journal entry. Priority stays closed
until that transaction completes.

A staged query still ignores the submitted mana allocation. It returns the
locked cost, pool and remaining mana sources only if all options yield the same
projection. Queries run on copies and publish no prompt or journal entry.
Hybrid payments still use the exact allocation supplied with the announcement.
For rules context, see CR 601.2f–h, 605.3a, 616.1 and 734.1 in the
[pinned Comprehensive Rules](../../data/rules/MagicCompRules-20261106.txt).

## Resolution-time funding

The same journal supports the final payment choice of a resolving spell or
ability, including counter-unless-pay, ward, and the supported momentary Siege
and card-copy casts. Each offered sacrifice replacement is checked against the
entire submitted funding plan and exact allocation. The payer receives the
prompt while both seats keep their pre-payment observations. Priority stays
closed, including when the payer differs from the resolving spell's controller.

Once funding and payment succeed, a separate event at the end of resolution
can use the ordinary journal. For example, moving the resolving spell from the
stack to the graveyard has no cost marker and its controller chooses the
replacement. The journal reexecutes from the saved snapshot with the ordered
answers, so mana production, incidental damage and payment each affect the
committed game once. Session revision checks cover both choices. See CR 118.11,
605.3a, 608.2g and 608.2n in the pinned rules.

## Remaining ordering constraints

The journal normally pauses at the proposed event, before later activations
and the final payment check. Publishing that pause for unrestricted funding
could expose partial effects and leave a valid reply unable to complete the
submitted action. Direct requested mana payments validate each branch through the allocation
check. Projections stop there, before subsequent instructions can read hidden
cards or consume randomness. The ordinary resolver runs those instructions
after the last valid funding choice. Paid Siege offers and card-copy casts
use the same boundary after the engine validates and places the offered cast,
before it advances the outer resolver. A resolution payment that offers
a standalone mana activation can still use that action and then pay from the
pool.

## Evidence

The [validation receipt](funding-replacements-receipt.json) binds the source,
rules and Oracle inputs, headless tests and Session replay artifacts. The
project-original Session fixture exercises two hybrid allocations and two
exile outcomes, wrong-color and excessive allocations, hidden and absent
identities, late invalid mana sources, chained choices, and stale, invalid and
wrong-seat responses. It compares the live observations against ordinary
engine actions and verifies the replay including the pending prompt. The
older resolution regression exercised the standalone fallback.

The [resolution validation receipt](resolution-funding-replacements-receipt.json)
covers both sacrifice outcomes through Session and ordinary replay, with the
payer and resolving spell controller on different seats. It also covers the
later effect replacement, stale revisions, invalid allocations and choices,
duplicate activation, unchanged views while waiting, the taxed Siege and
card-copy windows, and the standalone fallback when instructions remain.

The checks used no display, desktop workspace or global input. Strict Clippy
compiled the desktop GUI targets. Graphical acceptance and full M07 and
whole-card qualification remain open.

## Multiple funding choices

The priority funding fixture now sacrifices two sources in the same
transaction. It checks both orders of exile replacement selection, rejects
an invalid answer at each prompt, compares both observers against the original
board, and verifies that the cast reaches the stack after the second answer.
The same fixture submits both choices through Session, rejects malformed,
stale and wrong-seat replies at each step, and records the second prompt
with the unchanged board views. Replay verifies the complete game and rejects
a substituted second answer. Both multiple-choice recordings reproduced
byte for byte in two headless runs under the shared BUILD lock. Logs and
recordings are in `artifacts/m07-multiple-funding-session-uNPg3R/`.

The headless checks ran under the shared BUILD lock. The two funding tests,
one payment replay test, nine card-copy tests, formatting and strict all-target
Clippy for core and runner passed. The initial test build failed on an incorrect
accessor name. The initial log and passing reruns are preserved in
`artifacts/m07-funding-tree-1uxlMf/`.


## Damage from a staged mana ability

Competing mandatory prevention and redirection for a single damage packet
now use the same funding journal as sacrifice. The prompt identifies the
public mana source and the current affected player. It has no zone-cost
marker. The proof walks the complete offered choice tree before publishing a
prompt. The staged payment still uses the validated mana allocation in every
branch.

The core regression exercises prevention and redirection to the opposing
player. It verifies the unchanged board views before submission, wrong-seat
rejection, and the resulting tapped source, damage, spent mana and spell on
the stack. Logs are in `artifacts/m07-damage-funding-otQm6B/test.log`.
The Session fixture casts a spell to establish the replacement effects, then
exercises prevention and redirection with either seat paying. All four
recordings reproduced byte for byte. The payer alone receives the prompt,
wrong-seat and stale submissions leave the pending transaction unchanged,
and the verifier rejects a substituted replacement answer. The two headless
test runs and strict runner Clippy are in
`artifacts/m07-damage-session-NLvh90/test.log`. The separate resolution suffix check is below.


## Resolution payment followed by a draw

The payment replay regression now funds the response with either sacrifice
replacement, keeps both views unchanged while waiting, and draws exactly one
private card after the choice commits. Both branches execute and verify as
ordinary rules replays. The existing terminal-payment Session fixtures still
pass. The focused test and strict Clippy logs are in
`artifacts/m07-resolution-suffix-e07Z1e/retry.log`. The initial compile log
retains the fixture's invalid attempt to clone the game.


## Offered cast followed by a draw

The card-copy regression covers both a terminal offer and a copy followed by
a private draw. Both keep the board unchanged while awaiting the sacrifice
choice, preserve the copied spell's targets and payment, and verify the
resulting replay. The outer spell's later graveyard replacement remains an
independent effect prompt. The funded Siege and direct payment regressions
exercise the other entry points. Headless test and Clippy logs are in
`artifacts/m07-offered-cast-suffix-HusOys/`.
