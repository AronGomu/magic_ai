# CARD06 — Qualify Cori-Steel Cutter for the featured Izzet matchup

## What to build

Make every pinned ability of Cori-Steel Cutter work in ordinary featured-match play and establish reviewed whole-card evidence, reusing existing behavior.

Execution lane: Card and reference. Status: proposed; implementation and qualification must be checked against the active checkpoint.

Registered copies: main 3, sideboard 0. Reuse current implementation; this ticket is qualification plus any proven missing behavior, not a rewrite.

Oracle identity: `46b1a169-bc32-47bf-b379-fa0c3d13878f`. Matrix status at drafting: controlled slice only; reconcile against current evidence.

Pinned ability text to audit:

> Equipped creature gets +1/+1 and has trample and haste.

> Flurry — Whenever you cast your second spell each turn, create a 1/1 white Monk creature token with prowess. You may attach this Equipment to it. (Whenever you cast a noncreature spell, the token gets +1/+1 until end of turn.)

> Equip {1}{R}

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
- [M08 — Close trigger event and token lifecycle interactions](m08-close-trigger-event-and-token-lifecycle-interactions.md)
- [P03 — shared decision contracts](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Q02 bounded evidence

The [CARD06 and Monk validation packet](../../docs/card06/VALIDATION.md) records the
generated token's identity, flurry response decisions, staged equip, prowess,
control exchange and zone lifecycle with current replay and native pins.
See its open gates for the remaining qualification work.

## Q01 audited handoff

Every pinned Oracle line, exact reference source identities, rule paragraphs, existing evidence hashes, original-test candidates and retained review gaps: [Q01 CARD06](../../docs/coverage/q01/CARDS.md#card06--cori-steel-cutter). Machine-readable entry: `docs/coverage/q01/checklist.json`, key `CARD06`; expanded evidence: `artifacts/q01-audit/accepted/audit.json`. No whole-card qualification.

Required cross-card checks: Equip at sorcery speed to controlled creature; flurry counts second spell on either turn incl countered spells, not copies; optional attach independent of source removal; existing tokens prowess on noncreature cast, new Monk not retroactively; trample/haste and cleanup; bounce/destroy/control exchange detach legality.

Readiness remains blocked on the explicit mechanic prerequisites below and P03; P02A still owns registration. Existing passing scenarios do not close these obligations.

<!-- C03 generated dependencies: begin -->
## C03 frozen identity and dependency backlinks

Oracle identity: `46b1a169-bc32-47bf-b379-fa0c3d13878f`. Definition hash: `ee3d36f99b70fd7b3860c9af3dc7519c8d985dae0261bbb01864f2fae66de9d0`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../docs/coverage/c03/backlog.json), key `identities.46b1a169-bc32-47bf-b379-fa0c3d13878f`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Blocked by

- [m04-complete-source-aware-targeting-and-attachment-restrictions](m04-complete-source-aware-targeting-and-attachment-restrictions.md)
- [m06-complete-characteristic-and-control-layer-dependencies](m06-complete-characteristic-and-control-layer-dependencies.md)
- [m08-close-trigger-event-and-token-lifecycle-interactions](m08-close-trigger-event-and-token-lifecycle-interactions.md)
- [p01-reconcile-card-implementation-and-qualification-coverage](p01-reconcile-card-implementation-and-qualification-coverage.md)
- [p02a-expand-deterministic-family-registration-alongside-current-registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)
- [p03-verify-shared-decision-contracts-across-headless-and-live-play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
- [q01-audit-qualification-gaps-in-the-featured-izzet-matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [r01-resolve-retained-cross-engine-rule-disagreements](r01-resolve-retained-cross-engine-rule-disagreements.md)
- [mechanic-combat-life-damage-and-counters](selected/mechanic-combat-life-damage-and-counters.md)
- [mechanic-continuous-replacement-and-prohibition](selected/mechanic-continuous-replacement-and-prohibition.md)
- [mechanic-costs-permissions-and-mana](selected/mechanic-costs-permissions-and-mana.md)
- [mechanic-definitions-and-characteristics](selected/mechanic-definitions-and-characteristics.md)
- [mechanic-generated-copy-faces-and-outside](selected/mechanic-generated-copy-faces-and-outside.md)
- [mechanic-triggers-activation-and-linkage](selected/mechanic-triggers-activation-and-linkage.md)
- [mechanic-turn-control-random-and-game-end](selected/mechanic-turn-control-random-and-game-end.md)
- [object-bfa57f61-3811-43da-b73e-90e3e5b0b2c2](selected/object-bfa57f61-3811-43da-b73e-90e3e5b0b2c2.md)
<!-- C03 generated dependencies: end -->
