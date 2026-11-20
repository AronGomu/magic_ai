# CARD18 — Qualify Mishra's Bauble for the featured Izzet matchup

## What to build

Make every pinned ability of Mishra's Bauble work in ordinary featured-match play and establish reviewed whole-card evidence, reusing existing behavior.

Execution lane: Card and reference. Status: proposed; implementation and qualification must be checked against the active checkpoint.

Registered copies: main 4, sideboard 0. Reuse current implementation; this ticket is qualification plus any proven missing behavior, not a rewrite.

Oracle identity: `63afc3d1-7653-476e-838f-fc18d4a62a21`. Matrix status at drafting: controlled slice only; reconcile against current evidence.

Pinned ability text to audit:

> {T}, Sacrifice this artifact: Look at the top card of target player's library. Draw a card at the beginning of the next turn's upkeep.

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
- [M08 — Close trigger event and token lifecycle interactions](m08-close-trigger-event-and-token-lifecycle-interactions.md)
- [P03 — shared decision contracts](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Q01 audited handoff

Every pinned Oracle line, exact reference source identities, rule paragraphs, existing evidence hashes, original-test candidates and retained review gaps: [Q01 CARD18](../../docs/coverage/q01/CARDS.md#card18--mishras-bauble). Machine-readable entry: `docs/coverage/q01/checklist.json`, key `CARD18`; expanded evidence: `artifacts/q01-audit/accepted/audit.json`. No whole-card qualification.

Required cross-card checks: Zero-cost artifact still cast for second-spell/prowess; tap/sacrifice before response; look at targeted player top privately, empty library legal; create next-turn upkeep draw only if ability resolves; delayed trigger belongs activator despite sacrificed source; Consign can counter delayed draw, not activated look.

Readiness remains blocked on the explicit mechanic prerequisites below and P03; P02A still owns registration. Existing passing scenarios do not close these obligations.

## Q02 joint interaction evidence

[CARD08/CARD18 validation](../../docs/card08-card18/VALIDATION.md) records the cast, copy, surveil, sacrifice, private look and delayed Consign branches. The card remains at controlled-slice status.

[CARD18/M08 scheduling validation](../../docs/card18-m08/VALIDATION.md)
records the printed Bauble across extra and skipped turns and upkeeps.
The report retains the early XMage trigger with Paradox Haze, the missing
Forge trigger with Eon Hub, and the Rust upkeep fixture limits.

[Registered Time Walk and Meditate](../../docs/card18-m08/TURN_SPELLS.md)
matches the retained native turn checkpoints in both Rust seats and verifies
recordings of the ordinary casts.

[Terminal draw-loss evidence](../../docs/card18-m08/TERMINAL_DRAW_LOSS.md)
verifies both-seat replays and fresh pinned Forge and XMage comparisons for
the two-trigger upkeep. It retains XMage’s exact post-loss zone cleanup.

[Control and player hexproof evidence](../../docs/card18-m08/TARGET_PROTECTION_CONTROL.md)
records the stolen Bauble’s tap and sacrifice, its activator’s private look
and delayed draw, and the failed resolution when the target gains hexproof.
It includes strict Rust replays and pinned Forge and XMage comparisons in
both seat orientations.

[Delayed draw routing and observer evidence](../../docs/card18-m08/DRAW_ROUTING.md)
compares printed Obstinate Familiar, Notion Thief, Spirit of the Labyrinth
and Orcish Bowmasters around Bauble’s delayed draw in both seats. It
retains strict decisions, native traces and the remaining draw branches.

[Redirected draw-loss evidence](../../docs/card18-m08/REDIRECT_EMPTY_DESTINATION.md)
matches both-seat native comparisons through the last successful draw and
Bowmasters trigger. It records the Notion Thief controller’s failed draw
and loss in the same upkeep and the exact terminal hand difference.

<!-- C03 generated dependencies: begin -->
## C03 frozen identity and dependency backlinks

Oracle identity: `63afc3d1-7653-476e-838f-fc18d4a62a21`. Definition hash: `12ea50486b878187ebdde913dcdfa007826f9126f42e42a0bc4fd8113f758d67`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../docs/coverage/c03/backlog.json), key `identities.63afc3d1-7653-476e-838f-fc18d4a62a21`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Blocked by

- [m04-complete-source-aware-targeting-and-attachment-restrictions](m04-complete-source-aware-targeting-and-attachment-restrictions.md)
- [m05-complete-replacement-prevention-and-zone-event-routing](m05-complete-replacement-prevention-and-zone-event-routing.md)
- [m08-close-trigger-event-and-token-lifecycle-interactions](m08-close-trigger-event-and-token-lifecycle-interactions.md)
- [p01-reconcile-card-implementation-and-qualification-coverage](p01-reconcile-card-implementation-and-qualification-coverage.md)
- [p02a-expand-deterministic-family-registration-alongside-current-registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md)
- [p03-verify-shared-decision-contracts-across-headless-and-live-play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
- [q01-audit-qualification-gaps-in-the-featured-izzet-matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [r01-resolve-retained-cross-engine-rule-disagreements](r01-resolve-retained-cross-engine-rule-disagreements.md)
- [mechanic-definitions-and-characteristics](selected/mechanic-definitions-and-characteristics.md)
- [mechanic-triggers-activation-and-linkage](selected/mechanic-triggers-activation-and-linkage.md)
- [mechanic-turn-control-random-and-game-end](selected/mechanic-turn-control-random-and-game-end.md)
- [mechanic-zones-library-and-decisions](selected/mechanic-zones-library-and-decisions.md)
<!-- C03 generated dependencies: end -->
