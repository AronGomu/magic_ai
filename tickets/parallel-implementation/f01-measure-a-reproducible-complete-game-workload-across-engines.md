# F01 — Measure a reproducible complete-game workload across engines

## What to build

Extend existing measurements with a pinned complete interactive workload and equivalent execution boundaries.

Execution lane: Performance. Status: proposed; implementation and qualification must be checked against the active checkpoint.

## Acceptance criteria

- [ ] Use equivalent policy budgets and required recording; distinguish engine, policy and recording costs.
- [x] Capture repeated warm process runs, decision latency, resident/peak memory and durable output volume.
- [x] Pin hardware, source/build/input identities and controlled conditions; verify workload correctness before counting timings.
- [x] Preserve current pilot baselines without relabelling them as measurements of new builds.

## Blocked by

- [P00 — Establish a reproducible baseline for isolated agent work](p00-establish-a-reproducible-baseline-for-isolated-agent-work.md)

## Implementation result

The [F01 harness](../../docs/PERFORMANCE.md#f01-complete-game-benchmark) measures
a pinned, complete interactive Rust game in repeated warm processes. It gates
the trace, per-decision work and durable verified recording before accepting
samples. The historical Java and Rust pilots retain their original scope.
The pinned Forge and XMage engines lack the two-seat combat damage assignment
boundary required by the F01 trace, so equivalent cross-engine measurements
remain unavailable. See the [pinned-engine probes](../../docs/f01/CROSS_ENGINE.md),
[measurement receipt](../../docs/f01/measurement-receipt.json) and
[validation receipt](../../docs/f01/validation-receipt.json).

The [Quietglass candidate](../../docs/f01/SEAT_TWO.md) passes an untimed
current-source Rust preflight with 459 decisions and verified replay. It addresses
the original workload’s interaction failure under current staged funding. Its
[receipt](../../docs/f01/quietglass-preflight-receipt.json) records two identical
runs and zero timing samples. Equivalent native decision boundaries and new
measurements remain open.

The [interactive workload compatibility audit](../../docs/f01/WORKLOAD_CONTRACT.md)
proposes an explicit version that treats forced damage as engine work. The
pinned Forge phase-entry probe exercised two legal divided allocations and
showed that the headless callback also applies an invalid under-assignment.
The audit identifies the native validation, shared policy, and durable
recording gates that must pass before comparing warm runs.
