# M05 optional replacement consent and damage source attribution

This continuation starts from accepted main `8fcb1e09188d9f9ace70724d341c5f963c22d2bc`.
The [validation receipt](optional-replacements-receipt.json) binds the tested
commit, checks, executables and recordings to the local
[2026-11-06 Comprehensive Rules](../../data/rules/MagicCompRules-20261106.txt) and
[accepted Oracle pins](pins.json). The [entry and zone](ENTRY_ZONE.md),
[finite damage](FINITE_DAMAGE.md), [event mechanics](EVENT_MECHANICS.md) and
[original](REPORT.md) reports retain their historical scope.

| Boundary | Implemented behavior |
|---|---|
| Optional replacement journal | The affected player first orders competing effects with `ChooseReplacement`. Once an optional effect is selected, or if it is the sole candidate, the journal asks for a separate `ConfirmReplacement` response. The engine checks the actor, response type and selected effect ID before replaying the original action. Both acceptance and decline are journaled against the complete prompt. |
| Draw producer | `MayReplaceDraw` lets the pending drawer choose whether to apply one of the supported draw transformations. Declining uses that effect's one opportunity for the pending draw, even if a later effect changes the drawer. Remaining effects are reconsidered. A subsequent draw gets a fresh decision. Accepting can replace an empty draw; declining a genuine empty draw loses at the next state-based action check after resolution. The prompt is built before inspecting the library. |
| Hosts and replay | The runner's generalist orders the first offered effect and declines consent. The desktop form exposes both responses and the live worker uses the same action and revision checks over IPC. Opposing frames omit the prompt and hidden card faces remain private until revealed by the resulting game action. Schema 48 records and verifies prompt state and responses, checks both observations, and rejects schema 47. |
| Damage attribution | Combat and noncombat damage use the final packets for lifelink and deathtouch. Battlefield departures capture the source's colors, controller and supported damage traits in the pre-move state, including equipment grants. These snapshots are retained while an ability or delayed trigger refers to the departed identity. Redirection preserves source attribution. |
| Source-specific unpreventability | `ThisDamageCantBePrevented` follows the source's packet through redirection and respects removal of the printed ability before departure. The supported prevention effects have only a damage-prevention result. They leave unpreventable packets and shield balances unaffected, including in simultaneous batches with preventable damage. Damage doubling and redirection remain applicable. |

Relevant rules include CR 113.7a, 120.3, 121.6, 614.5, 614.11, 615.12,
616.1, 702.2 and 702.15. The new producer and damage scenarios use project-original
synthetic definitions. The [replay checks](../../crates/mtg-replay/tests/m05_mechanics.rs)
cover lone and competing effects, empty-library outcomes, private draws,
invalid replies, tampering and damage from a sacrificed source. The
[runner](../../crates/mtg-runner/tests/m05_mechanics.rs) checks policy submission.
The [desktop test](../../crates/mtg-desktop/tests/m05_live.rs) drives a real
worker through both choices and tests stale and invalid replies plus observer
frames. The [planner test](../../crates/mtg-core/src/game/prevention.rs) checks that
finite shield allocation excludes unpreventable packets in a mixed batch.

## Remaining M05 scope

- Entry-copy and back-face or DFC replacement ordering, arbitrary self-replacement
  producers, and the other entry combinations listed in the entry and zone report.
- General event routing and zone coverage, including cost-dependent optional
  producers such as dredge, changes to whole draw instructions, follow-up actions
  tied to the drawn card, generalized move destinations and linked exile.
- Optional or next-instance shields, prevention with secondary effects,
  broader source prohibitions and last-known information outside the supported
  battlefield damage path, and partial or excess-damage redirection.
- Fresh exact-native comparisons, original translations, and full per-card and
  per-deck consumer qualification. The M05 acceptance boxes stay open.

## Validation scope

All runtime checks used headless processes with GUI features disabled and display
socket variables unset. The desktop test used worker IPC. The GUI decision form
compiled under strict Clippy. No graphical or manual acceptance was exercised.
The receipt retains diagnostic attempts separately from the final checks.

The final source passed 547 core, card, policy and replay tests, 34 focused
runner tests, and 24 desktop tests. The desktop selection intentionally skipped
the long featured-match presentation regression and reported 16 child-only
fixtures as ignored across the two supervisor harnesses. Formatting and strict
workspace all-target Clippy passed. The receipt indexes 20 fresh schema-48
recordings and the serial BUILD release check.
