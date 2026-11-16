# P02C — Contract legacy registration after migrated consumers verify

## What to build

Remove the obsolete registration path once every consumer uses deterministic family registration.

Execution lane: Integration. Status: implemented on integrated P02B/P03; native validation complete; final evidence handed back for parent integration acceptance.

Prefactoring exception: contract step.

## Acceptance criteria

- [x] Inventory shows no remaining legacy callers.
- [x] Remove only the four private superseded wrappers; public signatures and definition bodies retained. Complete catalogue/replay/admission preservation passes.
- [x] Formatting, strict Clippy, workspace checks and catalogue/replay preservation pass on the integrated source.

## Blocked by

- [P02B — Migrate existing card families to deterministic registration](p02b-migrate-existing-card-families-to-deterministic-registration.md)

- [P02B.1 — Existing independent families and blue selection](p02b-1-existing-families.md)
- [P02B.2 — Graveyard, legendary and typed lands](p02b-2-graveyard-lands.md)
- [P02B.3 — Spells, tokens and equipment](p02b-3-spells-tokens.md)
- [P02B.4 — Remaining interactions, combat and bounded damage catalogue](p02b-4-remaining-catalogue.md)

## Implementation evidence

See [P02C report](../../docs/baselines/P02C.md),
[validation receipt](../../docs/baselines/p02c-validation.json) and
[artifact manifest](../../docs/baselines/p02c-artifact-manifest.json).
The report inventories all legacy callers, defines the historical/strict coverage
verification split, and records exact completed native checks. No historical index
or qualification is promoted. The parent granted the exclusive BUILD slot after
R01 released it; P02C releases the slot after final validation.
