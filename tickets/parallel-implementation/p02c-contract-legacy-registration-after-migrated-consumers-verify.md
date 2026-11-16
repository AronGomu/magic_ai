# P02C — Contract legacy registration after migrated consumers verify

## What to build

Remove the obsolete registration path once every consumer uses deterministic family registration.

Execution lane: Integration. Status: proposed; implementation and qualification must be checked against the active checkpoint.

Prefactoring exception: contract step.

## Acceptance criteria

- [ ] Inventory shows no remaining legacy callers.
- [ ] Remove only the superseded path and retain unchanged public behavior.
- [ ] Formatting, strict Clippy, workspace checks and catalogue/replay preservation pass on the integrated source.

## Blocked by

- [P02B — Migrate existing card families to deterministic registration](p02b-migrate-existing-card-families-to-deterministic-registration.md)
