# P02A — Expand deterministic family registration alongside current registration

## What to build

Add an additive registration seam so a card family can be developed independently while existing catalogue consumers keep working.

Execution lane: Integration. Status: implemented in isolated checkout; parent integration/review pending. No qualification promotion.

Prefactoring exception: expand step. No whole-engine rewrite.

## Acceptance criteria

- [x] Existing registration remains available and current consumers stay green.
- [x] One representative family can register immutable definitions through the new seam with deterministic ordering and duplicate detection.
- [x] Catalogue contents, replay behavior and admission for unchanged cards remain identical.

## Blocked by

- [P00 — Establish a reproducible baseline for isolated agent work](p00-establish-a-reproducible-baseline-for-isolated-agent-work.md)

## Implementation handoff — 2026-11-16

Base: `a317aa7e` on the T3-provided `t3/p02a-deterministic-registration` branch. Sole engine/build
ownership was assigned for this wave; all Cargo builds used `-j1`. No subagent,
additional checkout, remote, PR or merge was created.

The additive `registration` module owns immutable definition batches, lexical
ordering and atomic duplicate rejection. The representative `cantrip_family()`
contains the independently registered Brainstorm/Ponder/Stock Up definitions.
Existing legacy registration stays intact. Full-value and serialized catalogue
comparisons include auxiliary metadata and the naming catalogue. Admission is
unchanged. The new runtime source modules are included in engine source identity;
old recordings remain immutable and correctly fail the existing compatibility
check. Schema and card semantics are unchanged.

See [P02A implementation and preservation contract](../../docs/baselines/P02A.md)
and [validation receipt](../../docs/baselines/p02a-validation.json). The receipt
records commands, source/content identities and the exact ticket-local evidence
paths to preserve before removing the isolated checkout. Four focused tests and
598 default workspace tests pass; formatting and strict all-target Clippy pass.
Replay/byte comparison results are recorded in that receipt and the P02A baseline.

This seam currently supports inline definitions; auxiliary-metadata families need
a reviewed extension during P02B. P02B/P02C, coverage reconciliation, list
inventory, Python/Maven/native reference reruns, GUI qualification and shared
seal promotion are outside P02A. No card/deck certification is claimed.
