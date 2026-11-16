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

## Implementation handoff — 2026-11-16

Implemented proposed-pool/dependency/admission tooling for parent review; **acceptance
remains open** for every criterion above. See
[validation and exact missing evidence](../../docs/s02-selected-pool/VALIDATION.md)
and `data/selected-pool/proposed/REPORT.md`.

The reproducible nonempty envelope preserves all 2,577 S01 variants, 1,309 exact
identities and unresolved historical inclusion reasons. It pins Oracle/mechanic/
test evidence, rules/source hashes and reference revisions without promoting
bounded reviews. Dependency discovery records 143 edges, 80 additional objects,
104 faces, rules-defined Ring/monarch semantics and 31 unresolved exact-reference
records. All 23 new Oracle recovery attempts returned HTTP 400; failures remain
tracked. Official August/October announcements and current banned list were
captured and hashed, but complete event-date legality evidence and historical
ranking/publication facts remain missing. No qualifying historical lists or
accepted freeze is asserted.

Every variant round-trips to exact identities and quantities. The offline
admission diagnostic rejects every proposed list and reports unknown/illegal/
unqualified blockers; runtime admission was not changed. 39 focused Python tests
pass, and deterministic S01/S02 rebuild verification passes. No native builds,
shared engine/registration/matrix/review changes, other tickets, subagents,
main merge or remote PR. Fresh evidence/failures are preserved in
`artifacts/s02-validation/` and tracked validation logs.
