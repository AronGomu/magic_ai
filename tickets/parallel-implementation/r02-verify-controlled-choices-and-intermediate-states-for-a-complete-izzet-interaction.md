# R02 — Verify controlled choices and intermediate states for a complete Izzet interaction

## What to build

Extend the existing harness with a missing applicable Izzet interaction that exercises real decisions and controlled randomness end to end.

Execution lane: Reference. Status: implementation prepared; native qualification blocked on M01 exclusive BUILD slot. See [R02 report](../../docs/r02/REPORT.md).

## Acceptance criteria

- [x] Select an uncovered required interaction from Q01 and pin initial state, scripted choices, randomness and meaningful checkpoints.
- [ ] Run relevant original tests and retain provenance, licenses and disabled/failure dispositions.
- [ ] Compare Rust, XMage and Forge legal choices and intermediate projections rather than only final totals.
- [ ] Reject stale receipts and tampered results, verify Rust replay, and link follow-up family cases to their card tickets.

## Blocked by

- [Q01 — Audit qualification gaps in the featured Izzet matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)

## Implementation handoff

Selected Q01 CARD02 Bloodstained Mire → CARD28 Thundering Falls → private
surveil keep/mill. Fixtures, pristine native adapters, preparation/original runners,
fail-closed comparison and focused tests are ticket-local. Frozen schema-41 Rust
executes and replays both eight-checkpoint branches; tampered intermediate state
is rejected. Nine Python tests pass. Native builds/originals/current-source Rust
remain pending; no equivalence or whole-card acceptance is claimed. Full commands,
failed attempts, provenance/licenses and CARD family followups are in the report.
