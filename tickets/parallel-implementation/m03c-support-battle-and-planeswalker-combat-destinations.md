# M03C — Support battle and planeswalker combat destinations

Status: implemented and executable validation passed; parent/independent acceptance pending. Owner: M03/P03.

M03C adds explicit identity-bound combat destinations alongside compatible player
attack declarations. See [implementation and validation handoff](../../docs/M03C.md).
[Executed validation](../../docs/M03C_NATIVE.md) includes native intermediate
comparisons and isolated human forms. Parent acceptance remains pending; no cards
or decks qualified. The full-M03 blocker is not closed.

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

## Parent-review follow-up (prepared tooling; historical)

Prepared V2 intermediate native/Rust combat comparison and strict receipt,
source/archive, JUnit, input, compiled artifact and replay gates; see
[trace handoff](../../docs/M03C_TRACE.md). The first two original branches compare
actual declarations/identities, protector/defender, legal blocker sets/accepted
blocks, damage events and pre/post damage/SBA state. Third original is a narrowly
source-backed illegal-script discrepancy with captured predicate/atomicity
requirements, not an original pass. 34 non-native tests pass; native/GUI/replay
execution remains pending (M03B owns BUILD). No whole-card/M03D credit.

## Executed integrated validation

See [final handoff](../../docs/M03C_NATIVE.md) and
[exact receipt](../../docs/m03c-native-validation.json). Accepted Veil and M03B
`273c0060` are integrated. The broad workspace passed 744 tests before the final
Clippy-style and GUI-label corrections; final affected packages passed 311 tests
and final isolated GUI targets passed 34 tests. Two battle attack originals match
actual intermediate Rust/native traces; the third's actual illegal-script
silent-rejection behavior is narrowly documented, without Rust original credit.
16 executed-evidence mutations are rejected. GUI-feature all-target Clippy, fmt
and 37 M03C non-native tests pass. All failures and frozen binaries are retained.
No executable check is pending; parent review/disposition approval remains. BUILD
is released. No card/deck/M03D qualification or unapplied retrospective proposal.

## Parent acceptance — 2026-11-17

Accepted and merged after source review of destination validation, protector/blocker routing, destination removal on control/zone changes, damage/trample assignment and human/bot forms. Independently verified every indexed source/input/evidence/failure hash, ran all 37 M03C Python tests and reran the strict native/Rust intermediate comparator successfully. Accepted the source-backed third-original silent-rejection disposition with zero Rust translation credit; the two actual attack originals retain their bounded comparison credit. Complete worker evidence preserved at `artifacts/m03c-completed-20261117/`; parent comparator receipt remains in the worker evidence directory. Full M03/M03D and whole-card/deck qualification remain open. Earlier pending-review reports are historical.
