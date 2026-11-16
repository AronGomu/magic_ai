# P02A — Expand deterministic family registration alongside current registration

## What to build

Add an additive registration seam so a card family can be developed independently while existing catalogue consumers keep working.

Execution lane: Integration. Status: proposed; implementation and qualification must be checked against the active checkpoint.

Prefactoring exception: expand step. No whole-engine rewrite.

## Acceptance criteria

- [ ] Existing registration remains available and current consumers stay green.
- [ ] One representative family can register immutable definitions through the new seam with deterministic ordering and duplicate detection.
- [ ] Catalogue contents, replay behavior and admission for unchanged cards remain identical.

## Blocked by

- [P00 — Establish a reproducible baseline for isolated agent work](p00-establish-a-reproducible-baseline-for-isolated-agent-work.md)
