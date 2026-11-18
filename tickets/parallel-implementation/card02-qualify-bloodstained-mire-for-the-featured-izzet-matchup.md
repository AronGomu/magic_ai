# CARD02 — Qualify Bloodstained Mire for the featured Izzet matchup

## What to build

Make every pinned ability of Bloodstained Mire work in ordinary featured-match play and establish reviewed whole-card evidence, reusing existing behavior.

Execution lane: Card and reference. Status: proposed; implementation and qualification must be checked against the active checkpoint.

Registered copies: main 1, sideboard 0. Reuse current implementation; this ticket is qualification plus any proven missing behavior, not a rewrite.

Oracle identity: `fc0707c7-d504-4ccf-a0d2-3eb6e26e7a57`. Matrix status at drafting: controlled slice only; reconcile against current evidence.

Pinned ability text to audit:

> {T}, Pay 1 life, Sacrifice this land: Search your library for a Swamp or Mountain card, put it onto the battlefield, then shuffle.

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
- [M07 — Complete mana payment and compound cost transactions](m07-complete-mana-payment-and-compound-cost-transactions.md)
- [M08 — Close trigger event and token lifecycle interactions](m08-close-trigger-event-and-token-lifecycle-interactions.md)
- [P03 — shared decision contracts](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Q01 audited handoff

Every pinned Oracle line, exact reference source identities, rule paragraphs, existing evidence hashes, original-test candidates and retained review gaps: [Q01 CARD02](../../docs/coverage/q01/CARDS.md#card02--bloodstained-mire). Machine-readable entry: `docs/coverage/q01/checklist.json`, key `CARD02`; expanded evidence: `artifacts/q01-audit/accepted/audit.json`. No whole-card qualification.

Required cross-card checks: Pay tap/life/sacrifice before responses; search Swamp or Mountain (Volcanic/Falls via Mountain); legal failure to find still shuffles; Wasteland response sees sacrificed source; Falls enters tapped then surveils.

Readiness remains blocked on the explicit mechanic prerequisites below and P03; P02A still owns registration. Existing passing scenarios do not close these obligations.

## Featured fetch validation

The [CARD02 validation record](../../docs/featured-fetch/VALIDATION.md#card02) tracks the shared search, shuffle and entry evidence for this card and the remaining qualification work.

<!-- C03 generated dependencies: begin -->
## C03 frozen identity and dependency backlinks

Oracle identity: `fc0707c7-d504-4ccf-a0d2-3eb6e26e7a57`. Definition hash: `84cb1c9b4ed2e077b107dd582864909e3d8691e595b3a6561cfeb1a7a385abdc`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../docs/coverage/c03/backlog.json), key `identities.fc0707c7-d504-4ccf-a0d2-3eb6e26e7a57`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Blocked by

- [m05-complete-replacement-prevention-and-zone-event-routing](m05-complete-replacement-prevention-and-zone-event-routing.md)
- [m07-complete-mana-payment-and-compound-cost-transactions](m07-complete-mana-payment-and-compound-cost-transactions.md)
- [m08-close-trigger-event-and-token-lifecycle-interactions](m08-close-trigger-event-and-token-lifecycle-interactions.md)
- [p01-reconcile-card-implementation-and-qualification-coverage](p01-reconcile-card-implementation-and-qualification-coverage.md)
- [p02a-expand-deterministic-family-registration-alongside-current-registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)
- [p03-verify-shared-decision-contracts-across-headless-and-live-play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
- [q01-audit-qualification-gaps-in-the-featured-izzet-matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [r01-resolve-retained-cross-engine-rule-disagreements](r01-resolve-retained-cross-engine-rule-disagreements.md)
- [mechanic-combat-life-damage-and-counters](selected/mechanic-combat-life-damage-and-counters.md)
- [mechanic-costs-permissions-and-mana](selected/mechanic-costs-permissions-and-mana.md)
- [mechanic-definitions-and-characteristics](selected/mechanic-definitions-and-characteristics.md)
- [mechanic-triggers-activation-and-linkage](selected/mechanic-triggers-activation-and-linkage.md)
- [mechanic-zones-library-and-decisions](selected/mechanic-zones-library-and-decisions.md)
<!-- C03 generated dependencies: end -->
