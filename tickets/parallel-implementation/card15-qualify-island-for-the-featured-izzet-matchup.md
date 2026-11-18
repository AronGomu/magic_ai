# CARD15 — Qualify Island for the featured Izzet matchup

## What to build

Make every pinned ability of Island work in ordinary featured-match play and establish reviewed whole-card evidence, reusing existing behavior.

Execution lane: Card and reference. Status: proposed; implementation and qualification must be checked against the active checkpoint.

Registered copies: main 1, sideboard 0. Reuse current implementation; this ticket is qualification plus any proven missing behavior, not a rewrite.

Oracle identity: `b2c6aa39-2d2a-459c-a555-fb48ba993373`. Matrix status at drafting: controlled slice only; reconcile against current evidence.

Pinned ability text to audit:

> ({T}: Add {U}.)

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
- [M07 — Complete mana payment and compound cost transactions](m07-complete-mana-payment-and-compound-cost-transactions.md)
- [P03 — shared decision contracts](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Q01 audited handoff

Every pinned Oracle line, exact reference source identities, rule paragraphs, existing evidence hashes, original-test candidates and retained review gaps: [Q01 CARD15](../../docs/coverage/q01/CARDS.md#card15--island). Machine-readable entry: `docs/coverage/q01/checklist.json`, key `CARD15`; expanded evidence: `artifacts/q01-audit/accepted/audit.json`. No whole-card qualification.

Required cross-card checks: Basic Island grants blue intrinsic mana without stack; normal once-per-turn land play; counts as Island for Daze/fetch, not nonbasic for Price/Wasteland; pool empties each step/phase; can pay within casting/resolution without premature priority.

Readiness remains blocked on the explicit mechanic prerequisites below and P03; P02A still owns registration. Existing passing scenarios do not close these obligations.

## Current-source qualification handoff

The [acceptance mapping and remaining gates](../../docs/basic-lands/REPORT.md)
and [pinned execution receipt](../../docs/basic-lands/validation.json) record
project-authored land play, intrinsic mana, casting and resolution funding,
Daze, fetch, Price/Wasteland, both Session perspectives and replay. The
[reusable regression suite](../../crates/mtg-runner/tests/basic_land_decisions.rs)
exercises the existing definition. Qualification and production admission
remain pending on the exact interactions and evidence listed in the report.

<!-- C03 generated dependencies: begin -->
## C03 frozen identity and dependency backlinks

Oracle identity: `b2c6aa39-2d2a-459c-a555-fb48ba993373`. Definition hash: `29f573f33bc479f580f69df01241688d8cda0cad1bc9ceecdd4986c239574fc7`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../docs/coverage/c03/backlog.json), key `identities.b2c6aa39-2d2a-459c-a555-fb48ba993373`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Blocked by

- [m06-complete-characteristic-and-control-layer-dependencies](m06-complete-characteristic-and-control-layer-dependencies.md)
- [m07-complete-mana-payment-and-compound-cost-transactions](m07-complete-mana-payment-and-compound-cost-transactions.md)
- [p01-reconcile-card-implementation-and-qualification-coverage](p01-reconcile-card-implementation-and-qualification-coverage.md)
- [p02a-expand-deterministic-family-registration-alongside-current-registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)
- [p03-verify-shared-decision-contracts-across-headless-and-live-play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
- [q01-audit-qualification-gaps-in-the-featured-izzet-matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [r01-resolve-retained-cross-engine-rule-disagreements](r01-resolve-retained-cross-engine-rule-disagreements.md)
- [mechanic-costs-permissions-and-mana](selected/mechanic-costs-permissions-and-mana.md)
- [mechanic-definitions-and-characteristics](selected/mechanic-definitions-and-characteristics.md)
- [mechanic-triggers-activation-and-linkage](selected/mechanic-triggers-activation-and-linkage.md)
<!-- C03 generated dependencies: end -->

## M06 native subtype-setting evidence

See the [pinned layer-4 and consumer comparisons](../../docs/m06-integration/LAND_SUBTYPE_NATIVE.md)
for the shared checkpoints and remaining card-specific qualification gates.
