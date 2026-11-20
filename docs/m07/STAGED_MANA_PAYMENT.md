# M07 staged mana payment

The shared transaction landed on main at `14c9ba5a`. This continuation connects it to live desktop play and the Generalist bot. The [M07 ticket](../../tickets/parallel-implementation/m07-complete-mana-payment-and-compound-cost-transactions.md) remains open.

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

## Live desktop and bot workflows

| Announcement | Desktop | Generalist bot |
| --- | --- | --- |
| Creature and untargeted casts | Choose the card before funding from the hand or a supported exile permission. The query locks the applicable mana cost. | Uses its normal cast preferences and tries staged funding when a candidate needs more mana and the pooled choice would be to pass or float mana. |
| Equip, Fortify, Class and mana-plus-sacrifice | Choose the ability and any target or sacrifice before funding. | Reuses its ordinary target and sacrifice preferences. A rejected plan can be followed by a different candidate. |
| Counter-unless-pay, ward and a taxed momentary Siege cast | Choose to pay, stage mana and confirm. Returning to actions drops the draft and leaves the ordinary decline choice available. | Pays directly from an adequate pool or tries a whole staged payment. Declines when the bounded search finds no plan. |

The live worker keeps the last accepted draft and projected pool together.
Adding or undoing a mana ability produces another revision-checked query. The
board keeps displaying the committed state. A rejected edit or submission
preserves the accepted preview. Back to actions discards the draft. The form
submits the chosen exact allocation and ordered abilities together. Zero-cost
actions use the ordinary submission. An absent object identity and an
unauthorized hidden identity produce the same staged payment error.

The bot only tries tap abilities that neither sacrifice their source nor deal
damage. It prioritizes missing fixed colors and uses engine source order to
break ties. It probes at most four priority announcements, with up to 24
projections and eight activations per announcement. Projections and allocation
consume an allotment of the decision's remaining work budget. Desktop users
can choose additional engine-supported colors, damaging sources, and tap-and-sacrifice sources.
The [funding replacement continuation](FUNDING_REPLACEMENTS.md) covers multiple
sacrifice choices, mandatory damage prevention and redirection, requested
payments and paid cast offers followed by further resolution. It verifies each
funding branch before publishing the private choice. Subsequent instructions
run after funding commits. The [desktop](TARGETED_DESKTOP_FUNDING.md) and
[Generalist](TARGETED_BOT_FUNDING.md) continuations support ordinary targeted,
modal, divided-damage and replicate announcements. Standalone mana activation
remains available at priority.

## Open branches

- [Spell cost modifiers](GENERIC_COST_MODIFIERS.md) compose fixed generic
  adjustments and required colored or colorless increases with name taxes,
  alternatives, free casts and replicate. Colored and colorless reductions,
  variable modifiers, minimum costs and dynamic additional costs remain open.
- The interactive funding evidence covers mandatory single-packet damage and
  sacrifice choices within the documented branch limits. Broader event forms
  and costs with further journal choices still need coverage.
- Full M07 and affected whole-card qualification require their own evidence.
  Historical seals and discrepancy dispositions are retained. Current
  recordings bind the new engine source.

## Validation

The [workflow receipt](workflow-receipt.json) binds scoped Rust checks,
project-original fixture recordings, and worker and app-local checks. The
application-local harness uses its own egui context and AccessKit events with
host display sockets removed under the [test focus policy](../TEST_FOCUS_POLICY.md).
Host-window acceptance and full qualification remain pending. The [transaction receipt](receipt.json) retains the earlier
engine, replay and Session evidence against its original source.
