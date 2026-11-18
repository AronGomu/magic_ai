# M07 replacement choices during staged funding

This continuation starts from `567ce53c`. A staged cast or activation at
priority can pause for a single mandatory replacement choice when the payer
taps and sacrifices a mana source and competing effects would exile it instead
of sending it to the graveyard. The shared replacement prompt identifies the
public source, affected player and sacrifice cost.

Before opening the prompt, the engine tries each offered answer on a private
copy of the pre-action snapshot. The bound is eight options for one choice.
Each answer must allow the exact submitted allocation and the rest of the
action to complete without a further transaction-journal decision. A failed
branch rejects the submission before either seat observes a partial payment.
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

## Remaining ordering constraints

The journal normally pauses at the proposed event, before later activations
and the final payment check. Publishing that pause for unrestricted funding
could expose partial effects and leave a valid reply unable to complete the
submitted action. Multiple journal choices need validation across combinations,
and resolving effects can continue into library or other hidden information
after funding. This slice rejects those cases before a funding prompt opens.
Interactive damage replacements during funding also remain outside this slice.
An ordinary standalone mana activation still uses the existing replacement
flow. A resolution payment that already offers a separate mana activation
can continue through that action and then pay from the pool.

## Evidence

The [validation receipt](funding-replacements-receipt.json) binds the source,
rules and Oracle inputs, headless tests and Session replay artifacts. The
project-original Session fixture exercises two hybrid allocations and two
exile outcomes, wrong-color and excessive allocations, hidden and absent
identities, late invalid mana sources, chained choices, and stale, invalid and
wrong-seat responses. It compares the live observations against ordinary
engine actions and verifies the replay including the pending prompt. The
resolution regression exercises the standalone fallback.

The checks used no display, desktop workspace or global input. Strict Clippy
compiled the desktop GUI targets. Graphical acceptance and full M07 and
whole-card qualification remain open.
