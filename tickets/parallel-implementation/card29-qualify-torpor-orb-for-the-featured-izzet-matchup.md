# CARD29 — Qualify Torpor Orb for the featured Izzet matchup

## What to build

Make every pinned ability of Torpor Orb work in ordinary featured-match play and establish reviewed whole-card evidence, reusing existing behavior.

Execution lane: Card and reference. Status: proposed; implementation and qualification must be checked against the active checkpoint.

Registered copies: main 0, sideboard 1. Reuse current implementation; this ticket is qualification plus any proven missing behavior, not a rewrite.

Oracle identity: `97326cad-b13c-4e52-82ce-850a39e5ff08`. Matrix status at drafting: controlled slice only; reconcile against current evidence.

Pinned ability text to audit:

> Creatures entering don't cause abilities to trigger.

## Acceptance criteria

- [x] Q01 records the exact remaining ability and interaction gaps, existing code/evidence and applicable upstream cases; insert missing mechanic/token blockers before starting.
- [ ] Cover casting/activation, costs, targets, timing, duration, zone identity and relevant simultaneous/replacement interactions for this card; mark nonapplicable requirements explicitly.
- [ ] Applicable original cases and authored interaction regressions pass with meaningful native state/decision comparisons and preserved source attribution.
- [ ] Bot choices and any human forms work through validated decisions; ordinary deterministic replay, both permitted perspectives and illegal-choice atomicity verify.
- [ ] Publish a ticket-local evidence record with pinned source/build/Oracle identities, justified upstream dispositions and all remaining interactions; only then promote whole-card qualification.

## Blocked by

- [Q01 — Audit qualification gaps in the featured Izzet matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [P02A — Expand deterministic family registration alongside current registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)

- [M06 — Complete characteristic and control layer dependencies](m06-complete-characteristic-and-control-layer-dependencies.md)
- [M08 — Close trigger event and token lifecycle interactions](m08-close-trigger-event-and-token-lifecycle-interactions.md)
- [P03 — shared decision contracts](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Q01 audited handoff

Every pinned Oracle line, exact reference source identities, rule paragraphs, existing evidence hashes, original-test candidates and retained review gaps: [Q01 CARD29](../../docs/coverage/q01/CARDS.md#card29--torpor-orb). Machine-readable entry: `docs/coverage/q01/checklist.json`, key `CARD29`; expanded evidence: `artifacts/q01-audit/accepted/audit.json`. No whole-card qualification.

Required cross-card checks: Artifact static suppresses creature-entry-caused triggers of ANY permanent for both players, including Drake and tokens; not replacement/SBA nor Class/Falls entry or cast/prowess triggers; event-time Orb presence including simultaneous entry/removal, no retroactive suppression of stacked trigger.

Readiness remains blocked on the explicit mechanic prerequisites below and P03; P02A still owns registration. Existing passing scenarios do not close these obligations.

## Q02 development evidence

The [shared CARD27/CARD29 receipt](../../docs/coverage/q02/CARD27-CARD29.md)
records the complete alternate-registration Session and project-authored
rules regressions. See its outstanding gates for production qualification.

The [registered Drake and Orb evidence](../../docs/coverage/q02/CARD13-CARD29.md)
records the post-board suppression, exchange and target-recheck branches.

<!-- C03 generated dependencies: begin -->
## C03 frozen identity and dependency backlinks

Oracle identity: `97326cad-b13c-4e52-82ce-850a39e5ff08`. Definition hash: `9a206b58676d052bc0f45d784dd29485b5609acddd1b5e4ea133bf7009f9f636`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../docs/coverage/c03/backlog.json), key `identities.97326cad-b13c-4e52-82ce-850a39e5ff08`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Blocked by

- [m06-complete-characteristic-and-control-layer-dependencies](m06-complete-characteristic-and-control-layer-dependencies.md)
- [m08-close-trigger-event-and-token-lifecycle-interactions](m08-close-trigger-event-and-token-lifecycle-interactions.md)
- [p01-reconcile-card-implementation-and-qualification-coverage](p01-reconcile-card-implementation-and-qualification-coverage.md)
- [p02a-expand-deterministic-family-registration-alongside-current-registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)
- [p03-verify-shared-decision-contracts-across-headless-and-live-play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
- [q01-audit-qualification-gaps-in-the-featured-izzet-matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [r01-resolve-retained-cross-engine-rule-disagreements](r01-resolve-retained-cross-engine-rule-disagreements.md)
- [mechanic-definitions-and-characteristics](selected/mechanic-definitions-and-characteristics.md)
<!-- C03 generated dependencies: end -->
