# S02 — Freeze the selected card pool and its legality dependencies

## What to build

Make the intended release pool reproducible and usable for strict deck admission and ticket generation.

Execution lane: Corpus. Status: proposed; implementation and qualification must be checked against the active checkpoint.

## Acceptance criteria

- [ ] Review historical legality and ranking inclusion for qualifying lists.
- [ ] Close semantic token, emblem, face and referenced-object dependencies; naming metadata remains separate from playable definitions.
- [ ] Publish a reviewed Oracle card/mechanic/test matrix with pinned rules, source hashes and reference revisions.
- [ ] A qualifying list resolves to its exact identities; an unsupported or illegal list still fails closed.

## Blocked by

- [P01 — Reconcile card implementation and qualification coverage](p01-reconcile-card-implementation-and-qualification-coverage.md)
- [S01 — Reconcile the captured Legacy list inventory](s01-reconcile-the-captured-legacy-list-inventory.md)
