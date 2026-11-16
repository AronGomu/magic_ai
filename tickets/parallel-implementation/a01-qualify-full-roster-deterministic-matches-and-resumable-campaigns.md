# A01 — Qualify full-roster deterministic matches and resumable campaigns

## What to build

Demonstrate release-wide legal play using all selected registered main/sideboard cards and simple archetype plans.

Execution lane: Integration. Status: proposed; implementation and qualification must be checked against the active checkpoint.

## Acceptance criteria

- [ ] Attach every required selected card, mechanic, deck-plan and matchup ticket as a blocking dependency before starting final qualification.
- [ ] All selected cards and applicable upstream cases meet their reviewed acceptance matrix.
- [ ] Full-roster campaigns cover paired seats, complete matches, sideboarding, worker counts and resume with complete trace equivalence.
- [ ] No required rule discrepancy or unexplained disabled/failing case remains; all jobs and technical incidents are accounted for.

## Blocked by

- [S02 — Freeze the selected card pool and its legality dependencies](s02-freeze-the-selected-card-pool-and-its-legality-dependencies.md)
- [C03 — Publish the full selected-card dependency backlog](c03-publish-the-full-selected-card-dependency-backlog.md)
- [R01 — Resolve retained cross-engine rule disagreements](r01-resolve-retained-cross-engine-rule-disagreements.md)
- [R02 — Verify controlled choices and intermediate states for a complete Izzet interaction](r02-verify-controlled-choices-and-intermediate-states-for-a-complete-izzet-interaction.md)
- [B02 — Recover featured-match campaigns with qualified deck admission](b02-recover-featured-match-campaigns-with-qualified-deck-admission.md)
