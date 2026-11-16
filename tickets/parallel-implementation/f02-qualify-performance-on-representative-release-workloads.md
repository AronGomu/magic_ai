# F02 — Qualify performance on representative release workloads

## What to build

Establish and meet the numerical acceptance gate using qualified interactive, graveyard, permanent-heavy and combo match workloads.

Execution lane: Performance and rules. Status: proposed; implementation and qualification must be checked against the active checkpoint.

## Acceptance criteria

- [ ] Select qualified representative decks and add their qualification tickets as blockers before final execution.
- [ ] Measure equivalent Java/Rust workloads and full-gauntlet wall time on pinned hardware with repeated runs.
- [ ] Choose the numerical gate from evidence; profile measured bottlenecks before optimizing.
- [ ] Any optimization preserves complete trace/replay equivalence and required recording; rerun affected correctness checks.

## Blocked by

- [F01 — Measure a reproducible complete-game workload across engines](f01-measure-a-reproducible-complete-game-workload-across-engines.md)
- [Q02 — Qualify the first complete deterministic featured matchup](q02-qualify-the-first-complete-deterministic-featured-matchup.md)
