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

## Parent-requested implementation recovery — 2026-11-16

The initial HTTP400/unavailable-reference conclusion was incorrect: every body
explicitly rejected the generic requests User-Agent. An identified exact-UUID
probe succeeded. Corrected acquisition now preserves 40 successful reference
responses and all 164 returned printing pages for 139 Oracle identities. All 31
initial dependency records are resolved/dispositioned: current discovered graph
has 169 edges, 92 additional objects, 110 faces and zero missing references.
Generated dungeon/emblem/token effects recurse without producer backlinks;
name predicates/searches remain metadata. Original failures and outputs remain.

The accepted plan requires all observed variants in a declared dataset, not
per-list proof of publication at the precise ranking HTTP instant. Retaining the
captured top20 IDs/order and explicit event/calendar/acquisition boundaries yields
2,365 eligible observations / 1,584 variants. The full envelope still preserves
all 2,577 variants and 1,309 identities. Secondary exact membership (2,233
observations), unknown platforms (180), and one overlapping size anomaly remain
explicit. No S01 evidence/disposition was rewritten.

A dated February–October ban ledger, pinned bulk and identity/platform release
evidence now support 4,598 observation-level legality results. The official MTGO
November10 Star Trek launch resolves three apparent November11/tabletop-date
conflicts; the remaining 180 legality exceptions have unknown platforms. Every
eligible observation passes the reviewed event legality check. Whole-card support
and runtime admission remain unchanged.

See [recovery validation and exact blockers](../../docs/s02-selected-pool/RECOVERY.md)
and `data/selected-pool/recovered-proposal/blockers.json`. All acceptance boxes
remain open for parent validation: discovered references are complete, but full
per-card semantic/matrix review and final scope-exception disposition remain.
56 focused Python tests and deterministic S01/S02 verification pass. No native
builds, other-owner edits, subagents, merge, remote or PR.
