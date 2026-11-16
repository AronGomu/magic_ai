# CARD30 — Qualify Unholy Heat for the featured Izzet matchup

## What to build

Make every pinned ability of Unholy Heat work in ordinary featured-match play and establish reviewed whole-card evidence, reusing existing behavior.

Execution lane: Card and reference. Status: proposed; implementation and qualification must be checked against the active checkpoint.

Registered copies: main 1, sideboard 2. Reuse current implementation; this ticket is qualification plus any proven missing behavior, not a rewrite.

Oracle identity: `b23cba46-6ed2-442d-bc39-7c4933f6b083`. Matrix status at drafting: controlled slice only; reconcile against current evidence.

Pinned ability text to audit:

> Unholy Heat deals 2 damage to target creature or planeswalker.

> Delirium — Unholy Heat deals 6 damage instead if there are four or more card types among cards in your graveyard.

## Acceptance criteria

- [ ] Q01 records the exact remaining ability and interaction gaps, existing code/evidence and applicable upstream cases; insert missing mechanic/token blockers before starting.
- [ ] Cover casting/activation, costs, targets, timing, duration, zone identity and relevant simultaneous/replacement interactions for this card; mark nonapplicable requirements explicitly.
- [ ] Applicable original cases and authored interaction regressions pass with meaningful native state/decision comparisons and preserved source attribution.
- [ ] Bot choices and any human forms work through validated decisions; ordinary deterministic replay, both permitted perspectives and illegal-choice atomicity verify.
- [ ] Publish a ticket-local evidence record with pinned source/build/Oracle identities, justified upstream dispositions and all remaining interactions; only then promote whole-card qualification.

## Blocked by

- [Q01 — Audit qualification gaps in the featured Izzet matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [P02A — Expand deterministic family registration alongside current registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)
