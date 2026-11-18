# M05 shared event mechanics continuation

This batch starts from accepted main `94402ba7e4b53cd26b9e040431bbb211fff28a6c`.
Runtime and fixture source is in `74c7d25a9465a06075a7e02d538d1421fb574f65`.
The [previous M05 report](REPORT.md), comparison, pins, receipts and historical
recordings retain their original meaning. This batch earns zero card, deck or
original-translation qualification credit.

| Boundary | Implemented behavior |
|---|---|
| Shared decisions | The same `ChooseReplacement` action and journal serve damage, draw, destruction and zone prompts. The damaged player, the affected permanent's controller, or the hidden card's owner chooses as applicable. Simultaneous recipients are prompted in active-player/nonactive-player order. Suspensions replay from the pre-action snapshot and validate each recorded prompt and effect. |
| Damage | Source-aware prevention and the existing bypass compose with per-event static reduction and doubling. Each applicable effect can modify a damage event once. A zero result ends the event. Combat, divided damage and simultaneous player damage plan choices before committing damage. Actual damage continues to drive lifelink, deathtouch and combat-damage triggers. |
| Regeneration | A resolving spell or ability creates a shield for a specific battlefield identity. Explicit destruction and lethal/deathtouch state-based destruction can consume one shield before the inner graveyard move. Regeneration taps the permanent, clears damage and removes an attacker or blocker from combat. Cleanup and departure expire shields. Independent zone moves, such as zero toughness, still occur. Explicit destruction can prohibit regeneration. |
| Draw and zone changes | A draw can become a skip or mill, including on an empty library. A mill uses the existing mill and graveyard path. A replaced draw emits no draw event. Independent library-to-hand puts and battlefield-to-hand moves can be redirected to face-up exile. Actual draws retain their own route and the existing fetch/shuffle/tapped-entry paths are retained. |
| Replay and host | Schema 45 records the generalized prompts and observer-visible shields. Replay rejects schema 44 and tampered prompts. Legacy zone prompt JSON retains its object/from/destination fields. The runner and desktop still use the shared replacement action. |

The [synthetic replay fixtures](../../crates/mtg-replay/tests/m05_mechanics.rs)
exercise order-dependent amounts, both observations, serialized suspensions,
wrong-seat and invalid choices, lethal regeneration, an empty replaced draw,
nested mill/graveyard decisions, and draw versus put/bounce routing. The
[runner fixture](../../crates/mtg-runner/tests/m05_mechanics.rs) uses the
generalist host for a sacrifice cost followed by damage and a loss check. Core
checks cover first-strike deathtouch, combat removal and cleanup.

The remaining M05 gaps include finite or optional damage shields, allocation
across simultaneous sources, damage redirection, source-specific unpreventability,
full continuous source LKI, other draw transformations, general battlefield-entry
and zone replacement priorities, and full native/original and card-consumer
matrices. The development policy selects the first offered effect deterministically
and has no strategy for choosing among the new effects.

The local [2026-11-06 rules](../../data/rules/MagicCompRules-20261106.txt) were
used for CR 101.4, 120.3, 121.4–6, 614.5, 614.7–8, 615.6–7, 616.1,
701.8, 701.19, and 704.5f–h. The examples use project-original definitions.
Registered-card regression inputs retain the [accepted Oracle pins](pins.json).
The batch uses those local inputs without a new Oracle download or native build.

## Validation

The [continuation receipt](event-mechanics-receipt.json) indexes the exact
commands, exit codes, source and executable hashes, and recording hashes.
Attempt directories retain failed diagnostic builds as well as successes.
Runtime tests ran with GUI features disabled, display socket variables unset,
and no graphical or global input. The GUI decision form was included in the
Clippy compile. There was no graphical execution or manual acceptance.

The current-source checks passed 515 core, card
and replay tests, 36 scoped runner tests, and
17 desktop tests. The desktop supervisor has
8 intentional child-only fixtures. Formatting
and all-target Clippy with warnings denied passed. The exclusive serial BUILD
lock was released and verified available.
