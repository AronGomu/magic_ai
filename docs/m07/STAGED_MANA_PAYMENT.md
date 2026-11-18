# M07 staged mana payment

This implementation advances the generic payment slice from main `5fd3c95c`. The [M07 ticket](../../tickets/parallel-implementation/m07-complete-mana-payment-and-compound-cost-transactions.md) remains open for the branches below.

| Window | Entry points and payment behavior |
| --- | --- |
| Cast | Targeted, modal, divided-damage, replicate, creature and untargeted casts use their usual legality checks and cost computation. Named taxes use the announced base or alternative and are locked before funding. Replicate repetitions enter the total before the tax. |
| Activate | Equip, fortify, Class levels and supported mana-plus-sacrifice activations use the same funding path. The source, targets and timing are checked as part of the activation. A permanent spent on funding cannot be sacrificed again, and a tap cost still requires an untapped, eligible source. |
| Resolve | Explicit mana payments for counter-unless-pay and ward, and the momentary Siege cast if it owes mana, can use staged funding. The resolution actor remains the payer. Declining uses the existing resolution choice and can discard an unsubmitted draft. |

A caller builds the ordinary action with mode, target, alternative, life-symbol
selection and repetitions already chosen, as applicable. It can send
`Query::ManaPayment` with that action and an ordered list of mana activations.
The query disregards the supplied final mana allocation. It returns the locked
cost, the projected pool and remaining sources using a private copy of the
current game. The shared session checks the actor and revision on every query
and submission. To commit, send `Action::PayWithManaAbilities` with the same
announcement, the exact allocation and the ordered activations. The normal
action transaction recomputes and validates everything. Abandoning a query
requires no action and spends nothing.

Funding runs immediate abilities with current control, readiness and mana
choices. The engine refreshes continuous effects between activations without
passing priority or running state-based actions. Invalid colors, reused
sources, insufficient or excessive allocations, stale objects and invalid
compound costs roll back the entire submission. Submitted nonmana cost moves
can use the existing replacement journal. A replacement prompt for such a
move carries its cost identity, while a resolution or damage event retains
its ordinary effect identity. Life paid for alternatives, Phyrexian symbols,
fetches and resolution choices uses one validator. A legal last-life payment
finishes the action before the normal loss check.

The pinned Comprehensive Rules in the [validation receipt](receipt.json) cover
the basis for this sequence. See 118.3, 118.8–11, 601.2f–h, 602.2b, 605.3a,
608.2g, 704.5a and 734.1. The pinned Oracle corpus identifies the existing
real-card regression subjects. New fixtures use project-original definitions.

## Open branches

- General cost increases and reductions beyond the existing name-based tax,
  alternative, free-cast, replicate and symbol-allocation models. General
  reductions, variable costs, other additional-cost families and distinct
  pre-funding hybrid announcements remain open.
- Funding mana abilities that require interactive replacement choices during
  the activation fail closed. Deterministic replacements are supported.
  Choices on subsequent cost movements use the existing replacement flow.
- The session query and submit protocol supports staging. Desktop forms and
  bot policy still use their existing pool-first workflows for priority
  actions. Legacy resolution actions can commit individual mana activations.
  Graphical acceptance remains pending.
- Full M07 and affected whole-card qualification require their own evidence.
  Historical seals and discrepancy dispositions are retained as historical
  evidence. Current recordings bind the new engine source.

## Validation

Engine, replay, shared Session and desktop worker IPC checks used no graphical
surface or input injection. The harness unset `DISPLAY`, `WAYLAND_DISPLAY`
and `WAYLAND_SOCKET` and used the project serial BUILD lock. GUI code was
compiled by Clippy. The [test focus policy](../TEST_FOCUS_POLICY.md) governed
the run. The receipt lists the retained build logs, failed fixture attempts,
source and content hashes, and paired fresh replay recordings.
