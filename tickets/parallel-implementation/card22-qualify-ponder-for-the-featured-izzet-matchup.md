# CARD22 — Qualify Ponder for the featured Izzet matchup

## What to build

Make every pinned ability of Ponder work in ordinary featured-match play and establish reviewed whole-card evidence, reusing existing behavior.

Execution lane: Card and reference. Status: proposed; implementation and qualification must be checked against the active checkpoint.

Registered copies: main 4, sideboard 0. Reuse current implementation; this ticket is qualification plus any proven missing behavior, not a rewrite.

Oracle identity: `02090581-61aa-4348-ad57-451be8ee91c2`. Matrix status at drafting: controlled slice only; reconcile against current evidence.

Pinned ability text to audit:

> Look at the top three cards of your library, then put them back in any order. You may shuffle.

> Draw a card.

## Acceptance criteria

- [x] Q01 records the exact remaining ability and interaction gaps, existing code/evidence and applicable upstream cases; insert missing mechanic/token blockers before starting.
- [ ] Cover casting/activation, costs, targets, timing, duration, zone identity and relevant simultaneous/replacement interactions for this card; mark nonapplicable requirements explicitly.
- [ ] Applicable original cases and authored interaction regressions pass with meaningful native state/decision comparisons and preserved source attribution.
- [ ] Bot choices and any human forms work through validated decisions; ordinary deterministic replay, both permitted perspectives and illegal-choice atomicity verify.
- [ ] Publish a ticket-local evidence record with pinned source/build/Oracle identities, justified upstream dispositions and all remaining interactions; only then promote whole-card qualification.

## Blocked by

- [Q01 — Audit qualification gaps in the featured Izzet matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [P02A — Expand deterministic family registration alongside current registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)

- [M05 — Complete replacement prevention and zone event routing](m05-complete-replacement-prevention-and-zone-event-routing.md)
- [P03 — shared decision contracts](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Q01 audited handoff

Every pinned Oracle line, exact reference source identities, rule paragraphs, existing evidence hashes, original-test candidates and retained review gaps: [Q01 CARD22](../../docs/coverage/q01/CARDS.md#card22--ponder). Machine-readable entry: `docs/coverage/q01/checklist.json`, key `CARD22`; expanded evidence: `artifacts/q01-audit/accepted/audit.json`. No whole-card qualification.

Required cross-card checks: Sorcery timing; order up to three then optionally shuffle then DRAW one; short/empty library and mandatory post-shuffle draw; order/shuffle distinct private/random decisions; fetch and Bauble interact with resulting top; retain XMage terminal diagnosis.

Readiness remains blocked on the explicit mechanic prerequisites below and P03; P02A still owns registration. Existing passing scenarios do not close these obligations.

## Current qualification evidence

The [CARD04/CARD22 validation receipt](../../docs/card04-card22/VALIDATION.md)
records both-seat featured development Session and replay, headless form
coverage, and two fresh pinned XMage branches. Whole-card qualification
remains pending on the gates listed in the receipt.

The [short-library and replacement follow-up](../../docs/card04-card22/CONTINUATIONS.md)
compares empty and short order windows, the separate shuffle, and replacement
of the mandatory post-shuffle draw in fresh pinned Forge and XMage runs. Rust
verifies private windows, exact order and replay from both seats. The receipt
retains XMage's terminal cleanup and the open original-case and Session gates.

The [Flooded Strand comparison](../../docs/card04-card22/FETCH_INTERFERENCE.md)
exercises a fetch in response to Ponder and after Ponder's keep and shuffle
branches. Pinned XMage and Forge match the Rust checkpoints, with Rust
privacy and replay verified from both seats.

The [original-case review](../../docs/card04-card22/ORIGINAL_CASES.md) records
the unchanged XMage Gift and Eye of Ojer Taq passes, including the gift draw
before Ponder is countered and the Eye test's turn-one cast-availability
check. Exact Rust translations still require Gift and Craft behavior.

<!-- C03 generated dependencies: begin -->
## C03 frozen identity and dependency backlinks

Oracle identity: `02090581-61aa-4348-ad57-451be8ee91c2`. Definition hash: `7623c3458fa67ed99d27f3d9d402e96d0bc1b9426bfd1ee5bfa4cab9e6c17d02`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../docs/coverage/c03/backlog.json), key `identities.02090581-61aa-4348-ad57-451be8ee91c2`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Blocked by

- [m05-complete-replacement-prevention-and-zone-event-routing](m05-complete-replacement-prevention-and-zone-event-routing.md)
- [p01-reconcile-card-implementation-and-qualification-coverage](p01-reconcile-card-implementation-and-qualification-coverage.md)
- [p02a-expand-deterministic-family-registration-alongside-current-registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)
- [p03-verify-shared-decision-contracts-across-headless-and-live-play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
- [q01-audit-qualification-gaps-in-the-featured-izzet-matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [r01-resolve-retained-cross-engine-rule-disagreements](r01-resolve-retained-cross-engine-rule-disagreements.md)
- [mechanic-definitions-and-characteristics](selected/mechanic-definitions-and-characteristics.md)
- [mechanic-zones-library-and-decisions](selected/mechanic-zones-library-and-decisions.md)
<!-- C03 generated dependencies: end -->
