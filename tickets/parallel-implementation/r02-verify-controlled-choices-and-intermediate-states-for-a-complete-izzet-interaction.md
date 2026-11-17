# R02 — Verify controlled choices and intermediate states for a complete Izzet interaction

## What to build

Extend the existing harness with a missing applicable Izzet interaction that exercises real decisions and controlled randomness end to end.

Execution lane: Reference. Status: bounded acceptance complete after real current-source/native execution; parent review pending. See [R02 report](../../docs/r02/REPORT.md).

## Acceptance criteria

- [x] Select an uncovered required interaction from Q01 and pin initial state, scripted choices, randomness and meaningful checkpoints.
- [x] Run relevant original tests and retain provenance, licenses and disabled/failure dispositions.
- [x] Compare Rust, XMage and Forge legal choices and intermediate projections rather than only final totals.
- [x] Reject stale receipts and tampered results, verify Rust replay, and link follow-up family cases to their card tickets.

## Blocked by

- [Q01 — Audit qualification gaps in the featured Izzet matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)

## Implementation handoff

Selected Q01 CARD02 Bloodstained Mire → CARD28 Thundering Falls → private
surveil keep/mill. Accepted main `4cf7f67` merged before execution. Current-source
schema-42 Rust and both real pinned native engines agree on the selected legal
search candidates, actual choices, activation, entry and final states. Four native
fixture runs and 56 original methods passed. Focused checks: 332 Rust and ten
Python tests, fmt and warning-free Clippy; 17 executed negative guards. The broad
interrupted Cargo attempt remains preserved and grants no full-suite pass.

See the [exact completion receipt](../../data/r02/completion-receipt.json),
[validation index](../../data/r02/VALIDATION.json), and [report](../../docs/r02/REPORT.md)
for commands, source/compiled/JUnit/input/result/replay provenance, licenses,
failed attempts and remaining CARD family gaps. Historical schema-41 evidence
is unchanged. No whole-card/deck or GUI qualification is claimed. BUILD released;
no owned processes at handoff. No main merge or remote PR.

## Parent acceptance — 2026-11-17

Accepted and merged after reviewing actual search/surveil callback projections, current-build/replay provenance, native/original dispositions and negative guards. Parent independently reran all ten focused Python tests and the full `verify_r02_complete.py` completion gate successfully on retained artifacts, including real replay rejection checks. Preserved evidence at `artifacts/r02-completed-20261117/`; original worker paths remain available. This accepts the two bounded interactions only, with no whole-card/deck/privacy or broader branch promotion. Earlier pending-review statements describe historical handoffs.
