# CARD11 — Qualify Force of Negation for the featured Izzet matchup

## What to build

Make every pinned ability of Force of Negation work in ordinary featured-match play and establish reviewed whole-card evidence, reusing existing behavior.

Execution lane: Card and reference. Status: proposed; implementation and qualification must be checked against the active checkpoint.

Registered copies: main 0, sideboard 1. Reuse current implementation; this ticket is qualification plus any proven missing behavior, not a rewrite.

Oracle identity: `ac2173f9-f223-440a-9231-fd98762bdc6f`. Matrix status at drafting: controlled slice only; reconcile against current evidence.

Pinned ability text to audit:

> If it's not your turn, you may exile a blue card from your hand rather than pay this spell's mana cost.

> Counter target noncreature spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard.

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
- [M05 — Complete replacement prevention and zone event routing](m05-complete-replacement-prevention-and-zone-event-routing.md)
- [M06 — Complete characteristic and control layer dependencies](m06-complete-characteristic-and-control-layer-dependencies.md)
- [M07 — Complete mana payment and compound cost transactions](m07-complete-mana-payment-and-compound-cost-transactions.md)
- [M09 — Complete copy and cast identity interactions](m09-complete-copy-and-cast-identity-interactions.md)
- [P03 — shared decision contracts](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Q01 audited handoff

Every pinned Oracle line, exact reference source identities, rule paragraphs, existing evidence hashes, original-test candidates and retained review gaps: [Q01 CARD11](../../docs/coverage/q01/CARDS.md#card11--force-of-negation). Machine-readable entry: `docs/coverage/q01/checklist.json`, key `CARD11`; expanded evidence: `artifacts/q01-audit/accepted/audit.json`. No whole-card qualification.

Required cross-card checks: Normal cost on own turn; pitch another blue card only outside own turn; only noncreature spell (Cutter, Talent, Bauble allowed, Drake not); exile only if countered this way, copies cease; ordinary/copy and terminal outcomes independent.

Readiness remains blocked on the explicit mechanic prerequisites below and P03; P02A still owns registration. Existing passing scenarios do not close these obligations.

## Q02 decision evidence

The [counterspell decision receipt](../../docs/coverage/q02/COUNTERS.md) records ordinary Session and replay coverage, pinned comparisons and the remaining qualification gates.

The [CARD11 opponent-turn payment evidence](../../docs/coverage/q02/CARD11.md)
covers paying the printed cost with a legal pitch card available and pitching
against a Bolt protected by Veil of Summer.

The [CARD11 stack targeting and resolution evidence](../../docs/coverage/q02/CARD11_STACK_GATES.md)
records the Consign copy cessation, excluded spell and ability targets, live
Drake type revalidation, and retained native differences.

The [CARD11 Mistrise Village original evidence](../../docs/coverage/q02/CARD11_MISTRISE_ORIGINALS.md)
records five unchanged XMage passes and replays the original assertions through
Rust Session decisions in both seat orders.

The [Cutter and Talent evidence](../../docs/coverage/q02/card11-abilities/REPORT.md)
covers the registered spell targets and the excluded triggered and activated abilities.
The [printed cost and exile evidence](../../docs/coverage/q02/card11-cost-exile/REPORT.md)
covers the Thalia pitch tax, Stonebinder's Familiar triggers, and the routing
contrast between Force and Counterspell with Dauthi and Rest in Peace.

The [pitch-color evidence](../../docs/coverage/q02/card11-pitch-color/REPORT.md)
covers color indicators, devoid and Painter's Servant in the caster's hand,
including payment rejection after the continuous color effect ends.

The [Adventure evidence](../../docs/coverage/q02/card11-adventure/REPORT.md)
covers the paid Foulmire Knight cast after Profane Insight resolves and the
absence of that permission when Force counters the same printed Adventure.

<!-- C03 generated dependencies: begin -->
## C03 frozen identity and dependency backlinks

Oracle identity: `ac2173f9-f223-440a-9231-fd98762bdc6f`. Definition hash: `3fab9232840c82394d5bf42dfc88ed97aba46c860cb317e0c860e3af890a8311`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../docs/coverage/c03/backlog.json), key `identities.ac2173f9-f223-440a-9231-fd98762bdc6f`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Blocked by

- [m02-enforce-turn-scoped-uncounterability-in-ordinary-spell-resolution](m02-enforce-turn-scoped-uncounterability-in-ordinary-spell-resolution.md)
- [m05-complete-replacement-prevention-and-zone-event-routing](m05-complete-replacement-prevention-and-zone-event-routing.md)
- [m06-complete-characteristic-and-control-layer-dependencies](m06-complete-characteristic-and-control-layer-dependencies.md)
- [m07-complete-mana-payment-and-compound-cost-transactions](m07-complete-mana-payment-and-compound-cost-transactions.md)
- [m09-complete-copy-and-cast-identity-interactions](m09-complete-copy-and-cast-identity-interactions.md)
- [p01-reconcile-card-implementation-and-qualification-coverage](p01-reconcile-card-implementation-and-qualification-coverage.md)
- [p02a-expand-deterministic-family-registration-alongside-current-registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)
- [p03-verify-shared-decision-contracts-across-headless-and-live-play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
- [q01-audit-qualification-gaps-in-the-featured-izzet-matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [r01-resolve-retained-cross-engine-rule-disagreements](r01-resolve-retained-cross-engine-rule-disagreements.md)
- [mechanic-combat-life-damage-and-counters](selected/mechanic-combat-life-damage-and-counters.md)
- [mechanic-continuous-replacement-and-prohibition](selected/mechanic-continuous-replacement-and-prohibition.md)
- [mechanic-costs-permissions-and-mana](selected/mechanic-costs-permissions-and-mana.md)
- [mechanic-definitions-and-characteristics](selected/mechanic-definitions-and-characteristics.md)
- [mechanic-turn-control-random-and-game-end](selected/mechanic-turn-control-random-and-game-end.md)
- [mechanic-zones-library-and-decisions](selected/mechanic-zones-library-and-decisions.md)
<!-- C03 generated dependencies: end -->
