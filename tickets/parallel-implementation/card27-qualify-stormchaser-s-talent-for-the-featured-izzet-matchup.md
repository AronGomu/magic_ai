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

- [x] Q01 records the exact remaining ability and interaction gaps, existing code/evidence and applicable upstream cases; insert missing mechanic/token blockers before starting.
- [ ] Cover casting/activation, costs, targets, timing, duration, zone identity and relevant simultaneous/replacement interactions for this card; mark nonapplicable requirements explicitly.
- [ ] Applicable original cases and authored interaction regressions pass with meaningful native state/decision comparisons and preserved source attribution.
- [ ] Bot choices and any human forms work through validated decisions; ordinary deterministic replay, both permitted perspectives and illegal-choice atomicity verify.
- [ ] Publish a ticket-local evidence record with pinned source/build/Oracle identities, justified upstream dispositions and all remaining interactions; only then promote whole-card qualification.

## Blocked by

- [Q01 — Audit qualification gaps in the featured Izzet matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [P02A — Expand deterministic family registration alongside current registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)

- [M04 — Complete source-aware targeting and attachment restrictions](m04-complete-source-aware-targeting-and-attachment-restrictions.md)
- [M05 — Complete replacement prevention and zone event routing](m05-complete-replacement-prevention-and-zone-event-routing.md)
- [M06 — Complete characteristic and control layer dependencies](m06-complete-characteristic-and-control-layer-dependencies.md)
- [M08 — Close trigger event and token lifecycle interactions](m08-close-trigger-event-and-token-lifecycle-interactions.md)
- [M09 — Complete copy and cast identity interactions](m09-complete-copy-and-cast-identity-interactions.md)
- [P03 — shared decision contracts](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Q01 audited handoff

Every pinned Oracle line, exact reference source identities, rule paragraphs, existing evidence hashes, original-test candidates and retained review gaps: [Q01 CARD27](../../docs/coverage/q01/CARDS.md#card27--stormchasers-talent). Machine-readable entry: `docs/coverage/q01/checklist.json`, key `CARD27`; expanded evidence: `artifacts/q01-audit/accepted/audit.json`. No whole-card qualification.

Required cross-card checks: Entry creates blue/red Otter prowess; sorcery-speed sequential level 2 (3U) and 3 (5U), no skipping/repeat; level-2 target own instant/sorcery graveyard card rechecked; Consign countering level trigger does not undo level; level-3 instant/sorcery casts create tokens, copies do not; Orb does not suppress Class entry; bounce resets level.

Readiness remains blocked on the explicit mechanic prerequisites below and P03; P02A still owns registration. Existing passing scenarios do not close these obligations.
