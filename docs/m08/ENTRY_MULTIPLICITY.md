# M08 entry trigger multiplicity

`AdditionalEntryTrigger` adds one occurrence of each matching permanent-entry
ability. Its entrant filter uses the effective types of the entering
permanent. Its controller filter compares the controller of the triggered
ability's permanent to the controller of the modifier. A modifier must be on
the battlefield with its printed abilities. Multiple modifiers add one
occurrence each (CR 603.2d).

The entry replacement journal completes its choices before the batch commits.
Trigger detection then uses the whole committed battlefield, so a modifier
entering in that batch can affect all its entrants. Entry suppression takes
precedence. Every occurrence reaches the normal priority boundary with an
independent trigger identity. The existing APNAP, controller ordering, target
selection, and ability countering paths handle those identities
(CR 603.3a–d, 603.6a, 603.10). Removing a modifier after detection leaves the
queued occurrences intact.

The core fixture varies entry order and checks an entering modifier's current
controller, a nonmatching entrant filter, a simultaneous suppressor, and
ability removal. The replay fixture resolves two journaled copy-entry choices
for a simultaneous two-token event. Both observers see the tokens only after
the choices finish. The active player orders two entry and two draw triggers.
The nonactive player orders six targeted entry triggers from two entrants and
two additive modifiers, chooses each target, and loses only the trigger that
the active player counters. The fixture verifies deterministic replay and
definition content binding.

All 442 focused headless tests passed, as did formatting and workspace
all-target Clippy with warnings denied. The 47 prior recordings matched across
case and recording schemas, content hashes, and all checkpoints. The current
verifier rejected a recording bound to the base engine. The optional workspace
sweep was stopped during the unrelated M02 session test. Its partial log is
preserved.

Validation ran with display sockets unset. GUI targets were compiled for
Clippy. The receipt pins the source, toolchain, recording, rules and Oracle
inputs. The serial BUILD release probe passed.

## Remaining M08 scope

Token creation replacement, trigger multiplicity for other event families,
one-or-more and intervening-if watchers, broadly optional triggers, extra
turns and skipped upkeeps, native comparison, and desktop acceptance remain
open. The project-original fixtures provide generic engine evidence. Whole-card
qualification and historical discrepancy dispositions retain their existing
status.

[Validation receipt](entry-multiplicity-receipt.json)
