# CARD23 — Qualify Price of Progress for the featured Izzet matchup

## What to build

Make every pinned ability of Price of Progress work in ordinary featured-match play and establish reviewed whole-card evidence, reusing existing behavior.

Execution lane: Card and reference. Status: proposed; implementation and qualification must be checked against the active checkpoint.

Registered copies: main 0, sideboard 2. Reuse current implementation; this ticket is qualification plus any proven missing behavior, not a rewrite.

Oracle identity: `e9da499c-fa43-4e94-8395-5c030ff39502`. Matrix status at drafting: controlled slice only; reconcile against current evidence.

Pinned ability text to audit:

> Price of Progress deals damage to each player equal to twice the number of nonbasic lands that player controls.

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
- [M06 — Complete characteristic and control layer dependencies](m06-complete-characteristic-and-control-layer-dependencies.md)
- [M08 — Close trigger event and token lifecycle interactions](m08-close-trigger-event-and-token-lifecycle-interactions.md)
- [P03 — shared decision contracts](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Q01 audited handoff

Every pinned Oracle line, exact reference source identities, rule paragraphs, existing evidence hashes, original-test candidates and retained review gaps: [Q01 CARD23](../../docs/coverage/q01/CARDS.md#card23--price-of-progress). Machine-readable entry: `docs/coverage/q01/checklist.json`, key `CARD23`; expanded evidence: `artifacts/q01-audit/accepted/audit.json`. No whole-card qualification.

Required cross-card checks: Untargeted each-player damage uses resolution-time nonbasic count incl typed duals/Falls/Karakas/Wasteland, excludes basics; fetch/sacrifice/Daze return in response changes counts; simultaneous lethal means draw; Consign cannot target colored Price, blast color conditions apply.

Readiness remains blocked on the explicit mechanic prerequisites below and P03; P02A still owns registration. Existing passing scenarios do not close these obligations.

## Fetch response evidence

The [headless Price regression](../../crates/mtg-cards/tests/price.rs) casts
Price before Tarn is sacrificed. Search, including the option to decline,
is private to the fetch controller. Declining or finding a basic leaves
only the one-life fetch cost. Finding Volcanic Island adds two damage when
Price resolves. All seven Price card tests passed. Native comparison and
whole-card qualification remain open.

<!-- C03 generated dependencies: begin -->
## C03 frozen identity and dependency backlinks

Oracle identity: `e9da499c-fa43-4e94-8395-5c030ff39502`. Definition hash: `ac26258a3cde8f070eb2b7321fc06837c9499cf1473cd4ba5cda8f630348fe8b`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../docs/coverage/c03/backlog.json), key `identities.e9da499c-fa43-4e94-8395-5c030ff39502`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Blocked by

- [m05-complete-replacement-prevention-and-zone-event-routing](m05-complete-replacement-prevention-and-zone-event-routing.md)
- [m06-complete-characteristic-and-control-layer-dependencies](m06-complete-characteristic-and-control-layer-dependencies.md)
- [m08-close-trigger-event-and-token-lifecycle-interactions](m08-close-trigger-event-and-token-lifecycle-interactions.md)
- [p01-reconcile-card-implementation-and-qualification-coverage](p01-reconcile-card-implementation-and-qualification-coverage.md)
- [p02a-expand-deterministic-family-registration-alongside-current-registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)
- [p03-verify-shared-decision-contracts-across-headless-and-live-play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
- [q01-audit-qualification-gaps-in-the-featured-izzet-matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [r01-resolve-retained-cross-engine-rule-disagreements](r01-resolve-retained-cross-engine-rule-disagreements.md)
- [mechanic-combat-life-damage-and-counters](selected/mechanic-combat-life-damage-and-counters.md)
- [mechanic-definitions-and-characteristics](selected/mechanic-definitions-and-characteristics.md)
<!-- C03 generated dependencies: end -->
