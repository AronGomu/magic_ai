# P02B — Migrate existing card families to deterministic registration

## What to build

Move existing definition families to the additive registration seam while retaining compatibility for consumers.

Execution lane: Integration. Status: proposed; implementation and qualification must be checked against the active checkpoint.

Prefactoring exception: migrate step. If blast radius exceeds a small green change, split this ticket into family batches and make P02C depend on every batch.

## Acceptance criteria

- [ ] Migrate existing definitions in small green batches with explicit family ownership.
- [ ] Compare complete catalogue identities and representative recordings before and after migration.
- [ ] Independent family additions no longer require concurrent edits to the shared definition body.

## Blocked by

- [P02A — Expand deterministic family registration alongside current registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)
