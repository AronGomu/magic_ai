# M03C — Support battle and planeswalker combat destinations

Status: implemented for review; native/GUI/original acceptance pending (M03B owns BUILD). Owner: M03/P03.

M03C adds explicit identity-bound combat destinations alongside compatible player
attack declarations. See [implementation and validation handoff](../../docs/M03C.md).
Native compilation/execution and human form acceptance remain pending; no cards
or decks qualified. Six non-native comparator tests pass; Rust/Java checks are
prepared, not run. The full-M03 blocker is not closed.

Implement identity-bound defending permanent selection, battle protector as the
relevant defending player (310.9), prohibit a protector attacking its battle,
route blockers by protector/controller, and use ordinary loyalty/defense damage
and trigger/SBA machinery at simultaneous combat-damage boundaries. Apply
310.11 protector repair only when a battle is not being attacked. Current M03A
can repair unconditionally because its combat cannot yet attack any battle;
that assumption must be removed with this ticket. Preserve existing player
attacks, multiplayer is not implied in this two-player engine.

Acceptance requires shared bot/human forms, invalid-destination atomicity, stale
identity/control changes, both observations/replay and pinned actual battle
attack originals with their real companions. Native tests and any graphical
acceptance follow `docs/TEST_FOCUS_POLICY.md`; no host focus/input changes.

## Blocked by

- [M03A](m03a-validate-spell-damage-target-state-domain.md)
- [P03](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Blocks

- [M03](m03-support-planeswalker-and-battle-damage-targets.md)

## Parent-review follow-up

Prepared V2 intermediate native/Rust combat comparison and strict receipt,
source/archive, JUnit, input, compiled artifact and replay gates; see
[trace handoff](../../docs/M03C_TRACE.md). The first two original branches compare
actual declarations/identities, protector/defender, legal blocker sets/accepted
blocks, damage events and pre/post damage/SBA state. Third original is a narrowly
source-backed illegal-script discrepancy with captured predicate/atomicity
requirements, not an original pass. 34 non-native tests pass; native/GUI/replay
execution remains pending (M03B owns BUILD). No whole-card/M03D credit.
