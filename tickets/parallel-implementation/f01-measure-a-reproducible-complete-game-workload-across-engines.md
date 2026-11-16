# F01 — Measure a reproducible complete-game workload across engines

## What to build

Extend existing measurements with a pinned complete interactive workload and equivalent execution boundaries.

Execution lane: Performance. Status: proposed; implementation and qualification must be checked against the active checkpoint.

## Acceptance criteria

- [ ] Use equivalent policy budgets and required recording; distinguish engine, policy and recording costs.
- [ ] Capture repeated warm process runs, decision latency, resident/peak memory and durable output volume.
- [ ] Pin hardware, source/build/input identities and controlled conditions; verify workload correctness before counting timings.
- [ ] Preserve current pilot baselines without relabelling them as measurements of new builds.

## Blocked by

- [P00 — Establish a reproducible baseline for isolated agent work](p00-establish-a-reproducible-baseline-for-isolated-agent-work.md)
