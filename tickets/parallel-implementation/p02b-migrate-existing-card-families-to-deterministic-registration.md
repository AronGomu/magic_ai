# P02B — Migrate existing card families to deterministic registration

## What to build

Move existing definition families to the additive registration seam while retaining compatibility for consumers.

Execution lane: Integration. Status: implemented in four green batches; parent review pending. Qualification unchanged.

Prefactoring exception: migrate step. If blast radius exceeds a small green change, split this ticket into family batches and make P02C depend on every batch.

## Acceptance criteria

- [x] Migrate existing definitions in small green batches with explicit family ownership.
- [x] Compare complete catalogue identities and representative recordings before and after migration.
- [x] Independent family additions no longer require concurrent edits to the shared definition body.

## Blocked by

- [P02A — Expand deterministic family registration alongside current registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)

## Explicit migration batches

- [P02B.1 — Existing independent families and blue selection](p02b-1-existing-families.md)
- [P02B.2 — Graveyard, legendary and typed lands](p02b-2-graveyard-lands.md)
- [P02B.3 — Spells, tokens and equipment](p02b-3-spells-tokens.md)
- [P02B.4 — Remaining interactions, combat and bounded damage catalogue](p02b-4-remaining-catalogue.md)

All batches must integrate before P02C. See [receipt](../../docs/baselines/P02B.md) for preservation evidence and the retained historical Python failure.
