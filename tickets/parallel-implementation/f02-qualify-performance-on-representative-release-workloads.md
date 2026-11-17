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

<!-- C03 generated dependencies: begin -->
## C03 representative qualification prerequisites

Retain Q02 as first-match gate. Interactive Izzet Delver, graveyard Hogaak Tempo, permanent-heavy Eldrazi and combo Doomsday are candidate measurement classes. Each entire frozen archetype qualification blocks final measurement; exact workload/seeds/hardware and numerical gate still require F02 evidence. No performance claim is made.

## Blocked by

- [a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns](a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)
- [f01-measure-a-reproducible-complete-game-workload-across-engines](f01-measure-a-reproducible-complete-game-workload-across-engines.md)
- [q02-qualify-the-first-complete-deterministic-featured-matchup](q02-qualify-the-first-complete-deterministic-featured-matchup.md)
- [deck-07](selected/deck-07.md)
- [deck-08](selected/deck-08.md)
- [deck-10](selected/deck-10.md)
- [deck-11](selected/deck-11.md)
<!-- C03 generated dependencies: end -->
