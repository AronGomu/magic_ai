# CARD27 — Qualify Stormchaser's Talent for the featured Izzet matchup

## What to build

Make every pinned ability of Stormchaser's Talent work in ordinary featured-match play and establish reviewed whole-card evidence, reusing existing behavior.

Execution lane: Card and reference. Status: proposed; implementation and qualification must be checked against the active checkpoint.

Registered copies: main 4, sideboard 0. Reuse current implementation; this ticket is qualification plus any proven missing behavior, not a rewrite.

Oracle identity: `00c1788d-c52f-4839-9cd8-11fb86c418b6`. Matrix status at drafting: controlled slice only; reconcile against current evidence.

Pinned ability text to audit:

> (Gain the next level as a sorcery to add its ability.)

> When this Class enters, create a 1/1 blue and red Otter creature token with prowess.

> {3}{U}: Level 2

> When this Class becomes level 2, return target instant or sorcery card from your graveyard to your hand.

> {5}{U}: Level 3

> Whenever you cast an instant or sorcery spell, create a 1/1 blue and red Otter creature token with prowess.

## Acceptance criteria

- [ ] Q01 records the exact remaining ability and interaction gaps, existing code/evidence and applicable upstream cases; insert missing mechanic/token blockers before starting.
- [ ] Cover casting/activation, costs, targets, timing, duration, zone identity and relevant simultaneous/replacement interactions for this card; mark nonapplicable requirements explicitly.
- [ ] Applicable original cases and authored interaction regressions pass with meaningful native state/decision comparisons and preserved source attribution.
- [ ] Bot choices and any human forms work through validated decisions; ordinary deterministic replay, both permitted perspectives and illegal-choice atomicity verify.
- [ ] Publish a ticket-local evidence record with pinned source/build/Oracle identities, justified upstream dispositions and all remaining interactions; only then promote whole-card qualification.

## Blocked by

- [Q01 — Audit qualification gaps in the featured Izzet matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [P02A — Expand deterministic family registration alongside current registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)
