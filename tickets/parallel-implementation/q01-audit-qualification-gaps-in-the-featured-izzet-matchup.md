# Q01 — Audit qualification gaps in the featured Izzet matchup

## What to build

Turn the existing featured main decks and full registered sideboards into a precise qualification checklist.

Execution lane: Card and reference. Status: audit implemented; parent review pending. No card/deck qualification granted.

## Acceptance criteria

- [x] Audit every ability and relevant interaction for all 32 distinct registered card names against pinned text.
- [x] Attach existing evidence and remaining gaps to each corresponding card ticket.
- [x] Create explicit mechanic prerequisites and blocking edges for missing primitives before those card tickets become ready.
- [x] Confirm Izzet is the shortest credible first matchup or document a better scoped choice without reducing acceptance requirements.

## Blocked by

- [P01 — Reconcile card implementation and qualification coverage](p01-reconcile-card-implementation-and-qualification-coverage.md)

## Audit delivery

See [Q01 report](../../docs/coverage/Q01.md) and [all 32 card checklists](../../docs/coverage/q01/CARDS.md). M03–M09 record partial/missing primitive prerequisites with reciprocal blocking edges in every affected CARD ticket; M01/M02 and P03/P02A ownership are retained. Pinned-source/evidence hashes, original candidates, retained discrepancies and all 20 alternative-deck coverage counts are in `artifacts/q01-audit/accepted/audit.json`. Six focused tests and deterministic reproduction are recorded in the report. No native run or qualification promotion.
