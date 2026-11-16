# C03 — Publish the full selected-card dependency backlog

## What to build

Turn the reconciled selected pool into an executable one-card-per-Oracle backlog for parallel implementation and qualification.

Execution lane: Corpus and card. Status: proposed; implementation and qualification must be checked against the active checkpoint.

## Acceptance criteria

- [ ] Create or reuse exactly one Markdown card ticket per selected Oracle identity, including implemented cards awaiting qualification.
- [ ] Include pinned abilities, source-list usage, existing evidence, explicit mechanic/token dependencies and end-to-end acceptance.
- [ ] Create missing reusable mechanic tickets and real linked blocker edges; record provisional candidates separately.
- [ ] Prioritize nearest complete matchups and high-fan-out primitives; choose the next matchup and link its qualification ticket.
- [ ] Add every required card/mechanic/deck prerequisite to A01 before it becomes ready; generating the backlog does not certify the cards.

## Blocked by

- [P01 — Reconcile card implementation and qualification coverage](p01-reconcile-card-implementation-and-qualification-coverage.md)
- [P02A — Expand deterministic family registration alongside current registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)
- [S02 — Freeze the selected card pool and its legality dependencies](s02-freeze-the-selected-card-pool-and-its-legality-dependencies.md)
