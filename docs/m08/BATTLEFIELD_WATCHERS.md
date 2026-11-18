# M08 battlefield entry and draw watchers

A permanent definition can register `BattlefieldWatchers` for entry and
successful draw events. The watchers use the effective definition, apply only
while the source is on the battlefield with its printed abilities, and capture
its current identity and controller. The existing creature and token watcher
lists also apply, in their original order. Each matching entrant or draw
produces a separate ability. The existing instruction and targeted trigger
paths provide the effects and choices.

## Engine audit

| Area | Behavior at `1ba707ce` and scope of this slice |
| --- | --- |
| Trigger batching | Cast, entry, draw, delayed upkeep, and other event hooks queue triggers. The priority boundary completes resolution and checks state-based actions before stacking them. The active player orders their own group first, then the nonactive player orders theirs. Target selection preserves individual trigger IDs. This slice uses those same queues and actions (CR 603.2c, 603.3a–d). |
| Entry suppression | Replacement planning sees the pre-entry battlefield. Entry detection sees the whole committed batch and uses the entrant's effective types. A creature-entry suppressor on a simultaneous entrant can stop other creature-entry triggers in that batch. The existing suppression gate now also covers entry watchers registered on noncreature sources. Noncreature entrants and cast triggers follow their existing rules. Changing a suppressor later cannot change an already queued or stacked trigger (CR 603.3, 603.6a, 603.10). |
| Token lifecycle | Both token creation instructions use the entry planner. A batch creates all newcomers before trigger detection. The single-token instruction can offer a source attachment during resolution if legal. Departures use fresh zone identities and collect death triggers from the pre-move battlefield. The state-based action loop removes departed tokens and repairs attachments (CR 111.2, 111.7–8, 603.10a, 704.5d). |
| Delayed upkeep | The delayed trigger keeps its recorded source and controller and queues at the first subsequent upkeep the turn engine reaches with a later turn number. The existing ordinary-turn Bauble cases cover the look, countering the activation, and countering the delayed draw. |

Project-original fixtures use a noncreature artifact and enchantment to watch
two tokens entering together and two draws during the same resolution. In the
unsuppressed case the active player orders four abilities, then the nonactive
player orders and targets two independent abilities. Countering one leaves
the other on the stack. The suppressed case still sees both tokens enter, both
draw triggers queue, and a subsequent land trigger resolve. Both observations
agree on public objects and keep the drawn cards private to the drawer. A
separate engine fixture covers a noncreature observer entering in the same
batch and a continuous effect removing its printed abilities.

The watcher metadata is included in the replay content hash and omitted when
empty. The engine fingerprint already covers the changed source modules.
Historical recordings keep their original fingerprint and verifier.

## Headless validation

382 core and replay tests and 13 focused runner tests passed. The earlier
runner pass also passed all 27 self-play tests. Formatting and all-target
Clippy with warnings denied passed. All 45 Bauble, Channeler, Cutter, entry,
flash, replicate, and Class replays retained their full checkpoints and
content hashes. Each verified with its own source fingerprint, and the
current verifier rejected a base recording. The receipt pins the source,
executables, rules, Oracle inputs, replay files and logs, including the
fixture setup and lint failures. The serial BUILD release probe passed.

## Open scope

Token-creation replacement and multiplication (CR 614.16), trigger
multiplication (CR 603.2d), one-or-more and intervening-if watchers, broadly
optional triggers, and extra turns or skipped upkeeps remain outside this
slice. Native comparison and desktop acceptance remain pending. The project-
original fixtures provide generic engine evidence. Whole-card qualification
and historical discrepancy dispositions retain their existing status.

[Validation receipt](battlefield-watchers-receipt.json)
