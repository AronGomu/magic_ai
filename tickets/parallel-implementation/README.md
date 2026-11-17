# Parallel implementation tickets

Markdown backlog for Magic AI, derived from the November 16 parallel implementation plan. No Linear issues were created.

These are proposed work items, not claims that existing work is missing or acceptance has passed. Recheck the current checkpoint before implementation. Preserve the active owner's in-flight work. Use one integration owner and up to three independent workers. Shared schemas and catalogue registration have one owner; worker evidence stays ticket-local until promotion.

This initial backlog includes all 32 distinct registered featured-Izzet cards, Veil of Summer, required prefactoring, and the remaining product/qualification paths. It does not invent hundreds of dependency-ready tickets from an unfrozen pool. C03 produces one ticket per remaining selected Oracle identity after scope reconciliation and attaches their actual prerequisites to final qualification.

A card ticket becomes ready only after Q01 has attached its precise missing-mechanic blockers. A01 and F02 likewise need the subsequently discovered deck/card qualification edges before final execution. Start corpus, reference preparation and independent client work as soon as their explicit prerequisites pass; preparation may overlap qualification, but completion claims may not.

The registration prefactor is expand–migrate–contract. If migration needs multiple family batches, split P02B and make P02C depend on every batch. Existing consumers stay green throughout.

Source: [parallel plan](../../docs/PLAN_2026_11_16_parallel_implementation.md), [original M1–M7 acceptance contract](../../docs/PLAN_2026_11_14_rust_mtg.md), and [current checkpoint](../../docs/STATUS.md).

P00 was accepted on November 16 against the paused-owner handoff. Its committed
source baseline and fresh-clone validation are recorded in the
[P00 receipt](../../docs/baselines/P00.md). Historical evidence stays local;
qualification gates and later-ticket statuses are unchanged.

## Execution order

1. P00 establishes source identity and handoff; P01/P03, scope review and independent reference preparation then proceed concurrently.
2. P02A enables isolated card work. Q01 audits all featured abilities and adds precise mechanic blockers. P02B/P02C complete registration migration.
3. Card tickets qualify existing behavior in parallel where their mechanics and write ownership are independent. M01/M02 unlock VEIL while other lanes continue.
4. Q02 joins first-match card evidence. Bot, client, campaign recovery and representative measurements reuse that qualified foundation.
5. S02/C03 expand the full card/deck graph; A01/F02 attach all discovered qualification prerequisites. A02 joins full-roster, client and performance acceptance.

## Tickets

