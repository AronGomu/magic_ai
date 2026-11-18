# M07 targeted bot funding

The Generalist can fund targeted, modal, divided-damage and replicate casts
when its ordinary priority decision would pass or activate a mana source.
It uses the staged priority menu and the selected spell's typed engine
prompts. Both come from the decision actor's legal options. The policy
receives the actor's observation and those prompts.

| Announcement | Choices fixed before funding |
| --- | --- |
| Targeted | Legal target and the mana, Phyrexian, or eligible alternative payment. The alternative carries the specific prompted card or land. |
| Modal | Engine mode index and the chosen legal target for that mode. |
| Divided damage | The selected creature identities and exact positive assignments, and the chosen cost. |
| Replicate | The initial target and declared repetitions, capped by the engine prompt and the Generalist's useful-target heuristic. |

A projection checks the locked cost and the ordered mana abilities on a
private copy. The planner fills the exact mana allocation and returns one
ordinary `PayWithManaAbilities` submission. Session applies and records that
action through the same transaction and replay path as any other bot
decision. A directly payable action selected by the ordinary policy keeps
priority over staged search.

The search keeps the existing limits of four priority announcements, 24
payment previews and eight activations per announcement. It uses tap-only
sources that deal no damage. Optional work is charged to the deterministic
decision budget. A cast without a useful legal target or a feasible plan
leaves the next candidate available. If no plan fits, the bot uses its
already selected standalone mana action or pass. Each attempt uses one
preferred target set and cost choice for its candidate. The Phyrexian
heuristic spends up to the prompt's life-symbol allowance, prioritizing
symbols the current pool cannot cover. Replicate proposals keep their
chosen count throughout funding. The fallback can float mana for a later
ordinary cast with a pool-bounded count.

## Evidence and remaining scope

The [targeted bot receipt](targeted-bot-receipt.json) binds the implementation
to project-original game recordings and the exact headless and lint runs.
The scenarios check private selection, deterministic work under hidden-card
perturbation, exact payment and rollback, Session revisions and observations,
and replay verification. The [test focus policy](../TEST_FOCUS_POLICY.md)
governs native validation.

The receipt retains the expanded run and the base comparison for two
legacy divided-damage failures involving zero-target prompts and replay
tamper detection. It also records where the expanded B01 run stopped.

Native-window acceptance and a complete live human session for this
continuation are pending. The [targeted desktop report](TARGETED_DESKTOP_FUNDING.md)
and its receipt retain the earlier app-local evidence. Broader cost and
funding windows, bot funding from destructive or damaging sources,
whole-card and deck qualification, and release qualification remain open
under the [M07 ticket](../../tickets/parallel-implementation/m07-complete-mana-payment-and-compound-cost-transactions.md).
