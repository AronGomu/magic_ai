# CARD05 — Qualify Consign to Memory for the featured Izzet matchup

## What to build

Make every pinned ability of Consign to Memory work in ordinary featured-match play and establish reviewed whole-card evidence, reusing existing behavior.

Execution lane: Card and reference. Status: proposed; implementation and qualification must be checked against the active checkpoint.

Registered copies: main 0, sideboard 2. Reuse current implementation; this ticket is qualification plus any proven missing behavior, not a rewrite.

Oracle identity: `16c39265-72d9-4c86-a961-8dd38ff9adcd`. Matrix status at drafting: controlled slice only; reconcile against current evidence.

Pinned ability text to audit:

> Replicate {1} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)

> Counter target triggered ability or colorless spell.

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
- [M06 — Complete characteristic and control layer dependencies](m06-complete-characteristic-and-control-layer-dependencies.md)
- [M07 — Complete mana payment and compound cost transactions](m07-complete-mana-payment-and-compound-cost-transactions.md)
- [M08 — Close trigger event and token lifecycle interactions](m08-close-trigger-event-and-token-lifecycle-interactions.md)
- [M09 — Complete copy and cast identity interactions](m09-complete-copy-and-cast-identity-interactions.md)
- [P03 — shared decision contracts](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Q01 audited handoff

Every pinned Oracle line, exact reference source identities, rule paragraphs, existing evidence hashes, original-test candidates and retained review gaps: [Q01 CARD05](../../docs/coverage/q01/CARDS.md#card05--consign-to-memory). Machine-readable entry: `docs/coverage/q01/checklist.json`, key `CARD05`; expanded evidence: `artifacts/q01-audit/accepted/audit.json`. No whole-card qualification.

Required cross-card checks: Counter triggered ability OR colorless spell, never ordinary activated fetch/Wasteland/Karakas/Bauble/Class/equip ability; replicate trigger can itself be Consigned; copies retarget independently, persist if original gone, are not cast for flurry/prowess.

Readiness remains blocked on the explicit mechanic prerequisites below and P03; P02A still owns registration. Existing passing scenarios do not close these obligations.

## Q02 decision and native evidence

See the [current validation receipt and open gates](../../docs/coverage/q02/CARD05-CARD25.md#consign-to-memory). The Q01 and C03 qualification requirements still apply.

<!-- C03 generated dependencies: begin -->
## C03 frozen identity and dependency backlinks

Oracle identity: `16c39265-72d9-4c86-a961-8dd38ff9adcd`. Definition hash: `2d331f2f07465b11c3aed28dd6dd410dc4766ffe16b9ebf83307338fa81845da`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../docs/coverage/c03/backlog.json), key `identities.16c39265-72d9-4c86-a961-8dd38ff9adcd`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Blocked by

- [m04-complete-source-aware-targeting-and-attachment-restrictions](m04-complete-source-aware-targeting-and-attachment-restrictions.md)
- [m06-complete-characteristic-and-control-layer-dependencies](m06-complete-characteristic-and-control-layer-dependencies.md)
- [m07-complete-mana-payment-and-compound-cost-transactions](m07-complete-mana-payment-and-compound-cost-transactions.md)
- [m08-close-trigger-event-and-token-lifecycle-interactions](m08-close-trigger-event-and-token-lifecycle-interactions.md)
- [m09-complete-copy-and-cast-identity-interactions](m09-complete-copy-and-cast-identity-interactions.md)
- [p01-reconcile-card-implementation-and-qualification-coverage](p01-reconcile-card-implementation-and-qualification-coverage.md)
- [p02a-expand-deterministic-family-registration-alongside-current-registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)
- [p03-verify-shared-decision-contracts-across-headless-and-live-play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
- [q01-audit-qualification-gaps-in-the-featured-izzet-matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [r01-resolve-retained-cross-engine-rule-disagreements](r01-resolve-retained-cross-engine-rule-disagreements.md)
- [mechanic-combat-life-damage-and-counters](selected/mechanic-combat-life-damage-and-counters.md)
- [mechanic-costs-permissions-and-mana](selected/mechanic-costs-permissions-and-mana.md)
- [mechanic-definitions-and-characteristics](selected/mechanic-definitions-and-characteristics.md)
- [mechanic-generated-copy-faces-and-outside](selected/mechanic-generated-copy-faces-and-outside.md)
- [mechanic-triggers-activation-and-linkage](selected/mechanic-triggers-activation-and-linkage.md)
- [mechanic-zones-library-and-decisions](selected/mechanic-zones-library-and-decisions.md)
<!-- C03 generated dependencies: end -->
