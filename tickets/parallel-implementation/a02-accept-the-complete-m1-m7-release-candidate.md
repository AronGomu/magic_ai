# A02 — Accept the complete M1–M7 release candidate

## What to build

Deliver a single identified build that meets the original scope, correctness, client, reproducibility and performance acceptance gates together.

Execution lane: Integration. Status: proposed; implementation and qualification must be checked against the active checkpoint.

## Acceptance criteria

- [ ] Audit each original M1–M7 completion gate and link evidence from the same release candidate.
- [ ] Full selected variants and dependencies are pinned; required card/mechanic and differential coverage passes.
- [ ] Manual Linux play and visual replay pass without policy information leakage.
- [ ] Cross-worker/resume/replay reproducibility, job accounting and the measured numerical performance gate pass.
- [ ] Archive the candidate and evidence; any later source/content change triggers affected requalification.

## Blocked by

- [A01 — Qualify full-roster deterministic matches and resumable campaigns](a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)
- [U03 — Install and complete an accessible Linux featured match](u03-install-and-complete-an-accessible-linux-featured-match.md)
- [F02 — Qualify performance on representative release workloads](f02-qualify-performance-on-representative-release-workloads.md)

## Pre-candidate audit at `6f2d36ab`

No single release candidate has been accepted. The evidence below spans
development revisions and must be revalidated against the eventual candidate.
The original [M1–M7 contract](../../docs/PLAN_2026_11_14_rust_mtg.md) governs
acceptance.

| Gate | Evidence in the repository | What remains open |
| --- | --- | --- |
| M1 scope | S02 froze 1,595 variants, 745 playable identities and 67 dependency objects. It records observation dispositions and the scope of the recoverable subset. [Freeze](../../docs/s02-selected-pool/FREEZE.md) | Establish release-wide completeness against the original all-variants scope and approve production import and legality. |
| M2 correctness | Pinned differential fixtures and original-case dispositions exist, including resolved R01 cases and recent featured interactions. [R01 implementation](../../docs/r01/IMPLEMENTATION.md) | Close the remaining applicable originals, disabled cases and discrepancies. Obtain equivalent representative Java baselines. |
| M3 featured matchup | Seeded Izzet development matches complete with independently verified replay. Production admission remains fail-closed for the registered pools. [Q02](../../docs/coverage/Q02.md) | Qualify all 32 cards and exact registrations, then run and verify the qualified campaign and both-seat flows. |
| M4 full mechanics and cards | C03 assigns the frozen identities, dependency objects, mechanic gates and deck plans. [C03 report](../../docs/coverage/c03/REPORT.md) | Implement and independently qualify the full roster and required shared interactions. |
| M5 bots and campaigns | B02 verifies deterministic recording and resume with a test catalog. [B02 validation](../../docs/b02/validation-receipt.json) | Reproduce full qualified traces across supported worker counts, cancellation and resume, with complete incident accounting. |
| M6 Linux client | The isolated installation and Wayland runs exercise a complete development match, export, reopen, keyboard and accessibility interfaces. [Wayland validation](../../docs/u03/WAYLAND_VALIDATION.md) | Complete qualified play and manual Linux accessibility and replay acceptance under the focus policy. |
| M7 performance and release | F01 retains Rust-only measurements and documents native decision-boundary work. [F01 cross-engine audit](../../docs/f01/CROSS_ENGINE.md) | Establish equivalent pinned cross-engine workloads and a measured performance threshold. Run representative and full-roster release workloads and archive the accepted build and receipts. |
