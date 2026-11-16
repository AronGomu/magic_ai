# P02B.4 — Remaining interactions, combat and bounded damage catalogue

Status: implemented in the P02B worker; independent parent review pending.
Owner: P02B worker. Allowed runtime scope: `crates/mtg-cards/src/` (interaction_family.rs, combat_family.rs and damage_family.rs),
registration metadata preservation in `mtg-core`, and source identity includes in
`mtg-replay/src/rules.rs`. No qualification or decision contract ownership.

- [x] Move definitions mechanically into immutable deterministic families.
- [x] Retain all auxiliary metadata and compatibility entry points.
- [x] Reach a green family checkpoint before the next batch.
- [x] Include every extracted runtime file in engine source identity.

Green checkpoint: `artifacts/p02b/batch4.log` in the P02B checkout.
Complete cross-batch catalogue/replay/admission verification and limitations are
in [P02B receipt](../../docs/baselines/P02B.md). Historical failures remain saved.
This is a migration batch, not legacy contraction or card qualification.
