# B01 — Play the featured matchup with legal generalist decisions

## What to build

Extend existing policy behavior into a complete featured-match plan using only permitted observations and bounded work.

Execution lane: Policy. Status: proposed; implementation and qualification must be checked against the active checkpoint.

## Acceptance criteria

- [ ] Cover mulligans, casting/payment, targeting, combat, triggered/resolution choices and sideboarding actually needed by the fixture.
- [ ] Run the same compiled policy/configuration through headless and human-opponent play.
- [ ] Inspection does not change policy observations or canonical recordings; work exhaustion produces a technical incident.
- [ ] Seeded paired-seat complete matches and deterministic re-execution verify; missing mechanics become explicit blockers.

## Blocked by

- [P03 — Verify shared decision contracts across headless and live play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
- [Q01 — Audit qualification gaps in the featured Izzet matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
