# CARD24 — Qualify Pyroblast for the featured Izzet matchup

## What to build

Make every pinned ability of Pyroblast work in ordinary featured-match play and establish reviewed whole-card evidence, reusing existing behavior.

Execution lane: Card and reference. Status: proposed; implementation and qualification must be checked against the active checkpoint.

Registered copies: main 0, sideboard 2. Reuse current implementation; this ticket is qualification plus any proven missing behavior, not a rewrite.

Oracle identity: `ecc435e2-deb1-420a-a79f-01dd08747314`. Matrix status at drafting: controlled slice only; reconcile against current evidence.

Pinned ability text to audit:

> Choose one —

> • Counter target spell if it's blue.

> • Destroy target permanent if it's blue.

## Acceptance criteria

- [x] Q01 records the exact remaining ability and interaction gaps, existing code/evidence and applicable upstream cases; insert missing mechanic/token blockers before starting.
- [ ] Cover casting/activation, costs, targets, timing, duration, zone identity and relevant simultaneous/replacement interactions for this card; mark nonapplicable requirements explicitly.
- [ ] Applicable original cases and authored interaction regressions pass with meaningful native state/decision comparisons and preserved source attribution.
- [ ] Bot choices and any human forms work through validated decisions; ordinary deterministic replay, both permitted perspectives and illegal-choice atomicity verify.
- [ ] Publish a ticket-local evidence record with pinned source/build/Oracle identities, justified upstream dispositions and all remaining interactions; only then promote whole-card qualification.

## Blocked by

- [Q01 — Audit qualification gaps in the featured Izzet matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [P02A — Expand deterministic family registration alongside current registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)

- [M02 — uncounterability](m02-enforce-turn-scoped-uncounterability-in-ordinary-spell-resolution.md)
- [M04 — Complete source-aware targeting and attachment restrictions](m04-complete-source-aware-targeting-and-attachment-restrictions.md)
- [M05 — Complete replacement prevention and zone event routing](m05-complete-replacement-prevention-and-zone-event-routing.md)
- [M06 — Complete characteristic and control layer dependencies](m06-complete-characteristic-and-control-layer-dependencies.md)
- [M07 — Complete mana payment and compound cost transactions](m07-complete-mana-payment-and-compound-cost-transactions.md)
- [P03 — shared decision contracts](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Q01 audited handoff

Every pinned Oracle line, exact reference source identities, rule paragraphs, existing evidence hashes, original-test candidates and retained review gaps: [Q01 CARD24](../../docs/coverage/q01/CARDS.md#card24--pyroblast). Machine-readable entry: `docs/coverage/q01/checklist.json`, key `CARD24`; expanded evidence: `artifacts/q01-audit/accepted/audit.json`. No whole-card qualification.

Required cross-card checks: As Hydroblast with BLUE resolution condition, any color legal target; blue/red Otter qualifies, Monk does not; spell counter versus permanent destruction separate; may target own spell for flurry/prowess with no effect if not blue.

Readiness remains blocked on the explicit mechanic prerequisites below and P03; P02A still owns registration. Existing passing scenarios do not close these obligations.

[Q02 modal validation and remaining gates](../../docs/featured-modals/VALIDATION.md).

<!-- C03 generated dependencies: begin -->
## C03 frozen identity and dependency backlinks

Oracle identity: `ecc435e2-deb1-420a-a79f-01dd08747314`. Definition hash: `3d887988e1a10ca359156281916677e6512b44dd66b498449e8c2a1d0fb647f8`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../docs/coverage/c03/backlog.json), key `identities.ecc435e2-deb1-420a-a79f-01dd08747314`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Blocked by

- [m02-enforce-turn-scoped-uncounterability-in-ordinary-spell-resolution](m02-enforce-turn-scoped-uncounterability-in-ordinary-spell-resolution.md)
- [m04-complete-source-aware-targeting-and-attachment-restrictions](m04-complete-source-aware-targeting-and-attachment-restrictions.md)
- [m05-complete-replacement-prevention-and-zone-event-routing](m05-complete-replacement-prevention-and-zone-event-routing.md)
- [m06-complete-characteristic-and-control-layer-dependencies](m06-complete-characteristic-and-control-layer-dependencies.md)
- [m07-complete-mana-payment-and-compound-cost-transactions](m07-complete-mana-payment-and-compound-cost-transactions.md)
- [p01-reconcile-card-implementation-and-qualification-coverage](p01-reconcile-card-implementation-and-qualification-coverage.md)
- [p02a-expand-deterministic-family-registration-alongside-current-registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)
- [p03-verify-shared-decision-contracts-across-headless-and-live-play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
- [q01-audit-qualification-gaps-in-the-featured-izzet-matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [r01-resolve-retained-cross-engine-rule-disagreements](r01-resolve-retained-cross-engine-rule-disagreements.md)
- [mechanic-combat-life-damage-and-counters](selected/mechanic-combat-life-damage-and-counters.md)
- [mechanic-definitions-and-characteristics](selected/mechanic-definitions-and-characteristics.md)
- [mechanic-zones-library-and-decisions](selected/mechanic-zones-library-and-decisions.md)
<!-- C03 generated dependencies: end -->
