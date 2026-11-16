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

## Implementation handoff — 2026-11-16

Prepared on the isolated B01 branch from current main `551d4169`.
See [B01 report](../../docs/B01.md) and
[source-check receipt](../../docs/b01-source-validation.json).

Generalist actor-view policy, shared runner routing, policy source identity,
focused policy/routing tests and seeded paired-seat complete-match/inspection
regression gates are implemented. Existing match plans/configuration are reused;
all 75 registered cards remain. Core, card catalogue and desktop lifecycle were
not edited. No native compilation/execution, remote PR or main merge occurred.

**Acceptance remains unchecked.** Formatting/parsing, whitespace and fixture
arithmetic pass. Exclusive P02C BUILD ownership blocks native type-check/tests
and complete deterministic match evidence. Q01's mechanic/card/pool qualification
gaps remain explicit blockers; tests must expose failures without fabricating a
Magic result or lowering qualification. Fresh ignored source evidence is under
`artifacts/b01-policy/source-attempt-02/`; copy without overwriting. The report
contains the pending build-owner commands and precise evidence limitations.
