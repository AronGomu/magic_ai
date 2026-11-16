# S02 — Freeze the selected card pool and its legality dependencies

## What to build

Make the intended release pool reproducible and usable for strict deck admission and ticket generation.

Execution lane: Corpus. Status: implemented definition-pool freeze and matrix review; parent acceptance/integration pending. Downstream card/deck qualification is C03/A01 work.

## Acceptance criteria

- [x] Review historical legality and ranking inclusion for qualifying lists.
- [x] Close semantic token, emblem, face and referenced-object dependencies; naming metadata remains separate from playable definitions.
- [x] Publish a reviewed Oracle card/mechanic/test matrix with pinned rules, source hashes and reference revisions.
- [x] A qualifying list resolves to its exact identities; an unsupported or illegal list still fails closed.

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


## Concrete selected-pool freeze and completed matrix review — 2026-11-16

This supersedes earlier proposed/open-review status for **S02 implementation**.
Parent acceptance is pending; whole-roster qualification is not an S02 blocker.
See [the final freeze handoff](../../docs/s02-selected-pool/FREEZE.md),
[actual family/exception review](../../docs/s02-selected-pool/FAMILY_REVIEW.md),
and `data/selected-pool/frozen/`.

The frozen selected subset contains 745 playable identities, 67 dependency objects
and all 1,595 eligible observed variants. Every one of 4,778 candidates has an
explicit source-backed disposition: 2,365 direct inclusions, 13 joint exact-
variant evidence inclusions, 1,288 corroborations, one excluded 57-card published
list, and 1,111 unresolved outside the selected subset with expansion prerequisites.
No candidate or earlier evidence was removed. The accepted contract requires all
qualifying observed top-20 variants in the declared dataset, not automatic
admission of every unproven secondary candidate. Exact primary membership plus
an independent identical full-variant platform witness recovered 11 variants;
no speculative event merge or content-signature membership was used.

All 812 selected/dependency matrix rows are reviewed for exact abilities, Oracle
characteristics/faces, pinned rules, references, existing bounded evidence,
missing implementation/tests and future primitive/object ticket prerequisites.
The actual 1,294-paragraph review has explicit acknowledgements, definition hashes,
family findings and 33 exception reviews. Semantic closure is closed with exact
objects plus symbolic generated/copy/face/outside-game domains. Whole-card/deck
qualification remains closed downstream; no CARD/mechanic ticket or global
matrix/review/engine/registration was edited.

All 1,595 lists round-trip exact identities/quantities. Illegal standalone names,
unknown/outside definitions and unsupported play remain fail-closed. 68 focused
Python tests and deterministic freeze verification pass. No native builds,
subagents, remote, PR or merge. S02 implementation blockers: none for the declared
selected subset; parent acceptance/integration remains required.


## Integrated-source reproducibility correction — 2026-11-16

Merged current main `f2db91a6` by fast-forward into the existing S02 branch.
C03 correctly found 11 historical recovery-source hashes differing from integrated
P02B/P02C/P03 runtime source. The prior freezer compared the historical evidence
against mutable live files; this was an integration defect, not altered evidence.

The corrected verifier checks all 228 original recovery source inputs and both
original freezer/test inputs through exact committed snapshots with SHA-256,
Git blob identities, explicit original commits and pinned manifests. No old hash
was rewritten, no mismatched input skipped, and tamper/missing/corpus/rules checks
remain fail-closed. Current runtime hashes/drift are reported separately; strict
current mode still rejects the 11 changes plus added Rust files. No historical
review is promoted to current-source qualification.

All six frozen files remain byte-identical to the original freeze and a fresh
regeneration: 745 cards, 67 dependencies, 812 rows, 1,595 variants, unchanged
membership/dispositions/semantic closure. Frozen schema and C03 publication input
hashes are unchanged; C03 should refresh integrated validation evidence after
merging this fix, not regenerate the backlog due to a pool/schema change.

See [source reproducibility evidence](../../docs/s02-selected-pool/SOURCE_REPRO.md).
77 focused S02 Python tests and 95 tests including unmerged C03/Q01 pass; no
native builds, C03 publication writes, scope/qualification promotion, remote PR
or merge into main. Original failures and all prior artifacts/indexes are preserved.
