# M02 — Enforce turn-scoped uncounterability in ordinary spell resolution

## What to build

Implement reusable turn-scoped countering restrictions needed by Veil through casts, counter attempts and deterministic replay.

Execution lane: Rules. Status: proposed; implementation and qualification must be checked against the active checkpoint.

## Acceptance criteria

- [ ] Confirm exact missing behavior with the active owner and retain existing counterspell behavior.
- [ ] Correctly distinguish a legal target from whether the spell can actually be countered.
- [ ] Cover timing, affected spells, duration expiry, counterspells with additional effects and rollback on invalid choices.
- [ ] Native scenarios and replay verify the new restrictions and bot/live decisions remain legal.

## Blocked by

- [P03 — Verify shared decision contracts across headless and live play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Investigation handed off - 2026-11-16

No Rust implementation has started. Counterspells can legally target uncounterable spells: enforce the prohibition at the counter attempt. Veil's rule-changing effect applies to existing and future controlled spells that turn (CR 611.2c), expiring at cleanup. Inspect every counter variant including conditional counters and exile; preserve independent additional effects. The pinned Counter rule is **701.6**, not 701.5.

Pinned XMage `CantCounterTest.testCantCounterLoxodon` passed. Preserve `artifacts/veil-counter-reference-original/`. This tests Loxodon Smiter/static uncounterability, not completed Veil behavior. Rust translation and shared native comparison remain pending. `tools/verify_veil_original.py` verifies this and the 14 hexproof originals. See [resume details](RESUME_2026_11_16.md).

## Validated implementation handoff — 2026-11-17

Implemented from accepted M01/schema42 main `df9f1fba`, then merged current main
through focus policy `872abbc6` before validation. See [report](../../docs/M02.md)
and [final receipts/source identities](../../docs/m02-validation.json).

Reusable player-scoped restrictions, shared ordinary/copy counter-outcome
validation, cleanup, public observations and source hashing are implemented.
Ten focused core tests plus one JSON-driven shared trace test, two replay tests,
and dedicated Session/Worker tests execute. Both human Session seats and Worker
prove legal protected-counter targets, observed player grants, rejected/stale
atomicity, inspector neutrality and identical verified recordings/exports.

Nine authored shared Rust/XMage/Forge cases match exactly at 56 checkpoints,
including actual paid casts, native legal counter candidates, existing/future
spells, cleanup expiry, conditional decline, exile outcomes and ability exclusion.
All default-workspace coverage passes: 643 tests, executed in serial package
and captured desktop-target groups. Formatting, strict all-target workspace
Clippy and 433 Python tests pass. Historical artifact/reference mounts are
read-only; failed/interrupted attempts and frozen binaries remain retained.

Parent explicitly permits schema42 for this optional additive extension under
strict source/content guards. Tests reject the actual previous schema42 M01
recording and reject a previous engine identity with unchanged current content;
serde defaults are not a semantic migration. M01 grants/views remain intact.

BUILD was granted after U02 released it; all compilation was serial. JVMs were
headless; Session/Worker tests used local API/transport inputs with host display
variables removed. No graphical/manual acceptance or host focus change is claimed.

All acceptance boxes remain reserved for parent review/integration, as in M01.
The passed historical Loxodon original remains separately attributed; its static
Rust translation is pending/outside this player-grant scope. Authored M02 cases
receive zero original translation credit. No Veil card/history, desktop/policy
runtime changes, main merge, PR, historical rewrite, seal or qualification promotion.