| Ticket | Lane | Blocked by |
| --- | --- | --- |
| [P00 — Establish a reproducible baseline for isolated agent work](p00-establish-a-reproducible-baseline-for-isolated-agent-work.md) | Integration | None |
| [P01 — Reconcile card implementation and qualification coverage](p01-reconcile-card-implementation-and-qualification-coverage.md) | Corpus | P00 |
| [P02A — Expand deterministic family registration alongside current registration](p02a-expand-deterministic-family-registration-alongside-current-registration.md) | Integration | P00 |
| [P02B — Migrate existing card families to deterministic registration](p02b-migrate-existing-card-families-to-deterministic-registration.md) | Integration | P02A |
| [P02C — Contract legacy registration after migrated consumers verify](p02c-contract-legacy-registration-after-migrated-consumers-verify.md) | Integration | P02B |
| [P03 — Verify shared decision contracts across headless and live play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md) | Integration | P00 |
| [S01 — Reconcile the captured Legacy list inventory](s01-reconcile-the-captured-legacy-list-inventory.md) | Corpus | P00 |
| [S02 — Freeze the selected card pool and its legality dependencies](s02-freeze-the-selected-card-pool-and-its-legality-dependencies.md) | Corpus | P01, S01 |
| [Q01 — Audit qualification gaps in the featured Izzet matchup](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md) | Card and reference | P01 |
| [R01 — Resolve retained cross-engine rule disagreements](r01-resolve-retained-cross-engine-rule-disagreements.md) | Reference | P00 |
| [R02 — Verify controlled choices and intermediate states for a complete Izzet interaction](r02-verify-controlled-choices-and-intermediate-states-for-a-complete-izzet-interaction.md) | Reference | Q01 |
| [M01 — Enforce color-based targeting restrictions through decisions and resolution](m01-enforce-color-based-targeting-restrictions-through-decisions-and-resolution.md) | Rules | P03 |
| [M02 — Enforce turn-scoped uncounterability in ordinary spell resolution](m02-enforce-turn-scoped-uncounterability-in-ordinary-spell-resolution.md) | Rules | P03 |
| [VEIL — Implement and qualify Veil of Summer](veil-implement-and-qualify-veil-of-summer.md) | Card | P01, P02A, M01, M02 |
| [C03 — Publish the full selected-card dependency backlog](c03-publish-the-full-selected-card-dependency-backlog.md) | Corpus and card | P01, P02A, S02 |
| [B01 — Play the featured matchup with legal generalist decisions](b01-play-the-featured-matchup-with-legal-generalist-decisions.md) | Policy | P03, Q01 |
| [B02 — Recover featured-match campaigns with qualified deck admission](b02-recover-featured-match-campaigns-with-qualified-deck-admission.md) | Policy and runner | B01, Q02 |
| [U01 — Complete and export a human featured Izzet match](u01-complete-and-export-a-human-featured-izzet-match.md) | Desktop | P03, Q02, B01 |
| [U02 — Recover an interrupted interactive match without freezing the client](u02-recover-an-interrupted-interactive-match-without-freezing-the-client.md) | Desktop | P03 |
| [U03 — Install and complete an accessible Linux featured match](u03-install-and-complete-an-accessible-linux-featured-match.md) | Desktop and release | U01, U02 |
| [F01 — Measure a reproducible complete-game workload across engines](f01-measure-a-reproducible-complete-game-workload-across-engines.md) | Performance | P00 |
| [F02 — Qualify performance on representative release workloads](f02-qualify-performance-on-representative-release-workloads.md) | Performance and rules | F01, Q02 |
| [A01 — Qualify full-roster deterministic matches and resumable campaigns](a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md) | Integration | S02, C03, R01, R02, B02 |
| [A02 — Accept the complete M1–M7 release candidate](a02-accept-the-complete-m1-m7-release-candidate.md) | Integration | A01, U03, F02 |
| [CARD01 — Qualify Abrade for the featured Izzet matchup](card01-qualify-abrade-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD02 — Qualify Bloodstained Mire for the featured Izzet matchup](card02-qualify-bloodstained-mire-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD03 — Qualify Boomerang Basics for the featured Izzet matchup](card03-qualify-boomerang-basics-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD04 — Qualify Brainstorm for the featured Izzet matchup](card04-qualify-brainstorm-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD05 — Qualify Consign to Memory for the featured Izzet matchup](card05-qualify-consign-to-memory-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD06 — Qualify Cori-Steel Cutter for the featured Izzet matchup](card06-qualify-cori-steel-cutter-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD07 — Qualify Daze for the featured Izzet matchup](card07-qualify-daze-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD08 — Qualify Dragon's Rage Channeler for the featured Izzet matchup](card08-qualify-dragon-s-rage-channeler-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD09 — Qualify Flooded Strand for the featured Izzet matchup](card09-qualify-flooded-strand-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD10 — Qualify Flow State for the featured Izzet matchup](card10-qualify-flow-state-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD11 — Qualify Force of Negation for the featured Izzet matchup](card11-qualify-force-of-negation-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD12 — Qualify Force of Will for the featured Izzet matchup](card12-qualify-force-of-will-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD13 — Qualify Gilded Drake for the featured Izzet matchup](card13-qualify-gilded-drake-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD14 — Qualify Hydroblast for the featured Izzet matchup](card14-qualify-hydroblast-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD15 — Qualify Island for the featured Izzet matchup](card15-qualify-island-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD16 — Qualify Karakas for the featured Izzet matchup](card16-qualify-karakas-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD17 — Qualify Lightning Bolt for the featured Izzet matchup](card17-qualify-lightning-bolt-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD18 — Qualify Mishra's Bauble for the featured Izzet matchup](card18-qualify-mishra-s-bauble-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD19 — Qualify Misty Rainforest for the featured Izzet matchup](card19-qualify-misty-rainforest-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD20 — Qualify Mountain for the featured Izzet matchup](card20-qualify-mountain-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD21 — Qualify Polluted Delta for the featured Izzet matchup](card21-qualify-polluted-delta-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD22 — Qualify Ponder for the featured Izzet matchup](card22-qualify-ponder-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD23 — Qualify Price of Progress for the featured Izzet matchup](card23-qualify-price-of-progress-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD24 — Qualify Pyroblast for the featured Izzet matchup](card24-qualify-pyroblast-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD25 — Qualify Pyrokinesis for the featured Izzet matchup](card25-qualify-pyrokinesis-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD26 — Qualify Scalding Tarn for the featured Izzet matchup](card26-qualify-scalding-tarn-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD27 — Qualify Stormchaser's Talent for the featured Izzet matchup](card27-qualify-stormchaser-s-talent-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD28 — Qualify Thundering Falls for the featured Izzet matchup](card28-qualify-thundering-falls-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD29 — Qualify Torpor Orb for the featured Izzet matchup](card29-qualify-torpor-orb-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD30 — Qualify Unholy Heat for the featured Izzet matchup](card30-qualify-unholy-heat-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD31 — Qualify Volcanic Island for the featured Izzet matchup](card31-qualify-volcanic-island-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [CARD32 — Qualify Wasteland for the featured Izzet matchup](card32-qualify-wasteland-for-the-featured-izzet-matchup.md) | Card and reference | Q01, P02A |
| [Q02 — Qualify the first complete deterministic featured matchup](q02-qualify-the-first-complete-deterministic-featured-matchup.md) | Integration | Q01, CARD01, CARD02, CARD03, CARD04, CARD05, CARD06, CARD07, CARD08, CARD09, CARD10, CARD11, CARD12, CARD13, CARD14, CARD15, CARD16, CARD17, CARD18, CARD19, CARD20, CARD21, CARD22, CARD23, CARD24, CARD25, CARD26, CARD27, CARD28, CARD29, CARD30, CARD31, CARD32 |

## Paused implementation handoff

The original implementation owner stopped on request on November 16. Read [the resume checkpoint](RESUME_2026_11_16.md) before P00/P01 or M01/M02/VEIL. Those tickets now contain completed evidence and remaining work; acceptance gates remain open.

<!-- C03 generated dependencies: begin -->
## Frozen selected backlog (C03)

[Complete 745-card / 67-object index](selected/README.md) and [dependency and deck priority report](../../docs/coverage/c03/REPORT.md). The initial unfrozen-backlog note above is historical; the frozen selected subset now has concrete prerequisites. Expansion candidates remain outside release membership. A01/F02 additive sections are the discovered blocking graph; original table cells describe initial drafting dependencies.
<!-- C03 generated dependencies: end -->
