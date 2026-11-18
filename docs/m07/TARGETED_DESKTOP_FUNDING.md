# M07 targeted desktop funding

At priority, the desktop offers legal targeted, modal, divided-damage and
replicate cast announcements before mana reaches the pool. It gets the legal
targets, modes, alternative candidates and repetition limits from the same
engine prompts that the pooled workflow uses. Ordinary timing, cast
permissions and targeting rules still apply. The staged repetition limit
reflects the engine's cost model, so the player can declare repetitions
before funding them.

| Announce | Choices retained through payment |
| --- | --- |
| Targeted spell | Target, eligible alternative cost and card or land, or supported Phyrexian life-symbol choices |
| Modal spell | Selected mode and its target |
| Divided damage | Target identities and positive assignments totaling the required damage, plus the chosen cost |
| Replicate | Original target and declared number of additional payments |

The worker calls the revision-checked `Query::ManaPayment` with the
announcement and the ordered mana abilities. Confirm fills the exact
allocation and submits one `Action::PayWithManaAbilities`. Zero-mana
announcements submit the ordinary cast action. The engine locks the total
before funding and validates the full cast on submit. Standalone mana remains
available from the priority menu.

Undo changes only the staged abilities. Edit announcement discards that
funding projection and returns to the same form with its selections.
Back to actions drops the entire draft. Successful submission or a revision
change clears the old form. The board and other seat's observation remain at
the committed state while funding is staged. The worker checks the revision
on every query, edit and submission. The staged cast queries give the same
error for an absent identity and an unauthorized hidden card.

## Evidence and open scope

The [validation receipt](targeted-desktop-receipt.json) records the source,
pinned inputs, commands, logs and offscreen artifacts. Project-original
fixtures cover a targeted Phyrexian cast, a modal cast with an unavailable
mode, a taxed return-land alternative for divided damage, and two replicate
repetitions. The fixtures compare both views before and after confirmation
against the Session and record the exact announcement and staged abilities.
The app-local harness uses AccessKit events inside an isolated egui context
and renders to a WGPU texture with no display surface.

Targeted bot funding, host-window acceptance, the remaining cost and funding
windows in the [M07 ticket](../../tickets/parallel-implementation/m07-complete-mana-payment-and-compound-cost-transactions.md),
and whole-card and deck qualification remain open. Earlier receipts,
historical seals and discrepancy decisions remain part of the evidence.
