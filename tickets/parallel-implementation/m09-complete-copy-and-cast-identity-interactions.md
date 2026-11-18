# M09 — Complete copy and cast identity interactions

## What to build

Partial primitive: `game/replicate.rs` has bounded replicate copies. Reviews retain copied cards/permanents, granted replicate and copy/characteristic interactions; authoritative-zone projection resolved one bounded stale container case only.

Status: proposed; missing or partial reusable behavior, not a claim that every branch is absent. Q01 is an audit, not a new runtime failure reproduction. Whole-card acceptance retains these gaps even where the featured mirror has no producer. No card catalogue or decision-contract ownership transfers here.

The [instant and sorcery stack-copy slice](../../docs/m09/STACK_COPY.md) records the implemented boundary, exact validation, and remaining obligations.
The [permanent-copy provenance slice](../../docs/m09/PERMANENT_COPY.md) records supported entry and in-place copies, control and Class state, and the remaining comparison gaps.
The [ability-copy slice](../../docs/m09/ABILITY_COPY.md) records supported activated and triggered copies, inherited source qualities, and the remaining scope.

## Acceptance criteria

- [ ] Retain announced targets/modes/divisions/additional-cost history for copies, optional retargeting per copy, independence after original leaves, and cessation on zone change.
- [ ] Distinguish copy placed on stack from casting copy of card; only casts count flurry/prowess/Channeler/Talent; support relevant permanent-copy/control/Class identity with exact source provenance.
- [ ] Disposition original disabled Gilded Drake copy case and divided multi-damage cases explicitly; preserve replicate raw-container discrepancy and diagnosis. Reuse existing copy machinery and compare intermediate stack/decisions and native zones.
- [ ] Publish fresh ticket-local source/build/rules/Oracle-pinned evidence; preserve failed attempts, historical seals and all prior discrepancies. Do not promote cards from primitive tests alone.

## Blocked by

- [Q01 — qualification audit](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [P03 — shared decision contracts](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Blocks

[CARD05](card05-qualify-consign-to-memory-for-the-featured-izzet-matchup.md), [CARD08](card08-qualify-dragon-s-rage-channeler-for-the-featured-izzet-matchup.md), [CARD11](card11-qualify-force-of-negation-for-the-featured-izzet-matchup.md), [CARD12](card12-qualify-force-of-will-for-the-featured-izzet-matchup.md), [CARD25](card25-qualify-pyrokinesis-for-the-featured-izzet-matchup.md), [CARD27](card27-qualify-stormchaser-s-talent-for-the-featured-izzet-matchup.md).
