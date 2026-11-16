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
