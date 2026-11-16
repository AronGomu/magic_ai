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
