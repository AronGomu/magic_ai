# M06 — Complete characteristic and control layer dependencies

## What to build

Partial primitive: `game/characteristics.rs` implements bounded delirium/Equipment characteristics; card reviews leave general type/color/control/ability layers unresolved. Definitions and fixed colors are not a layer engine.

Status: proposed; missing or partial reusable behavior, not a claim that every branch is absent. Q01 is an audit, not a new runtime failure reproduction. Whole-card acceptance retains these gaps even where the featured mirror has no producer. No card catalogue or decision-contract ownership transfers here.

## Acceptance criteria

- [ ] Evaluate relevant type/supertype/color/name/control/ability changes in rule 613 order, including timestamp/dependencies and removal/reapplication of abilities.
- [ ] Revalidate Daze Island, fetch basic-land subtypes, Price nonbasic, Wasteland target, blast resolution color, pitch colors, delirium and Flow State graveyard types.
- [ ] Cover Drake control/readiness, Class levels after bounce/copy and Cutter attachment/haste/trample/prowess cleanup with independent comparisons; keep off-mirror general obligations explicit.
- [ ] Publish fresh ticket-local source/build/rules/Oracle-pinned evidence; preserve failed attempts, historical seals and all prior discrepancies. Do not promote cards from primitive tests alone.

## Blocked by

- [Q01 — qualification audit](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [P03 — shared decision contracts](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Blocks

[CARD01](card01-qualify-abrade-for-the-featured-izzet-matchup.md), [CARD05](card05-qualify-consign-to-memory-for-the-featured-izzet-matchup.md), [CARD06](card06-qualify-cori-steel-cutter-for-the-featured-izzet-matchup.md), [CARD07](card07-qualify-daze-for-the-featured-izzet-matchup.md), [CARD08](card08-qualify-dragon-s-rage-channeler-for-the-featured-izzet-matchup.md), [CARD10](card10-qualify-flow-state-for-the-featured-izzet-matchup.md), [CARD11](card11-qualify-force-of-negation-for-the-featured-izzet-matchup.md), [CARD12](card12-qualify-force-of-will-for-the-featured-izzet-matchup.md), [CARD13](card13-qualify-gilded-drake-for-the-featured-izzet-matchup.md), [CARD14](card14-qualify-hydroblast-for-the-featured-izzet-matchup.md), [CARD15](card15-qualify-island-for-the-featured-izzet-matchup.md), [CARD16](card16-qualify-karakas-for-the-featured-izzet-matchup.md), [CARD20](card20-qualify-mountain-for-the-featured-izzet-matchup.md), [CARD23](card23-qualify-price-of-progress-for-the-featured-izzet-matchup.md), [CARD24](card24-qualify-pyroblast-for-the-featured-izzet-matchup.md), [CARD25](card25-qualify-pyrokinesis-for-the-featured-izzet-matchup.md), [CARD27](card27-qualify-stormchaser-s-talent-for-the-featured-izzet-matchup.md), [CARD28](card28-qualify-thundering-falls-for-the-featured-izzet-matchup.md), [CARD29](card29-qualify-torpor-orb-for-the-featured-izzet-matchup.md), [CARD30](card30-qualify-unholy-heat-for-the-featured-izzet-matchup.md), [CARD31](card31-qualify-volcanic-island-for-the-featured-izzet-matchup.md), [CARD32](card32-qualify-wasteland-for-the-featured-izzet-matchup.md).

## Partial implementation handoff

A bounded explicit-effect evaluator and live indicator/controller-anthem companion
APIs are delivered in [the M06 report](../../docs/m06/REPORT.md), with exact fresh
execution receipts linked there. All acceptance boxes remain open: general
runtime layer installation, affected consumer routing and the listed native
lifecycle comparisons are pending. No historical seal, card or deck status is
changed, and this does not close M03D's exact-original obligations.

## Authoritative integration continuation

The [runtime integration report](../../docs/m06-integration/REPORT.md) supersedes
the disconnected-runtime limitation of the first handoff for the implemented
boundary. Normal resolving instructions/targeted effects now create persisted
instances and timestamps, infer supported dependencies, handle duration/zone
identity and control readiness, and drive the named characteristic consumers.
Both ordinary observations and schema-43 replay are exercised by paid Game
actions and an independent ten-checkpoint XMage comparison. Exact final receipts,
retained failures and the remaining general/off-mirror matrix are linked there.
No whole-card, deck, M03D exact-original or full-M06 qualification is granted.

## Parent bounded integration acceptance — 2026-11-18

Accepted and merged the authoritative runtime-effect/layer/consumer batch, including explicit schema43 replay and completed finalization receipts. This does **not** close full M06 or M03D. See `docs/m06-integration/REPORT.md` for the remaining matrix and `docs/m06-finalization/REPORT.md` for exact final checks. Parent independently verified the prior runtime/native and 23-case mirror comparators and all14 integrity tests, then reviewed the test-only finalization delta, verified every final packet/log/frozen-binary hash and reran the five narrow schema/source-manifest tests. The previously interrupted Veil Session now has its own successful frozen receipt; earlier interruptions remain unchanged. Production runtime sources are identical to the reviewed `2db55440` batch. Complete final evidence preserved at `artifacts/m06-finalized-20261118/`. No card/deck/release promotion.

## Land subtype-setting continuation

[Land subtype-setting validation](../../docs/m06-integration/LAND_SUBTYPE_SETTING.md)
records the bounded CR 305.7 implementation, the project-authored runtime and
replay cases, and the remaining native, Session and qualification gates.

The [pinned subtype-setting comparisons](../../docs/m06-integration/LAND_SUBTYPE_NATIVE.md)
record the matching native boundaries, the XMage entry and Forge affected-set
differences, and the remaining Session, layer and qualification gates.
