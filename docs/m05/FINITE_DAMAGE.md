# M05 finite shields and damage redirection

This continuation starts from accepted main `0ebfb1be`. It uses the local
[2026-11-06 rules](../../data/rules/MagicCompRules-20261106.txt) for CR 120.3–9,
510.2, 614.5, 614.9, 615.7, 615.12, 616.1, and 704.5f–h. The previously accepted
[report](REPORT.md), [event-mechanics continuation](EVENT_MECHANICS.md), Oracle
[pins](pins.json), receipts and recordings retain their historical scope.

| Boundary | Runtime and fixture coverage |
|---|---|
| Finite shields | A resolving targeted effect or instruction can protect a player or damageable permanent through cleanup. Shields can filter by damage-source colors. The affected player or permanent controller allocates a shared balance across simultaneous packets when it cannot cover them all. The engine validates each amount and the exact total. Global prevention bypass leaves the balance intact. |
| Redirection | Full damage packets can be redirected between players, creatures, planeswalkers and battles. Original source identity and colors travel with each packet. Effects are reconsidered at the new recipient, whose controller or affected player makes any new choice. Each effect applies at most once per packet. Leaving the battlefield ends a redirect referencing that identity. A destination that has lost its damageable types is ineligible while those types are absent. |
| Actual damage | The final recipient takes life loss, marked damage, loyalty loss or defense loss as applicable. Combat uses the final packets for lifelink, deathtouch and player-damage triggers. Portions from the same attacker that converge on the same recipient count together. Redirected lethal and deathtouch damage respect indestructibility. Lethal damage still gets marked and the regeneration shield stays available. Zero toughness, zero loyalty and zero defense retain their independent state-based moves. |
| Shared contract | Ordering uses `ChooseReplacement` and allocation uses `AllocateDamageShield` under the same prompt and journal. The journal validates the chooser, accepts only the pending response type, and replays recorded choices against the original action. Damage and shield spending commit after all decisions for the batch. The generalist uses first-offered effect ordering and spends from the first listed packet onward. The desktop decision form accepts a split allocation. |
| Replay | Rules recording schema 46 binds the prompts, actual outcomes and public shield state. Schemas 44 and 45, reordered allocation packets and altered prompts are rejected. Historic wire fields for existing prompts are retained. |

[Core combat tests](../../crates/mtg-core/src/game/combat/tests.rs) and the
[replay](../../crates/mtg-replay/tests/m05_mechanics.rs) and
[runner](../../crates/mtg-runner/tests/m05_mechanics.rs) fixtures use
project-authored mechanics. This earns zero card, deck or original-translation
qualification credit. The M05 acceptance boxes remain open.

Remaining work includes optional and next-instance shields, source-specific
unpreventability, full continuous source last-known information, noncombat
lifelink and deathtouch attribution, partial and excess-damage redirection,
general selection of multiple redirection endpoints, further draw
transformations, broader battlefield-entry and zone replacement priorities,
and the native/original and card-consumer matrices. The fixtures do not establish
graphical or manual acceptance.

## Validation

The [finite-damage receipt](finite-damage-receipt.json) records the tested commit,
exact commands and exits, rules and accepted Oracle pins, source and executable
hashes, and eight fresh recording hashes. Earlier attempts retain the diagnostic
build failure, the interrupted pre-convergence run, and the replay schema
diagnostic regression that was corrected before the final run.

The final checks passed 534 core, card, replay and policy tests, 40 scoped runner
tests, and 17 desktop tests. The desktop run reported eight intentional
child-only fixtures as ignored. Formatting and workspace all-target Clippy with
warnings denied passed, including compilation of the desktop GUI form.

Runtime verification used GUI features disabled, display socket variables unset,
and no graphical or global input. Cargo builds ran serially under the shared
BUILD lock, which was released and checked afterward.
