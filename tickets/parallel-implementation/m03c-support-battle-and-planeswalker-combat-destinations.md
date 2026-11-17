# M03C — Support battle and planeswalker combat destinations

Status: proposed; explicit unimplemented full-M03 domain blocker. Owner: M03/P03.

Current attack declarations target only the opposing player. M03A's protector
state and spell damage do not make battles/planeswalkers attackable.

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
